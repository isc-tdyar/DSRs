/*
Unit tests for BootstrapFewShot and BootstrapFewShotWithRandomSearch optimizers.
These tests validate the optimizer logic without requiring API calls.
*/

#[cfg(test)]
mod bootstrap_tests {
    use dspy_rs::{
        BootstrapFewShot, LmUsage, example, optimizer::mipro::Trace,
    };

    #[test]
    fn test_bootstrap_builder() {
        let optimizer = BootstrapFewShot::builder()
            .max_bootstrapped_demos(5)
            .max_labeled_demos(20)
            .metric_threshold(0.7)
            .seed(42)
            .build();

        assert_eq!(optimizer.max_bootstrapped_demos, 5);
        assert_eq!(optimizer.max_labeled_demos, 20);
        assert_eq!(optimizer.metric_threshold, 0.7);
        assert_eq!(optimizer.seed, Some(42));
    }

    #[test]
    fn test_bootstrap_sample_trainset_no_sampling() {
        let optimizer = BootstrapFewShot::builder()
            .max_labeled_demos(10)
            .build();

        let examples = vec![
            example! { "x": "input" => "1" },
            example! { "x": "input" => "2" },
            example! { "x": "input" => "3" },
        ];

        let sampled = optimizer.sample_trainset(examples.clone());
        assert_eq!(sampled.len(), 3);
    }

    #[test]
    fn test_bootstrap_sample_trainset_with_sampling() {
        let optimizer = BootstrapFewShot::builder()
            .max_labeled_demos(2)
            .seed(42)
            .build();

        let examples = vec![
            example! { "x": "input" => "1" },
            example! { "x": "input" => "2" },
            example! { "x": "input" => "3" },
            example! { "x": "input" => "4" },
        ];

        let sampled = optimizer.sample_trainset(examples.clone());
        assert_eq!(sampled.len(), 2);
    }

    #[test]
    fn test_trace_to_demo() {
        let inputs = example! {
            "question": "input" => "What is 2+2?",
        };
        let outputs = dspy_rs::Prediction::new(
            vec![("answer".to_string(), serde_json::json!("4"))].into_iter().collect(),
            LmUsage::default()
        );

        let trace = Trace::new(inputs.clone(), outputs, Some(1.0));
        let demo = trace.to_demo();

        assert_eq!(demo.data.get("question").unwrap().as_str().unwrap(), "What is 2+2?");
        assert_eq!(demo.data.get("answer").unwrap().as_str().unwrap(), "4");
    }

    #[test]
    fn test_trace_is_successful() {
        let inputs = example! { "x": "input" => "1" };
        let outputs = dspy_rs::Prediction::new(
            vec![("y".to_string(), serde_json::json!("2"))].into_iter().collect(),
            LmUsage::default()
        );

        let trace_high = Trace::new(inputs.clone(), outputs.clone(), Some(0.8));
        let trace_low = Trace::new(inputs.clone(), outputs.clone(), Some(0.3));
        let trace_none = Trace::new(inputs, outputs, None);

        assert!(trace_high.is_successful(0.5));
        assert!(!trace_low.is_successful(0.5));
        assert!(!trace_none.is_successful(0.5));
    }

    #[test]
    fn test_select_successful_traces() {
        let optimizer = BootstrapFewShot::builder()
            .max_bootstrapped_demos(2)
            .metric_threshold(0.6)
            .build();

        let inputs = example! { "x": "input" => "1" };
        let outputs = dspy_rs::Prediction::new(
            vec![("y".to_string(), serde_json::json!("2"))].into_iter().collect(),
            LmUsage::default()
        );

        let traces = vec![
            Trace::new(inputs.clone(), outputs.clone(), Some(0.9)),
            Trace::new(inputs.clone(), outputs.clone(), Some(0.7)),
            Trace::new(inputs.clone(), outputs.clone(), Some(0.5)),
            Trace::new(inputs.clone(), outputs.clone(), Some(0.3)),
        ];

        let selected = optimizer.select_successful_traces(&traces);

        // Should select traces with score >= 0.6, sorted by score descending
        assert_eq!(selected.len(), 2);
        assert_eq!(selected[0].score, Some(0.9));
        assert_eq!(selected[1].score, Some(0.7));
    }

    #[test]
    fn test_traces_to_demos() {
        let optimizer = BootstrapFewShot::builder().build();

        let inputs1 = example! { "q": "input" => "Q1" };
        let outputs1 = dspy_rs::Prediction::new(
            vec![("a".to_string(), serde_json::json!("A1"))].into_iter().collect(),
            LmUsage::default()
        );

        let inputs2 = example! { "q": "input" => "Q2" };
        let outputs2 = dspy_rs::Prediction::new(
            vec![("a".to_string(), serde_json::json!("A2"))].into_iter().collect(),
            LmUsage::default()
        );

        let traces = vec![
            Trace::new(inputs1, outputs1, Some(0.9)),
            Trace::new(inputs2, outputs2, Some(0.8)),
        ];

        let demos = optimizer.traces_to_demos(&traces);

        assert_eq!(demos.len(), 2);
        assert_eq!(demos[0].data.get("q").unwrap().as_str().unwrap(), "Q1");
        assert_eq!(demos[0].data.get("a").unwrap().as_str().unwrap(), "A1");
        assert_eq!(demos[1].data.get("q").unwrap().as_str().unwrap(), "Q2");
        assert_eq!(demos[1].data.get("a").unwrap().as_str().unwrap(), "A2");
    }
}

#[cfg(test)]
mod bootstrap_random_search_tests {
    use dspy_rs::{
        BootstrapFewShot, BootstrapFewShotWithRandomSearch, example,
        optimizer::bootstrap_random_search::ProgramCandidate,
    };

    #[test]
    fn test_bootstrap_random_search_builder() {
        let base = BootstrapFewShot::builder().build();
        let devset = vec![example! { "x": "input" => "1" }];

        let optimizer = BootstrapFewShotWithRandomSearch::builder()
            .base_optimizer(base)
            .num_candidate_programs(10)
            .dev_set(devset.clone())
            .max_concurrency(4)
            .seed(42)
            .build();

        assert_eq!(optimizer.num_candidate_programs, 10);
        assert_eq!(optimizer.dev_set.len(), 1);
        assert_eq!(optimizer.max_concurrency, 4);
        assert_eq!(optimizer.seed, Some(42));
    }

    // Note: derive_candidate_seed is private, tested indirectly through generate_candidates

    #[test]
    fn test_program_candidate_creation() {
        let demos = vec![
            example! { "q": "input" => "Q1", "a": "output" => "A1" },
            example! { "q": "input" => "Q2", "a": "output" => "A2" },
        ];

        let candidate = ProgramCandidate::new(demos.clone(), 0, 42);

        assert_eq!(candidate.demos.len(), 2);
        assert_eq!(candidate.id, 0);
        assert_eq!(candidate.seed, 42);
        assert_eq!(candidate.score, 0.0);
    }

    #[test]
    fn test_program_candidate_with_score() {
        let demos = vec![example! { "x": "input" => "1" }];
        let candidate = ProgramCandidate::new(demos, 0, 42).with_score(0.85);

        assert_eq!(candidate.score, 0.85);
    }

    // Note: select_best_candidate is private, tested indirectly through compile()
}
