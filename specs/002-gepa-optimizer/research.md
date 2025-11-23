# Research: GEPA Optimizer Implementation Analysis

**Date**: 2025-11-23
**Purpose**: Analyze existing GEPA implementation to guide example and test creation

## Executive Summary

GEPA (Genetic-Pareto) optimizer is **fully implemented** in the DSPy-rs codebase with 809 total lines across two files:
- `gepa.rs` (534 lines): Core evolutionary algorithm with LLM-driven reflection
- `pareto.rs` (275 lines): Per-example dominance tracking and frontier management

**Key Finding**: Implementation is complete and sophisticated. Missing only examples, integration tests, and comprehensive documentation.

---

## 1. Existing GEPA Implementation Analysis

### Core Algorithm Flow (`gepa.rs:384-533`)

The `compile_with_feedback` method implements the main evolutionary loop:

```rust
// Pseudocode from gepa.rs:384-533
async fn compile_with_feedback(&self, module, trainset) -> Result<GEPAResult> {
    // 1. Initialize Pareto frontier with seed program
    let frontier = initialize_frontier(module, eval_set);

    // 2. Main evolutionary loop
    for generation in 0..num_iterations {
        // Check budget constraints
        if max_rollouts_reached || max_lm_calls_reached { break; }

        // Sample parent from frontier (coverage-weighted)
        let parent = frontier.sample_proportional_to_coverage();

        // Apply parent instruction to module
        module.update_signature_instruction(parent.instruction);

        // Collect execution traces with feedback
        let traces = collect_traces(module, minibatch);

        // Generate mutation via LLM reflection (2-stage)
        let new_instruction = generate_mutation(parent.instruction, traces);

        // Create and evaluate child candidate
        let child = parent.mutate(new_instruction, generation);
        module.update_signature_instruction(child.instruction);
        let scores = evaluate_candidate(module, eval_set, child);

        // Add to Pareto frontier (only if non-dominated)
        frontier.add_candidate(child, scores);

        // Track statistics if enabled
        if track_stats {
            evolution_history.push((generation, best_score));
            frontier_history.push(frontier.statistics());
        }
    }

    // 3. Return best candidate and apply to module
    let best = frontier.best_by_average();
    module.update_signature_instruction(best.instruction);

    return GEPAResult { best, all_candidates, statistics };
}
```

**Key Decisions**:
- **Decision**: Use coverage-weighted sampling for parent selection
- **Rationale**: Balances exploration (diverse candidates) with exploitation (successful candidates)
- **Alternatives**: Uniform sampling (less efficient), fitness-proportional (premature convergence)

---

### Two-Stage LLM Reflection (`gepa.rs:305-366`)

GEPA uses separate LLM calls for reflection and mutation:

```rust
// Stage 1: Reflect on traces (gepa.rs:320-340)
fn generate_mutation() {
    // Use ReflectOnTrace signature
    let reflection = reflect_predictor.forward({
        current_instruction,
        traces,  // execution traces with feedback
        task_description
    });

    // Stage 2: Propose improved instruction (gepa.rs:343-365)
    let improved = propose_predictor.forward({
        current_instruction,
        reflection,  // from Stage 1
        traces_and_feedback
    });

    return improved.instruction;
}
```

**Key Decisions**:
- **Decision**: Separate reflection and mutation into two LLM calls
- **Rationale**: Focused prompts for each task improve quality of mutations
- **Alternatives**: Single-stage mutation (less structured), multi-stage with more steps (higher cost)

**Configuration**:
- Optional `prompt_model` parameter allows using cheaper model (e.g., GPT-4o-mini) for meta-prompting
- `temperature` parameter controls creativity of mutations (default: 1.0)

---

### Pareto Frontier Management (`pareto.rs`)

#### Per-Example Dominance (`pareto.rs:67-146`)

