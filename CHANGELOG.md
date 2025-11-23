# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- **BootstrapFewShot Optimizer**: New optimizer that bootstraps few-shot demonstrations from successful training examples
  - Executes modules on training data to collect execution traces
  - Filters traces based on configurable metric threshold
  - Automatically injects best demonstrations into module signatures
  - Supports deterministic sampling with optional seed parameter
  - Progress tracking with kdam progress bars
  - Example usage:
    ```rust
    let optimizer = BootstrapFewShot::builder()
        .max_bootstrapped_demos(10)
        .metric_threshold(0.6)
        .build();
    optimizer.compile(&mut module, trainset).await?;
    ```

- **BootstrapFewShotWithRandomSearch Optimizer**: Extends BootstrapFewShot with random search for optimal configurations
  - Generates multiple candidate programs by shuffling training data
  - Evaluates each candidate on a separate development set
  - Automatically selects and applies the best performing configuration
  - Configurable number of candidate programs
  - Deterministic with seed-based shuffling
  - Progress tracking for candidate evaluation
  - Example usage:
    ```rust
    let base_optimizer = BootstrapFewShot::builder()
        .max_bootstrapped_demos(10)
        .metric_threshold(0.6)
        .build();

    let optimizer = BootstrapFewShotWithRandomSearch::builder()
        .base_optimizer(base_optimizer)
        .num_candidate_programs(5)
        .dev_set(dev_examples)
        .build();

    optimizer.compile(&mut module, trainset).await?;
    ```

- **GEPA Optimizer**: Reflective prompt optimization via evolutionary search with LLM-driven mutations
  - Uses LLM-based reflection on execution traces to identify weaknesses and generate improved instructions
  - Maintains Pareto frontier of non-dominated candidates based on per-example dominance
  - Coverage-weighted sampling for balanced exploration and exploitation
  - Configurable budget controls via `max_rollouts` and `max_lm_calls` parameters
  - Dual-model support: use separate (cheaper) LM for meta-prompting vs task execution
  - Comprehensive tracking: evolution history, Pareto frontier statistics, resource usage
  - Example usage:
    ```rust
    let optimizer = GEPA::builder()
        .num_iterations(20)
        .minibatch_size(25)
        .track_stats(true)
        .build();

    let result = optimizer.compile_with_feedback(&mut module, trainset).await?;
    println!("Best instruction: {}", result.best_candidate.instruction);
    ```

- **ParetoFrontier**: Per-example dominance tracking for GEPA optimizer
  - Maintains non-dominated candidates across multiple examples
  - Coverage-weighted sampling: candidates with higher coverage selected more often
  - Automatic pruning of dominated candidates
  - Comprehensive statistics: num_candidates, avg_coverage, examples covered
  - Supports diversity maintenance through per-example dominance rules

- **Core API Enhancements**:
  - Added `FeedbackEvaluator` trait requiring both score and textual feedback (for GEPA reflection)
  - Added `Trace::to_demo()` method for converting execution traces to demonstrations
  - Added `Trace::is_successful(threshold)` method for filtering traces by score
  - Added `Optimizable::update_signature_demos()` method for safe demonstration injection
  - Made BootstrapFewShot helper methods public for reuse in derived optimizers

### Technical Notes

- BootstrapFewShot optimizer provides pure Rust implementation without Python dependencies
- Random search evaluation is sequential due to Rust ownership constraints (requires `&mut module`)
- `max_concurrency` parameter kept for API consistency but does not enable parallel evaluation
- All optimizers support deterministic behavior with optional seed configuration
- GEPA requires `FeedbackEvaluator` trait (not just `Evaluator`) - returns score + textual feedback for LLM reflection
- GEPA evolution is currently non-deterministic (uses `rand::thread_rng()`) - seed parameter planned for future
- GEPA `max_lm_calls` budget parameter exists but not currently enforced (only `max_rollouts` is checked)
