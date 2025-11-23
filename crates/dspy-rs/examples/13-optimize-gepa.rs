/*
Example demonstrating GEPA (Genetic-Pareto) optimizer with LLM-driven reflection.

This example shows:
1. Basic GEPA optimization - evolutionary search with LLM-driven reflection
2. Evolution tracking - monitor score improvements over generations
3. Budget-constrained optimization - limit costs with max_rollouts
4. Dual-model setup - use cheaper model for meta-prompting

Run with:
```
cargo run --example 13-optimize-gepa
```

Requires OPENAI_API_KEY environment variable.
*/

use anyhow::Result;
use bon::Builder;
use dspy_rs::optimizer::GEPA;
use dspy_rs::{
    ChatAdapter, Example, FeedbackEvaluator, FeedbackMetric, LM, Module, Optimizable, Predict,
    Prediction, Predictor, Signature, configure, example,
};
use std::collections::HashMap;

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

impl FeedbackEvaluator for SimpleQAModule {
    async fn feedback_metric(&self, example: &Example, prediction: &Prediction) -> FeedbackMetric {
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

        // Calculate score
        let exact_match = expected.trim().eq_ignore_ascii_case(predicted.trim());
        let partial_match = predicted.to_lowercase().contains(&expected.to_lowercase());

        let score = if exact_match {
            1.0
        } else if partial_match {
            0.5
        } else {
            0.0
        };

        // Generate textual feedback for LLM reflection
        let feedback = if exact_match {
            format!("✓ Correct: '{}'", expected)
        } else if partial_match {
            format!("⚠ Partial: expected '{}', got '{}'", expected, predicted)
        } else {
            format!("✗ Wrong: expected '{}', got '{}'", expected, predicted)
        };

        FeedbackMetric {
            score,
            feedback,
            metadata: HashMap::new(),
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
    let trainset = all_data;

    println!("=== Dataset ===");
    println!("Training examples: {}\n", trainset.len());

    // Example 1: Basic GEPA Optimization
    println!("=== Example 1: Basic GEPA Optimization ===\n");
    {
        let mut module = SimpleQAModule::builder().build();

        println!("Before optimization:");
        println!(
            "Initial instruction: {}",
            module.predictor.get_signature().instruction()
        );

        let optimizer = GEPA::builder()
            .num_iterations(5)
            .minibatch_size(3)
            .track_stats(true)
            .build();

        println!("\nRunning GEPA optimization...");
        let result = optimizer
            .compile_with_feedback(&mut module, trainset.clone())
            .await?;

        println!("\nAfter optimization:");
        println!("Best instruction: {}", result.best_candidate.instruction);
        println!("Best score: {:.3}", result.best_candidate.average_score());
        println!("Total rollouts: {}", result.total_rollouts);
        println!("Total LM calls: {}", result.total_lm_calls);

        println!("\nEvolution history:");
        for (generation, score) in &result.evolution_history {
            println!("  Generation {}: {:.3}", generation, score);
        }

        if let Some(final_stats) = result.frontier_history.last() {
            println!("\nFinal Pareto frontier:");
            println!("  Candidates: {}", final_stats.num_candidates);
            println!("  Avg coverage: {:.2}", final_stats.avg_coverage);
        }
    }

    // Example 2: Evolution Tracking
    println!("\n\n=== Example 2: Evolution Tracking ===\n");
    {
        let mut module = SimpleQAModule::builder().build();

        let optimizer = GEPA::builder()
            .num_iterations(10)
            .minibatch_size(5)
            .track_stats(true)
            .build();

        println!("Running GEPA with evolution tracking...");
        let result = optimizer
            .compile_with_feedback(&mut module, trainset.clone())
            .await?;

        println!("\nEvolution trajectory:");
        for (generation, score) in &result.evolution_history {
            println!("  Gen {}: {:.3}", generation, score);
        }

        if result.evolution_history.len() >= 2 {
            let initial = result.evolution_history[0].1;
            let final_score = result.evolution_history.last().unwrap().1;
            let improvement = final_score - initial;
            println!(
                "\nImprovement: {:.3} ({:.1}%)",
                improvement,
                (improvement / initial) * 100.0
            );

            // Find convergence point
            let converged_at = result
                .evolution_history
                .windows(2)
                .position(|w| (w[1].1 - w[0].1).abs() < 0.01)
                .map(|i| i + 1)
                .unwrap_or(result.evolution_history.len());
            println!("Converged at generation: {}", converged_at);
        }

        println!("\nFrontier evolution:");
        for (generation, stats) in result.frontier_history.iter().enumerate() {
            println!(
                "  Gen {}: {} candidates, {:.2} avg coverage",
                generation, stats.num_candidates, stats.avg_coverage
            );
        }
    }

    // Example 3: Budget-Constrained Optimization
    println!("\n\n=== Example 3: Budget-Constrained Optimization ===\n");
    {
        let mut module = SimpleQAModule::builder().build();

        let optimizer = GEPA::builder()
            .num_iterations(100) // High iterations
            .maybe_max_rollouts(Some(50)) // But limited budget
            .track_stats(true)
            .build();

        println!("Running GEPA with budget limit (max 50 rollouts)...");
        let result = optimizer
            .compile_with_feedback(&mut module, trainset.clone())
            .await?;

        println!("\nBudget usage:");
        println!("  Total rollouts: {} / 50", result.total_rollouts);
        println!(
            "  Budget used: {:.1}%",
            (result.total_rollouts as f32 / 50.0) * 100.0
        );
        println!("  Iterations completed: {}", result.evolution_history.len());

        println!(
            "\nFinal score: {:.3}",
            result.best_candidate.average_score()
        );
    }

    // Example 4: Dual-Model Setup (Cost Optimization)
    println!("\n\n=== Example 4: Dual-Model Setup ===\n");
    {
        let mut module = SimpleQAModule::builder().build();

        // Create separate LM for meta-prompting (reflection/mutation)
        let prompt_model = LM::builder()
            .model("openai:gpt-4o-mini".to_string())
            .build()
            .await?;

        let optimizer = GEPA::builder()
            .num_iterations(5)
            .minibatch_size(3)
            .maybe_prompt_model(Some(prompt_model))
            .track_stats(true)
            .build();

        println!("Running GEPA with dual-model setup...");
        println!("  Task model: gpt-4o-mini (global)");
        println!("  Meta-prompting model: gpt-4o-mini (cheaper mutations)\n");

        let result = optimizer
            .compile_with_feedback(&mut module, trainset.clone())
            .await?;

        println!("Optimization complete:");
        println!(
            "  Final score: {:.3}",
            result.best_candidate.average_score()
        );
        println!("  Total LM calls: {}", result.total_lm_calls);
    }

    println!("\n=== All Examples Complete ===");
    Ok(())
}