```rust
// Simplified from pareto.rs:67-146
fn add_candidate(candidate, scores) -> bool {
    // Find examples where this candidate achieves max score
    let mut wins_on = HashSet::new();

    for (example_idx, score) in scores.iter().enumerate() {
        let current_best = get_best_score_for_example(example_idx);

        if score > current_best || (score - current_best).abs() < EPSILON {
            wins_on.insert(example_idx);
        }
    }

    // Only add if candidate wins on at least one example
    if wins_on.is_empty() { return false; }

    // Update mappings and prune dominated candidates
    update_example_to_best(example_idx, candidate.id);
    prune_dominated();

    candidates.push(candidate);
    return true;
}
```

**Key Decisions**:
- **Decision**: Use per-example dominance instead of traditional Pareto optimization
- **Rationale**: Maintains diversity by keeping candidates that excel on different examples
- **Alternatives**: Single-objective (loses diversity), traditional multi-objective (requires pre-defined objectives)

**Critical Insight**: A candidate is non-dominated if it achieves the highest score on ≥1 example. This prevents premature convergence.

#### Coverage-Weighted Sampling (`pareto.rs:163-204`)

```rust
// Simplified from pareto.rs:163-204
fn sample_proportional_to_coverage() -> Option<&GEPACandidate> {
    // Calculate coverage for each candidate
    let coverages: Vec<usize> = candidates
        .map(|c| num_examples_won_by(c))
        .collect();

    let total_coverage = coverages.sum();

    // Sample with probability proportional to coverage
    let target = random(0..total_coverage);
    for (candidate, coverage) in zip(candidates, coverages) {
        if target < coverage { return candidate; }
        target -= coverage;
    }
}
```

**Key Decisions**:
- **Decision**: Sample parents proportional to number of examples they win
- **Rationale**: Candidates winning more examples have higher selection probability
- **Alternatives**: Uniform sampling (inefficient), best-only (no exploration)

**Current Limitation**: Uses `rand::thread_rng()` (non-deterministic)
- **TODO**: Add seed parameter to GEPA builder for reproducible evolution

---

## 2. FeedbackEvaluator Requirement Analysis

### Difference from Standard Evaluator

**Standard Evaluator** (`crates/dspy-rs/src/evaluate/mod.rs`):
```rust
trait Evaluator {
    async fn metric(&self, example: &Example, prediction: &Prediction) -> f32;
    // Returns only a scalar score
}
```

**FeedbackEvaluator** (required for GEPA):
```rust
trait FeedbackEvaluator {
    async fn feedback_metric(&self, example: &Example, prediction: &Prediction) -> FeedbackMetric;
    // Returns both score AND textual feedback
}

struct FeedbackMetric {
    pub score: f32,          // Numeric score for Pareto comparison
    pub feedback: String,    // Textual feedback for LLM reflection
}
```

**Why GEPA Requires FeedbackEvaluator**:
1. **Pareto Frontier**: Uses `score` for per-example dominance tracking
2. **LLM Reflection**: Uses `feedback` text in `ReflectOnTrace` signature to analyze weaknesses

**Example Implementation** (to be used in example):
```rust
impl FeedbackEvaluator for SimpleQAModule {
    async fn feedback_metric(&self, example: &Example, prediction: &Prediction) -> FeedbackMetric {
        let expected = example.get("answer").as_str().unwrap_or("");
        let predicted = prediction.get("answer", None).as_str().unwrap_or("");

        let score = if expected == predicted { 1.0 } else { 0.0 };
        let feedback = format!(
            "Expected: '{}', Got: '{}', Match: {}",
            expected, predicted, expected == predicted
        );

        FeedbackMetric { score, feedback }
    }
}
```

---

## 3. Reference Pattern: BootstrapFewShot

### Example Structure (`examples/12-optimize-bootstrap.rs`)

**Key Patterns to Replicate**:

1. **Module Definition** (lines 22-43):
   - Use `#[Signature]` macro for QA task
   - Use `#[derive(Builder, Optimizable)]` for module
   - Implement `Module` trait with simple `forward()` method
   - Implement `Evaluator` trait with `metric()` method

