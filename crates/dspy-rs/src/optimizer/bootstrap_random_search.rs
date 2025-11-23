use crate::{
    Evaluator, Example, Module, Optimizable, Optimizer, optimizer::bootstrap::BootstrapFewShot,
};
use anyhow::Result;
use bon::Builder;
use rand::{SeedableRng, rngs::StdRng};

/// Represents a candidate program configuration with its performance score
#[derive(Clone, Debug)]
pub struct ProgramCandidate {
    /// The bootstrapped demonstrations for this candidate
    pub demos: Vec<Example>,
    /// Evaluation score on development set
    pub score: f32,
    /// Unique identifier for this candidate
    pub id: usize,
    /// Seed used to generate this candidate
    pub seed: u64,
}

impl ProgramCandidate {
    /// Creates a new program candidate
    pub fn new(demos: Vec<Example>, id: usize, seed: u64) -> Self {
        Self {
            demos,
            score: 0.0,
            id,
            seed,
        }
    }

    /// Updates the candidate's score
    pub fn with_score(mut self, score: f32) -> Self {
        self.score = score;
        self
    }
}

/// BootstrapFewShotWithRandomSearch Optimizer
///
/// Extends BootstrapFewShot with random search to find optimal few-shot configurations.
/// Generates multiple candidate programs by shuffling training data and evaluates each
/// on a development set to select the best performing configuration.
///
/// # Example
///
/// ```rust,no_run
/// use dspy_rs::{BootstrapFewShot, BootstrapFewShotWithRandomSearch, Optimizer};
///
/// let base_optimizer = BootstrapFewShot::builder()
///     .max_bootstrapped_demos(10)
///     .metric_threshold(0.6)
///     .build();
///
/// let optimizer = BootstrapFewShotWithRandomSearch::builder()
///     .base_optimizer(base_optimizer)
///     .num_candidate_programs(5)
///     .dev_set(dev_examples)
///     .build();
///
/// optimizer.compile(&mut module, trainset).await?;
/// ```
#[derive(Builder)]
pub struct BootstrapFewShotWithRandomSearch {
    /// Base BootstrapFewShot optimizer for generating candidates
    pub base_optimizer: BootstrapFewShot,

    /// Number of candidate programs to generate and evaluate
    #[builder(default = 5)]
    pub num_candidate_programs: usize,

    /// Development set for evaluating candidates
    pub dev_set: Vec<Example>,

    /// Maximum number of candidates to evaluate concurrently
    #[builder(default = 1)]
    pub max_concurrency: usize,

    /// Display progress information
    #[builder(default = true)]
    pub display_progress: bool,

    /// Random seed for reproducibility
    pub seed: Option<u64>,
}

impl BootstrapFewShotWithRandomSearch {
    /// Derives a deterministic seed for a specific candidate
    fn derive_candidate_seed(&self, candidate_id: usize) -> u64 {
        match self.seed {
            Some(master_seed) => master_seed.wrapping_add(candidate_id as u64),
            None => {
                // Use deterministic seed based on candidate_id for reproducibility
                candidate_id as u64
            }
        }
    }

    /// Generates multiple candidate programs by shuffling training data
    async fn generate_candidates<M>(
        &self,
        module: &M,
        trainset: Vec<Example>,
    ) -> Result<Vec<ProgramCandidate>>
    where
        M: Module + Optimizable + Evaluator,
    {
        println!(
            "Generating {} candidate programs",
            self.num_candidate_programs
        );

        let mut candidates = Vec::with_capacity(self.num_candidate_programs);

        for i in 0..self.num_candidate_programs {
            let candidate_seed = self.derive_candidate_seed(i);

            // Create shuffled copy of trainset
            let mut shuffled_trainset = trainset.clone();
            if self.seed.is_some() {
                let mut rng = StdRng::seed_from_u64(candidate_seed);
                use rand::seq::SliceRandom;
                shuffled_trainset.shuffle(&mut rng);
            }

            // Create a temporary optimizer with candidate-specific seed
            let candidate_optimizer = BootstrapFewShot::builder()
                .max_bootstrapped_demos(self.base_optimizer.max_bootstrapped_demos)
                .max_labeled_demos(self.base_optimizer.max_labeled_demos)
                .metric_threshold(self.base_optimizer.metric_threshold)
                .maybe_teacher_model(self.base_optimizer.teacher_model.clone())
                .seed(candidate_seed)
                .build();

            // Generate traces and extract demos
            let working_set = candidate_optimizer.sample_trainset(shuffled_trainset);
            let traces = candidate_optimizer
                .generate_traces(module, &working_set)
                .await?;
            let successful_traces = candidate_optimizer.select_successful_traces(&traces);

            if successful_traces.is_empty() {
                if self.display_progress {
                    println!(
                        "  Candidate {}/{}: No successful traces",
                        i + 1,
                        self.num_candidate_programs
                    );
                }
                continue;
            }

            let demos = candidate_optimizer.traces_to_demos(&successful_traces);
            candidates.push(ProgramCandidate::new(demos, i, candidate_seed));

            if self.display_progress {
                println!(
                    "  Candidate {}/{}: Generated {} demos",
                    i + 1,
                    self.num_candidate_programs,
                    candidates.last().unwrap().demos.len()
                );
            }
        }

        Ok(candidates)
    }

