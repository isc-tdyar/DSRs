use crate::{Evaluator, Example, LM, Module, Optimizable, Optimizer, optimizer::mipro::Trace};
use anyhow::{Context, Result};
use bon::Builder;
use kdam::{BarExt, tqdm};
use rand::seq::SliceRandom;
use rand::{SeedableRng, rngs::StdRng};

/// BootstrapFewShot Optimizer
///
/// Optimizes modules by bootstrapping few-shot demonstrations from successful training examples.
/// Executes the module on training data, collects execution traces, filters for successful
/// examples based on a validation metric, and injects the best demonstrations into the module's signature.
///
/// # Example
///
/// ```rust,no_run
/// use dspy_rs::{BootstrapFewShot, Optimizer};
///
/// let optimizer = BootstrapFewShot::builder()
///     .max_bootstrapped_demos(10)
///     .metric_threshold(0.6)
///     .build();
///
/// optimizer.compile(&mut module, trainset).await?;
/// ```
#[derive(Builder)]
pub struct BootstrapFewShot {
    /// Maximum number of bootstrapped demonstrations to add to signature
    #[builder(default = 10)]
    pub max_bootstrapped_demos: usize,

    /// Maximum number of labeled training examples to use for trace generation
    #[builder(default = 50)]
    pub max_labeled_demos: usize,

    /// Minimum score threshold for a trace to be considered successful
    #[builder(default = 0.5)]
    pub metric_threshold: f32,

    /// Optional separate LM for generating traces (if different from module's LM)
    pub teacher_model: Option<LM>,

    /// Random seed for deterministic sampling (if trainset > max_labeled_demos)
    pub seed: Option<u64>,
}

impl BootstrapFewShot {
    /// Samples the training set if it exceeds max_labeled_demos
    pub fn sample_trainset(&self, trainset: Vec<Example>) -> Vec<Example> {
        if trainset.len() <= self.max_labeled_demos {
            return trainset;
        }

        let mut sampled = trainset;
        match self.seed {
            Some(seed) => {
                let mut rng = StdRng::seed_from_u64(seed);
                sampled.shuffle(&mut rng);
            }
            None => {
                let mut rng = rand::thread_rng();
                sampled.shuffle(&mut rng);
            }
        }

        sampled.into_iter().take(self.max_labeled_demos).collect()
    }

    /// Generates execution traces by running the module on training examples
    pub async fn generate_traces<M>(&self, module: &M, examples: &[Example]) -> Result<Vec<Trace>>
    where
        M: Module + Evaluator,
    {
        let mut traces = Vec::with_capacity(examples.len());
        let total = examples.len();

        println!("Generating traces from {} examples", total);
        let mut pb = tqdm!(total = total, desc = "Bootstrapping");

        for example in examples.iter() {
            // Run forward pass
            let prediction = module
                .forward(example.clone())
                .await
                .context("Failed to generate prediction for trace")?;

            // Evaluate the prediction
            let score = module.metric(example, &prediction).await;

            traces.push(Trace::new(example.clone(), prediction, Some(score)));

            let _ = pb.update(1);
        }

        println!("Generated {} traces", traces.len());
        Ok(traces)
    }

    /// Selects successful traces based on metric threshold, sorted by score descending
    pub fn select_successful_traces(&self, traces: &[Trace]) -> Vec<Trace> {
        let mut successful: Vec<_> = traces
            .iter()
            .filter(|t| t.is_successful(self.metric_threshold))
            .cloned()
            .collect();

        // Sort by score descending
        successful.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        // Take up to max_bootstrapped_demos
        successful
            .into_iter()
            .take(self.max_bootstrapped_demos)
            .collect()
    }

    /// Converts traces to demonstration format (Example)
    pub fn traces_to_demos(&self, traces: &[Trace]) -> Vec<Example> {
        traces.iter().map(|t| t.to_demo()).collect()
    }
}

impl Optimizer for BootstrapFewShot {
    async fn compile<M>(&self, module: &mut M, trainset: Vec<Example>) -> Result<()>
    where
        M: Module + Optimizable + Evaluator,
    {
        // Validate input
        if trainset.is_empty() {
            return Err(anyhow::anyhow!("Training set cannot be empty"));
        }

        // Step 1: Sample training set if needed
        let working_set = self.sample_trainset(trainset);
        println!(
            "Using {} training examples for bootstrapping",
            working_set.len()
        );

        // Step 2: Generate traces
        let traces = self.generate_traces(module, &working_set).await?;

        // Step 3: Select successful traces
        let successful_traces = self.select_successful_traces(&traces);

        if successful_traces.is_empty() {
            return Err(anyhow::anyhow!(
                "No successful traces found. Lower metric_threshold (currently {}) or improve module performance.",
                self.metric_threshold
            ));
        }

        println!(
            "Selected {} successful traces (threshold: {})",
            successful_traces.len(),
            self.metric_threshold
        );

        // Step 4: Convert traces to demonstrations
        let demos = self.traces_to_demos(&successful_traces);

        // Step 5: Inject demonstrations into module signature
        // Get mutable access to predictors via parameters()
        let mut predictors = module.parameters();
        if predictors.is_empty() {
            // Module has no optimizable parameters, update directly
            module.update_signature_demos(demos)?;
        } else {
            // Set demos on all predictors
            for (_, predictor) in predictors.iter_mut() {
                predictor.update_signature_demos(demos.clone())?;
            }
        }

        println!("BootstrapFewShot optimization complete!");
        Ok(())
    }
}