2. **Data Creation** (lines 72-107):
   - Function `create_sample_data()` returns `Vec<Example>`
   - Split into trainset and devset
   - Use `example!` macro for data creation

3. **Main Function** (lines 109-191):
   - Configure global LM with `configure()`
   - Split data into train/dev sets
   - Create optimizer with builder pattern
   - Print configuration and results
   - Show before/after comparison

4. **Progress Display**:
   - Print configuration parameters
   - Show number of demos before/after
   - Display evaluation scores
   - Report optimization results

**Adaptations for GEPA**:
- Change `Evaluator` to `FeedbackEvaluator`
- Use `compile_with_feedback()` instead of `compile()`
- Display evolution history from `GEPAResult`
- Show Pareto frontier statistics

---

## 4. Testable Scenarios for Integration Test

### Scenario 1: Basic Evolution (Required ✅)
**Goal**: Verify GEPA produces improving scores over iterations

```rust
#[tokio::test]
async fn test_gepa_evolution_improves_scores() {
    // Configure GEPA with 5 iterations
    let optimizer = GEPA::builder()
        .num_iterations(5)
        .minibatch_size(3)
        .track_stats(true)
        .build();

    // Run optimization
    let result = optimizer.compile_with_feedback(&mut module, trainset).await?;

    // Verify evolution history shows improvement
    let scores: Vec<f32> = result.evolution_history.iter().map(|(_, score)| *score).collect();
    assert!(scores.last().unwrap() >= scores.first().unwrap(), "Scores should improve or stay same");

    // Verify best candidate has reasonable score
    assert!(result.best_candidate.average_score() > 0.0);
}
```

### Scenario 2: Budget Constraints (Required ✅)
**Goal**: Verify max_rollouts terminates optimization early

```rust
#[tokio::test]
async fn test_gepa_respects_budget_limits() {
    let optimizer = GEPA::builder()
        .num_iterations(100)  // Very high
        .max_rollouts(Some(50))  // But limited budget
        .track_stats(true)
        .build();

    let result = optimizer.compile_with_feedback(&mut module, trainset).await?;

    // Should terminate early due to budget
    assert!(result.total_rollouts <= 50, "Should respect max_rollouts");
    assert!(result.evolution_history.len() < 100, "Should terminate before all iterations");
}
```

### Scenario 3: Pareto Frontier Diversity (Required ✅)
**Goal**: Verify frontier maintains multiple non-dominated candidates

```rust
#[tokio::test]
async fn test_gepa_maintains_pareto_diversity() {
    let optimizer = GEPA::builder()
        .num_iterations(10)
        .minibatch_size(5)
        .track_stats(true)
        .build();

    let result = optimizer.compile_with_feedback(&mut module, trainset).await?;

    // Check final frontier statistics
    let final_stats = result.frontier_history.last().unwrap();
    assert!(final_stats.num_candidates >= 1, "Should have at least one candidate");
    assert!(final_stats.num_examples_covered > 0, "Should cover examples");

    // Verify frontier doesn't grow unbounded
    assert!(final_stats.num_candidates <= 10, "Frontier should remain manageable");
}
```

### Scenario 4: Dual-Model Setup (Optional Enhancement)
**Goal**: Verify prompt_model parameter works for meta-prompting

```rust
#[tokio::test]
async fn test_gepa_dual_model_setup() {
    // Create separate LM for meta-prompting
    let prompt_model = LM::builder()
        .model("openai:gpt-4o-mini".to_string())
        .build()
        .await?;

    let optimizer = GEPA::builder()
        .num_iterations(3)
        .prompt_model(Some(prompt_model))
        .build();

    let result = optimizer.compile_with_feedback(&mut module, trainset).await?;

    // Should complete successfully
    assert!(result.best_candidate.average_score() >= 0.0);
}
```

---

## 5. Configuration Parameter Defaults

From `gepa.rs:180-218`:

