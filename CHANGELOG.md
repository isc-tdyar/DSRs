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

- **Core API Enhancements**:
  - Added `Trace::to_demo()` method for converting execution traces to demonstrations
  - Added `Trace::is_successful(threshold)` method for filtering traces by score
  - Added `Optimizable::update_signature_demos()` method for safe demonstration injection
  - Made BootstrapFewShot helper methods public for reuse in derived optimizers

### Technical Notes

- BootstrapFewShot optimizer provides pure Rust implementation without Python dependencies
- Random search evaluation is sequential due to Rust ownership constraints (requires `&mut module`)
- `max_concurrency` parameter kept for API consistency but does not enable parallel evaluation
- All optimizers support deterministic behavior with optional seed configuration
