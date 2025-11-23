/*
Example demonstrating BootstrapFewShot and BootstrapFewShotWithRandomSearch optimizers.

This example shows:
1. Basic BootstrapFewShot optimization - extracts successful demonstrations from training data
2. BootstrapFewShotWithRandomSearch - finds optimal configuration via random search

Run with:
```
cargo run --example 12-optimize-bootstrap
```
*/

use anyhow::Result;
use bon::Builder;
use dspy_rs::{
    BootstrapFewShot, BootstrapFewShotWithRandomSearch, ChatAdapter, Evaluator, Example, LM,
    Module, Optimizable, Optimizer, Predict, Prediction, Predictor, Signature, configure, example,
};

#[Signature]
struct SimpleQA {
    /// Answer the question accurately and concisely.

    #[input]
    pub question: String,

    #[output(desc = "A short, accurate answer")]
    pub answer: String,
}

#[derive(Builder, Optimizable)]
pub struct SimpleQAModule {
    #[parameter]
    #[builder(default = Predict::new(SimpleQA::new()))]
    pub predictor: Predict,
}

impl Module for SimpleQAModule {
    async fn forward(&self, inputs: Example) -> Result<Prediction> {
        self.predictor.forward(inputs).await
    }
}

impl Evaluator for SimpleQAModule {
    async fn metric(&self, example: &Example, prediction: &Prediction) -> f32 {
        let expected = example
            .data
            .get("answer")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let predicted = prediction
            .data
            .get("answer")
            .and_then(|v| v.as_str())
            .unwrap_or("");

        // Simple exact match metric
        if expected.to_lowercase().trim() == predicted.to_lowercase().trim() {
            1.0
        } else {
            // Partial credit for containing the answer
            if predicted.to_lowercase().contains(&expected.to_lowercase()) {
                0.5
            } else {
                0.0
            }
        }
    }
}

fn create_sample_data() -> Vec<Example> {
    vec![
        example! {
            "question": "input" => "What is 2+2?",
            "answer": "output" => "4"
        },
        example! {
            "question": "input" => "What color is the sky?",
            "answer": "output" => "blue"
        },
        example! {
            "question": "input" => "How many days in a week?",
            "answer": "output" => "7"
        },
        example! {
            "question": "input" => "What is the capital of France?",
            "answer": "output" => "Paris"
        },
        example! {
            "question": "input" => "How many continents are there?",
            "answer": "output" => "7"
        },
        example! {
            "question": "input" => "What is the largest planet?",
            "answer": "output" => "Jupiter"
        },
        example! {
            "question": "input" => "What is H2O?",
            "answer": "output" => "Water"
        },
        example! {
            "question": "input" => "How many legs does a spider have?",
            "answer": "output" => "8"
        },
    ]
}

#[tokio::main]
async fn main() -> Result<()> {
    // Configure LM
    configure(
        LM::builder()
            .model("openai:gpt-4o-mini".to_string())
            .build()
            .await?,
        ChatAdapter {},
    );

    // Create sample dataset
    let all_data = create_sample_data();
    let (trainset, devset) = all_data.split_at(6);
    let trainset = trainset.to_vec();
    let devset = devset.to_vec();

    println!("=== Dataset ===");
    println!("Training examples: {}", trainset.len());
    println!("Dev examples: {}\n", devset.len());

    // Example 1: Basic BootstrapFewShot
    println!("=== Example 1: BootstrapFewShot ===\n");
    {
        let mut module = SimpleQAModule::builder().build();

        let optimizer = BootstrapFewShot::builder()
            .max_bootstrapped_demos(3)
            .max_labeled_demos(6)
            .metric_threshold(0.5) // Accept traces with score >= 0.5
            .seed(42)
            .build();

        println!("Before optimization:");
        println!("Demos: {}", module.predictor.get_signature().demos().len());

        optimizer.compile(&mut module, trainset.clone()).await?;

        println!("\nAfter optimization:");
        println!("Demos: {}", module.predictor.get_signature().demos().len());

        // Test on dev set
        println!("\nEvaluating on dev set...");
        let score = module.evaluate(devset.clone()).await;
        println!("Dev set score: {:.3}", score);
    }

    // Example 2: BootstrapFewShotWithRandomSearch
    println!("\n\n=== Example 2: BootstrapFewShotWithRandomSearch ===\n");
    {
        let mut module = SimpleQAModule::builder().build();

        let base_optimizer = BootstrapFewShot::builder()
            .max_bootstrapped_demos(3)
            .max_labeled_demos(6)
            .metric_threshold(0.5)
            .build();

        let optimizer = BootstrapFewShotWithRandomSearch::builder()
            .base_optimizer(base_optimizer)
            .num_candidate_programs(3)
            .dev_set(devset.clone())
            .seed(42)
            .display_progress(true)
            .build();

        println!("Before optimization:");
        println!("Demos: {}", module.predictor.get_signature().demos().len());

        optimizer.compile(&mut module, trainset.clone()).await?;

        println!("\nAfter optimization:");
        println!("Demos: {}", module.predictor.get_signature().demos().len());

        // Test on dev set
        println!("\nFinal evaluation on dev set...");
        let score = module.evaluate(devset.clone()).await;
        println!("Dev set score: {:.3}", score);
    }

    println!("\n=== Examples Complete ===");
    Ok(())
}