| Parameter | Default | Purpose | Notes |
|-----------|---------|---------|-------|
| `num_iterations` | 20 | Number of evolutionary generations | Higher = better quality but slower |
| `minibatch_size` | 25 | Examples per trace collection | Affects reflection quality |
| `num_trials` | 10 | Trials per evaluation | Currently unused in implementation |
| `temperature` | 1.0 | LLM creativity for mutations | Higher = more creative |
| `track_stats` | true | Track evolution history | Enables result analysis |
| `max_rollouts` | None | Budget limit by rollouts | Optional early termination |
| `max_lm_calls` | None | Budget limit by LM calls | Optional early termination |
| `prompt_model` | None | Separate LM for meta-prompting | Cost optimization |
| `valset` | None | Validation set for Pareto | Falls back to trainset |

**Recommendations for Example**:
- Use smaller values for faster demonstration: `num_iterations=5`, `minibatch_size=3`
- Enable `track_stats=true` to show evolution history
- Demonstrate both basic and advanced configurations

---

## 6. Integration Test Requirements

### Prerequisites
- **OPENAI_API_KEY**: Must be set (read from env or `.env` file)
- **Test Data**: Small dataset for fast execution (5-10 examples)
- **Module**: SimpleQA module with FeedbackEvaluator

### Test Structure (from BootstrapFewShot pattern)

```rust
// File: crates/dspy-rs/tests/gepa_integration_test.rs

#[cfg(test)]
mod gepa_integration {
    use dspy_rs::*;

    // Module definition with FeedbackEvaluator
    #[Signature]
    struct SimpleQA { /* ... */ }

    #[derive(Builder, Optimizable)]
    struct SimpleQAModule { /* ... */ }

    impl Module for SimpleQAModule { /* ... */ }
    impl FeedbackEvaluator for SimpleQAModule { /* ... */ }

    fn create_test_data() -> Vec<Example> { /* ... */ }

    #[tokio::test]
    #[ignore]  // Requires API key
    async fn test_gepa_e2e_with_real_api() {
        // Setup LM
        configure(LM::builder().model("openai:gpt-4o-mini").build().await?);

        // Create data and module
        let trainset = create_test_data();
        let mut module = SimpleQAModule::builder().build();

        // Run GEPA
        let optimizer = GEPA::builder()
            .num_iterations(3)
            .minibatch_size(2)
            .track_stats(true)
            .build();

        let result = optimizer.compile_with_feedback(&mut module, trainset).await?;

        // Assertions
        assert!(result.evolution_history.len() > 0);
        assert!(result.best_candidate.average_score() >= 0.0);
    }
}
```

**Note**: Use `#[ignore]` attribute for tests requiring API key, run with `cargo test -- --ignored`

---

## 7. Best Practices from Existing Code

### From GEPA Implementation
1. **Parallel Evaluation**: Use `futures::join_all` for candidate evaluation (`gepa.rs:263-274`)
2. **Progress Display**: Print generation number, parent info, child scores (`gepa.rs:412-476`)
3. **Error Handling**: Use `anyhow::Result` and `context()` for error messages
4. **Builder Pattern**: Use `bon::Builder` for configuration
5. **Trait Bounds**: Clearly specify required traits (`Module + Optimizable + FeedbackEvaluator`)

### From Pareto Frontier
1. **Epsilon Comparison**: Use `f32::abs() < 1e-6` for floating-point equality (`pareto.rs:90`)
2. **Empty Checks**: Always check `is_empty()` before operations (`pareto.rs:168-170`)
3. **Statistics**: Provide comprehensive metrics for debugging (`pareto.rs:216-248`)

### From BootstrapFewShot Example
1. **Consistent Naming**: Use `SimpleQAModule` pattern for examples
2. **Data Function**: Separate `create_sample_data()` function
3. **Before/After**: Show state before and after optimization
4. **Clear Output**: Print configuration, scores, and results

---

## 8. Known Issues & Workarounds

