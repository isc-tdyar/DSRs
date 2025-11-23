/*
Integration tests for GEPA optimizer with real OpenAI API.
These tests verify end-to-end functionality but require OPENAI_API_KEY.
Run with: cargo test --test gepa_integration_test -- --ignored
*/

#[cfg(test)]
mod gepa_integration {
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
        async fn feedback_metric(
            &self,
            example: &Example,
            prediction: &Prediction,
        ) -> FeedbackMetric {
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

            let exact_match = expected.trim().eq_ignore_ascii_case(predicted.trim());
            let score = if exact_match { 1.0 } else { 0.0 };
            let feedback = format!("Expected: '{}', Got: '{}'", expected, predicted);

            FeedbackMetric {
                score,
                feedback,
                metadata: HashMap::new(),
            }
        }
    }

    fn create_test_data() -> Vec<Example> {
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
        ]
    }

    #[tokio::test]
    #[ignore] // Requires OPENAI_API_KEY
    async fn test_gepa_basic_evolution() -> Result<()> {
        // Configure LM
        configure(
            LM::builder()
                .model("openai:gpt-4o-mini".to_string())
                .build()
                .await?,
            ChatAdapter {},
        );

        let trainset = create_test_data();
        let mut module = SimpleQAModule::builder().build();

        // Create GEPA optimizer
        let optimizer = GEPA::builder()
            .num_iterations(3)
            .minibatch_size(2)
            .track_stats(true)
            .build();

        // Run optimization
        let result = optimizer
            .compile_with_feedback(&mut module, trainset)
            .await?;

        // Verify evolution history exists
        assert!(
            !result.evolution_history.is_empty(),
            "Evolution history should not be empty"
        );
        assert!(
            !result.evolution_history.is_empty(),
            "Should have at least one generation"
        );

        // Verify best candidate exists
        assert!(
            result.best_candidate.average_score() >= 0.0,
            "Best candidate should have valid score"
        );

        // Verify statistics
        assert!(
            result.total_rollouts > 0,
            "Should have performed some rollouts"
        );

        Ok(())
    }

    #[tokio::test]
    #[ignore] // Requires OPENAI_API_KEY
    async fn test_gepa_evolution_tracking() -> Result<()> {
        configure(
            LM::builder()
                .model("openai:gpt-4o-mini".to_string())
                .build()
                .await?,
            ChatAdapter {},
        );

        let trainset = create_test_data();
        let mut module = SimpleQAModule::builder().build();

        let optimizer = GEPA::builder()
            .num_iterations(5)
            .minibatch_size(3)
            .track_stats(true)
            .build();

        let result = optimizer
            .compile_with_feedback(&mut module, trainset)
            .await?;

        // Verify evolution history length
        assert!(
            !result.evolution_history.is_empty(),
            "Evolution history should have entries"
        );

        // Verify frontier history exists
        assert!(
            !result.frontier_history.is_empty(),
            "Frontier history should have entries"
        );

        // Verify scores don't decrease significantly (allowing for some variance)
        if result.evolution_history.len() >= 2 {
            let initial_score = result.evolution_history[0].1;
            let final_score = result.evolution_history.last().unwrap().1;
            assert!(
                final_score >= initial_score - 0.2,
                "Final score should not be significantly worse than initial: {} vs {}",
                final_score,
                initial_score
            );
        }

        Ok(())
    }

    #[tokio::test]
    #[ignore] // Requires OPENAI_API_KEY
    async fn test_gepa_budget_limits() -> Result<()> {
        configure(
            LM::builder()
                .model("openai:gpt-4o-mini".to_string())
                .build()
                .await?,
            ChatAdapter {},
        );

        let trainset = create_test_data();
        let mut module = SimpleQAModule::builder().build();

        let optimizer = GEPA::builder()
            .num_iterations(100)
            .maybe_max_rollouts(Some(30))
            .track_stats(true)
            .build();

        let result = optimizer
            .compile_with_feedback(&mut module, trainset)
            .await?;

        // Verify max_rollouts budget was respected
        assert!(
            result.total_rollouts <= 30,
            "Should not exceed max_rollouts: {} > 30",
            result.total_rollouts
        );

        // Verify early termination (didn't complete all 100 iterations)
        assert!(
            result.evolution_history.len() < 100,
            "Should terminate early due to budget: {} iterations",
            result.evolution_history.len()
        );

        // TODO: max_lm_calls not enforced - tracked for future enhancement

        Ok(())
    }

    #[tokio::test]
    #[ignore] // Requires OPENAI_API_KEY
    async fn test_gepa_dual_model() -> Result<()> {
        configure(
            LM::builder()
                .model("openai:gpt-4o-mini".to_string())
                .build()
                .await?,
            ChatAdapter {},
        );

        let trainset = create_test_data();
        let mut module = SimpleQAModule::builder().build();

        // Create separate LM for meta-prompting
        let prompt_model = LM::builder()
            .model("openai:gpt-4o-mini".to_string())
            .build()
            .await?;

        let optimizer = GEPA::builder()
            .num_iterations(3)
            .minibatch_size(2)
            .maybe_prompt_model(Some(prompt_model))
            .track_stats(true)
            .build();

        let result = optimizer
            .compile_with_feedback(&mut module, trainset)
            .await?;

        // Verify optimization completes successfully with dual-model setup
        assert!(
            result.best_candidate.average_score() >= 0.0,
            "Should complete optimization successfully"
        );
        assert!(
            !result.evolution_history.is_empty(),
            "Should have evolution history"
        );

        Ok(())
    }
}