    /// Evaluates a single candidate program on the development set
    async fn evaluate_candidate<M>(
        &self,
        module: &mut M,
        candidate: &ProgramCandidate,
    ) -> Result<f32>
    where
        M: Module + Optimizable + Evaluator,
    {
        // Temporarily inject candidate demos into module
        let mut predictors = module.parameters();
        if predictors.is_empty() {
            module.update_signature_demos(candidate.demos.clone())?;
        } else {
            for (_, predictor) in predictors.iter_mut() {
                predictor.update_signature_demos(candidate.demos.clone())?;
            }
        }

        // Evaluate on dev set
        let score = module.evaluate(self.dev_set.clone()).await;
        Ok(score)
    }

    /// Selects the best candidate based on development set score
    fn select_best_candidate(&self, candidates: &[ProgramCandidate]) -> Option<ProgramCandidate> {
        candidates
            .iter()
            .max_by(|a, b| {
                a.score
                    .partial_cmp(&b.score)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .cloned()
    }
}

impl Optimizer for BootstrapFewShotWithRandomSearch {
    async fn compile<M>(&self, module: &mut M, trainset: Vec<Example>) -> Result<()>
    where
        M: Module + Optimizable + Evaluator,
    {
        // Validate inputs
        if trainset.is_empty() {
            return Err(anyhow::anyhow!("Training set cannot be empty"));
        }

        if self.dev_set.is_empty() {
            return Err(anyhow::anyhow!("Development set cannot be empty"));
        }

        println!("\n=== BootstrapFewShotWithRandomSearch Optimization Started ===");
        println!("Configuration:");
        println!("  Candidate programs: {}", self.num_candidate_programs);
        println!("  Training examples: {}", trainset.len());
        println!("  Development examples: {}", self.dev_set.len());
        println!("  Max concurrency: {}\n", self.max_concurrency);

        // Step 1: Generate candidates
        let candidates = self.generate_candidates(module, trainset).await?;

        if candidates.is_empty() {
            return Err(anyhow::anyhow!(
                "No candidates generated. All candidates had no successful traces."
            ));
        }

        println!("\nEvaluating {} candidates on dev set", candidates.len());

        // Step 2: Evaluate candidates
        // Note: Due to Rust ownership constraints (requiring &mut module for each evaluation),
        // parallel evaluation is not feasible without cloning the entire module.
        // The max_concurrency parameter is kept for API consistency but evaluation is sequential.
        use kdam::{BarExt, tqdm};

        let total = candidates.len();
        let mut pb = if self.display_progress {
            Some(tqdm!(total = total, desc = "Evaluating candidates"))
        } else {
            None
        };

        let mut evaluated_candidates = Vec::with_capacity(candidates.len());

        for candidate in candidates.into_iter() {
            let score = self.evaluate_candidate(module, &candidate).await?;
            let evaluated = candidate.with_score(score);

            if let Some(ref mut progress) = pb {
                let _ = progress.update(1);
            }

            if self.display_progress {
                println!(
                    "  Candidate {}: score = {:.3}",
                    evaluated.id + 1,
                    evaluated.score
                );
            }

            evaluated_candidates.push(evaluated);
        }

        // Step 3: Select best candidate
        let best_candidate = self
            .select_best_candidate(&evaluated_candidates)
            .ok_or_else(|| anyhow::anyhow!("No candidates to select from"))?;

        println!(
            "\nBest candidate: {} (score: {:.3})",
            best_candidate.id + 1,
            best_candidate.score
        );

        // Step 4: Apply best candidate to module
        let mut predictors = module.parameters();
        if predictors.is_empty() {
            module.update_signature_demos(best_candidate.demos)?;
        } else {
            for (_, predictor) in predictors.iter_mut() {
                predictor.update_signature_demos(best_candidate.demos.clone())?;
            }
        }

        println!("=== BootstrapFewShotWithRandomSearch Optimization Complete ===\n");
        Ok(())
    }
}