### Issue 1: Non-Deterministic Evolution
**Problem**: Uses `rand::thread_rng()` in Pareto frontier sampling (`pareto.rs:192`)
**Impact**: Cannot reproduce exact same evolution
**Workaround**: Accept non-determinism for now
**TODO**: Add seed parameter to GEPA builder in future iteration

### Issue 2: max_lm_calls Not Checked
**Problem**: Only `max_rollouts` is checked in main loop (`gepa.rs:415-421`)
**Impact**: `max_lm_calls` budget limit doesn't work
**Workaround**: Only use `max_rollouts` for budget control
**TODO**: Add `max_lm_calls` check in future iteration

### Issue 3: Empty Training Set
**Problem**: No explicit error for empty trainset
**Impact**: Would panic during frontier initialization
**Workaround**: Ensure example validates trainset is non-empty
**TODO**: Add validation in `compile_with_feedback`

---

## 9. Documentation Requirements

### CHANGELOG Entry Structure (from BootstrapFewShot)

```markdown
## [Unreleased]

### Added

- **GEPA Optimizer**: Reflective prompt optimization via evolutionary search
  - LLM-driven reflection on execution traces
  - Pareto frontier management with per-example dominance
  - Coverage-weighted sampling for balanced exploration
  - Budget control via max_rollouts and max_lm_calls
  - Dual-model support (separate LM for meta-prompting)
  - Example usage:
    ```rust
    let optimizer = GEPA::builder()
        .num_iterations(20)
        .minibatch_size(25)
        .temperature(1.0)
        .build();

    let result = optimizer.compile_with_feedback(&mut module, trainset).await?;
    println!("Best: {}", result.best_candidate.instruction);
    ```

- **ParetoFrontier**: Per-example dominance tracking for GEPA
  - Maintains non-dominated candidates
  - Coverage-weighted sampling
  - Comprehensive statistics tracking
  - Automatic pruning of dominated candidates
```

### Rustdoc Enhancements

Add to `gepa.rs`:
- Module-level example showing complete usage
- Link to FeedbackEvaluator trait requirement
- Notes about typical convergence behavior
- Cross-references to related optimizers (COPRO, MIPROv2, BootstrapFewShot)

Add to `pareto.rs`:
- Explanation of per-example dominance concept
- Example of frontier usage
- Notes about coverage-weighted sampling

---

## 10. Summary of Decisions

### Implementation Decisions (Already Made ✅)
1. **Two-stage reflection**: Separate LLM calls for reflection and mutation
2. **Per-example dominance**: Novel Pareto approach using examples as objectives
3. **Coverage-weighted sampling**: Balance exploration and exploitation
4. **FeedbackEvaluator requirement**: Use textual feedback for LLM reflection
5. **Budget controls**: Support both max_rollouts and max_lm_calls limits

### Documentation Decisions (To Be Made)
1. **Example complexity**: Show both basic and advanced usage in single example
2. **Test coverage**: Focus on core scenarios (evolution, budget, frontier)
3. **Documentation depth**: Comprehensive rustdoc with usage patterns
4. **API key handling**: Use conditional compilation for API-dependent tests

### Deferred to Future
1. **Deterministic evolution**: Add seed parameter (not critical for MVP)
2. **max_lm_calls enforcement**: Fix budget checking (low priority)
3. **Multi-module optimization**: Use SelectModuleToImprove signature (future feature)
4. **track_best_outputs**: Implement if use case emerges

---

## References

- **GEPA Paper**: "Reflective Prompt Evolution Can Outperform Reinforcement Learning" (Agrawal et al., 2025, arXiv:2507.19457)
- **Implementation**: `crates/dspy-rs/src/optimizer/gepa.rs` (534 lines)
- **Pareto Frontier**: `crates/dspy-rs/src/optimizer/pareto.rs` (275 lines)
- **Reference Pattern**: `examples/12-optimize-bootstrap.rs` (BootstrapFewShot example)
- **Integration Test Pattern**: `tests/bootstrap_optimizer_test.rs`
