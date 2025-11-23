# GEPA Optimizer API Contract

**Version**: 1.0.0
**Date**: 2025-11-23
**Location**: `crates/dspy-rs/src/optimizer/gepa.rs`

## Overview

GEPA (Genetic-Pareto) optimizer provides reflective prompt optimization through evolutionary search with LLM-driven mutations and Pareto-based candidate selection.

**Key Characteristics**:
- **Requires**: FeedbackEvaluator trait (not just Evaluator)
- **Returns**: GEPAResult with comprehensive optimization details
- **Async**: All optimization methods are async
- **Builder Pattern**: Configuration via `GEPA::builder()`

---

## Public API

### 1. GEPA Builder

**Constructor**:
```rust
pub fn builder() -> GEPABuilder
```

**Builder Methods**:

```rust
impl GEPABuilder {
    /// Number of evolutionary iterations (Default: 20)
    pub fn num_iterations(self, value: usize) -> Self

    /// Size of minibatch for trace collection (Default: 25)
    pub fn minibatch_size(self, value: usize) -> Self

    /// Number of trials per candidate evaluation (Default: 10)
    /// Note: Currently unused in implementation
    pub fn num_trials(self, value: usize) -> Self

    /// Temperature for LLM-based mutations (Default: 1.0)
    /// Higher = more creative mutations
    pub fn temperature(self, value: f32) -> Self

    /// Track detailed statistics (Default: true)
    /// Enables evolution_history and frontier_history
    pub fn track_stats(self, value: bool) -> Self

    /// Track best outputs on validation set (Default: false)
    /// Note: Currently not implemented
    pub fn track_best_outputs(self, value: bool) -> Self

    /// Maximum total rollouts (budget control)
    /// None = no limit (Default)
    pub fn max_rollouts(self, value: Option<usize>) -> Self

    /// Maximum LM calls (budget control)
    /// None = no limit (Default)
    /// Note: Currently not enforced (known issue)
    pub fn max_lm_calls(self, value: Option<usize>) -> Self

    /// Optional separate LM for meta-prompting
    /// (reflection and mutation)
    /// None = use global default LM
    pub fn prompt_model(self, value: Option<LM>) -> Self
    pub fn maybe_prompt_model(self, value: Option<LM>) -> Self

    /// Optional validation set for Pareto evaluation
    /// None = use training set (Default)
    pub fn valset(self, value: Option<Vec<Example>>) -> Self
    pub fn maybe_valset(self, value: Option<Vec<Example>>) -> Self

    /// Build the GEPA optimizer
    pub fn build(self) -> GEPA
}
```

**Example**:
```rust
let optimizer = GEPA::builder()
    .num_iterations(20)
    .minibatch_size(25)
    .temperature(1.0)
    .track_stats(true)
    .max_rollouts(Some(100))
    .build();
```

---

### 2. Compilation Methods

#### Standard Optimizer Trait Method (Error)

```rust
impl Optimizer for GEPA {
    async fn compile<M>(
        &self,
        module: &mut M,
        trainset: Vec<Example>
    ) -> Result<()>
    where
        M: Module + Optimizable + Evaluator
}
```

**Behavior**: Returns error guiding user to implement FeedbackEvaluator

**Error Message**:
```
"GEPA requires the module to implement FeedbackEvaluator trait.
 Please implement feedback_metric() method that returns FeedbackMetric."
```

**Why**: GEPA needs textual feedback for LLM reflection, not just numeric scores

---

#### Recommended Method (with Feedback)

```rust
impl GEPA {
    pub async fn compile_with_feedback<M>(
        &self,
        module: &mut M,
        trainset: Vec<Example>
    ) -> Result<GEPAResult>
    where
        M: Module + Optimizable + FeedbackEvaluator
}
```

**Parameters**:
- `module`: Mutable reference to module implementing FeedbackEvaluator
- `trainset`: Training examples for optimization

**Returns**: `Result<GEPAResult>` with comprehensive optimization details

**Errors**:
- Empty training set
- LLM reflection/mutation failures
- Module forward/evaluation errors

**Side Effects**:
- Modifies `module` by updating best instruction at end
- Makes LM API calls for reflection and mutation
- Executes module on training/validation sets

**Example**:
```rust
let mut module = SimpleQAModule::builder().build();
let trainset = create_training_data();

let result = optimizer.compile_with_feedback(&mut module, trainset).await?;

println!("Best instruction: {}", result.best_candidate.instruction);
println!("Final score: {:.3}", result.best_candidate.average_score());
```

---

### 3. GEPAResult Structure

**Definition**:
```rust
pub struct GEPAResult {
    pub best_candidate: GEPACandidate,
    pub all_candidates: Vec<GEPACandidate>,
    pub total_rollouts: usize,
    pub total_lm_calls: usize,
    pub evolution_history: Vec<(usize, f32)>,
    pub highest_score_achieved_per_val_task: Vec<f32>,
    pub best_outputs_valset: Option<Vec<Prediction>>,
    pub frontier_history: Vec<ParetoStatistics>,
}
```

**Field Descriptions**:

| Field | Type | Description |
|-------|------|-------------|
| `best_candidate` | `GEPACandidate` | Best candidate by average score across all examples |
| `all_candidates` | `Vec<GEPACandidate>` | All candidates evaluated during optimization |
| `total_rollouts` | `usize` | Total module executions (traces + evaluations) |
| `total_lm_calls` | `usize` | Total LLM API calls for reflection/mutation |
| `evolution_history` | `Vec<(usize, f32)>` | `(generation, best_score)` tuples tracking progress |
| `highest_score_achieved_per_val_task` | `Vec<f32>` | Currently empty (TODO) |
| `best_outputs_valset` | `Option<Vec<Prediction>>` | Currently None (TODO if track_best_outputs enabled) |
| `frontier_history` | `Vec<ParetoStatistics>` | Pareto frontier stats at each generation |

**Serialization**: Fully serializable via serde (JSON, etc.)

---

## Trait Requirements

### FeedbackEvaluator Trait

**Location**: `crates/dspy-rs/src/evaluate/mod.rs`

**Definition**:
```rust
pub trait FeedbackEvaluator {
    async fn feedback_metric(
        &self,
        example: &Example,
        prediction: &Prediction
    ) -> FeedbackMetric;

    // Default batch evaluation implementation provided
    async fn batch_feedback_metric(
        &self,
        examples: Vec<Example>,
        predictions: Vec<Prediction>
    ) -> Vec<FeedbackMetric> {
        // Default implementation calls feedback_metric in parallel
    }
}

pub struct FeedbackMetric {
    pub score: f32,       // Numeric score for Pareto comparison
    pub feedback: String, // Textual feedback for LLM reflection
}
```

**Implementation Example**:
```rust
impl FeedbackEvaluator for SimpleQAModule {
    async fn feedback_metric(
        &self,
        example: &Example,
        prediction: &Prediction
    ) -> FeedbackMetric {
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

**Best Practices**:
- **Score**: Normalize to 0.0-1.0 range for consistent Pareto comparison
- **Feedback**: Be concise but informative (used in LLM prompts)
- **Feedback**: Include expected vs actual values for context
- **Feedback**: Use symbols (✓, ✗, ⚠) for quick visual parsing

---

## Internal LLM Signatures

**Note**: These are used internally by GEPA and not directly exposed in API.

### ReflectOnTrace

```rust
#[Signature]
struct ReflectOnTrace {
    /// Current instruction for the module
    #[input]
    pub current_instruction: String,

    /// Execution traces showing inputs, outputs, and evaluation feedback
    #[input]
    pub traces: String,

    /// Description of what the module should accomplish
    #[input]
    pub task_description: String,

    /// Analysis of weaknesses and specific improvement suggestions
    #[output]
    pub reflection: String,
}
```

**Purpose**: Analyzes execution traces to identify weaknesses

---

### ProposeImprovedInstruction

```rust
#[Signature]
struct ProposeImprovedInstruction {
    /// The current instruction
    #[input]
    pub current_instruction: String,

    /// Reflection on weaknesses and improvement suggestions
    #[input]
    pub reflection: String,

    /// Execution traces and feedback from recent rollouts
    #[input]
    pub traces_and_feedback: String,

    /// An improved instruction that addresses the identified weaknesses
    #[output]
    pub improved_instruction: String,
}
```

**Purpose**: Generates improved instruction based on reflection

---

### SelectModuleToImprove

```rust
#[Signature]
struct SelectModuleToImprove {
    /// List of modules with their current instructions and performance
    #[input]
    pub module_summary: String,

    /// Recent execution traces showing module interactions
    #[input]
    pub execution_traces: String,

    /// Name of the module to optimize and reasoning
    #[output]
    pub selected_module: String,
}
```

**Purpose**: Selects which module to optimize (multi-module support)
**Status**: Currently unused, reserved for future multi-module optimization

---

## Usage Patterns

### Basic Usage

```rust
use dspy_rs::*;

// 1. Configure global LM
configure(LM::builder()
    .model("openai:gpt-4o-mini".to_string())
    .build()
    .await?);

// 2. Create module implementing FeedbackEvaluator
let mut module = SimpleQAModule::builder().build();

// 3. Prepare training data
let trainset = vec![
    example! { "question": "input" => "What is 2+2?", "answer": "output" => "4" },
    example! { "question": "input" => "What is the capital of France?", "answer": "output" => "Paris" },
];

// 4. Create and run optimizer
let optimizer = GEPA::builder()
    .num_iterations(10)
    .minibatch_size(5)
    .track_stats(true)
    .build();

let result = optimizer.compile_with_feedback(&mut module, trainset).await?;

// 5. Access results
println!("Best instruction: {}", result.best_candidate.instruction);
println!("Final score: {:.3}", result.best_candidate.average_score());

// 6. Module is now optimized with best instruction
```

---

### Advanced: Dual-Model Setup

```rust
// Use expensive model for task execution
configure(LM::builder()
    .model("openai:gpt-4o".to_string())
    .build()
    .await?);

// Use cheaper model for meta-prompting (reflection/mutation)
let prompt_model = LM::builder()
    .model("openai:gpt-4o-mini".to_string())
    .build()
    .await?;

let optimizer = GEPA::builder()
    .num_iterations(20)
    .prompt_model(Some(prompt_model))  // Separate LM for mutations
    .build();

let result = optimizer.compile_with_feedback(&mut module, trainset).await?;
```

---

### Advanced: Budget-Constrained Optimization

```rust
let optimizer = GEPA::builder()
    .num_iterations(100)  // High iteration count
    .max_rollouts(Some(200))  // But limited by budget
    .track_stats(true)
    .build();

let result = optimizer.compile_with_feedback(&mut module, trainset).await?;

// Check budget usage
println!("Completed {} rollouts", result.total_rollouts);
println!("Made {} LM calls", result.total_lm_calls);

// Verify budget was respected
assert!(result.total_rollouts <= 200);
```

---

### Advanced: Evolution Tracking

```rust
let optimizer = GEPA::builder()
    .num_iterations(20)
    .track_stats(true)  // Required for evolution tracking
    .build();

let result = optimizer.compile_with_feedback(&mut module, trainset).await?;

// Print evolution trajectory
println!("\n=== Evolution History ===");
for (gen, score) in &result.evolution_history {
    println!("Generation {}: {:.3}", gen, score);
}

// Print frontier diversity
println!("\n=== Frontier Evolution ===");
for (gen, stats) in result.frontier_history.iter().enumerate() {
    println!("Gen {}: {} candidates, avg coverage {:.2}",
        gen, stats.num_candidates, stats.avg_coverage);
}

// Analyze improvement
let initial_score = result.evolution_history[0].1;
let final_score = result.evolution_history.last().unwrap().1;
let improvement = final_score - initial_score;
println!("\nImprovement: {:.3} ({:.1}%)",
    improvement, improvement / initial_score * 100.0);
```

---

## Performance Considerations

### Parallel Evaluation

```rust
// Candidates are evaluated in parallel using futures::join_all
// Performance scales with number of examples and LLM latency
async fn evaluate_candidate(module, examples, candidate) {
    let futures: Vec<_> = examples
        .iter()
        .map(|ex| async { module.forward(ex).await })
        .collect();

    futures::join_all(futures).await
}
```

**Implications**:
- Fast evaluation on many examples
- Limited by LLM API rate limits
- Consider async concurrency limits

---

### Budget Planning

**Typical Budget**:
- Rollouts = `num_iterations` × (`minibatch_size` + `num_examples`)
- LM Calls = `num_iterations` × 2 (reflection + proposal per iteration)

**Example**:
```
num_iterations = 20
minibatch_size = 25
num_examples = 10

Expected rollouts = 20 × (25 + 10) = 700
Expected LM calls = 20 × 2 = 40
```

**Budget Recommendations**:
- Set `max_rollouts` to 2-3× expected rollouts for safety
- Set `max_lm_calls` to 2× expected calls (currently not enforced)

---

## Error Handling

### Common Errors

**1. FeedbackEvaluator Not Implemented**:
```
Error: GEPA requires the module to implement FeedbackEvaluator trait.
```
**Solution**: Implement `feedback_metric()` method returning `FeedbackMetric`

**2. Empty Training Set**:
```
Error: Training set cannot be empty
```
**Solution**: Provide at least one training example

**3. LLM API Failure**:
```
Error: LLM request failed: [API error details]
```
**Solution**: Check API key, network, rate limits

**4. Module Evaluation Failure**:
```
Error: Module forward failed: [specific error]
```
**Solution**: Debug module implementation, check input format

---

## API Stability

**Current Version**: 1.0.0

**Stability Guarantees**:
- ✅ `GEPA::builder()` and all builder methods - **Stable**
- ✅ `compile_with_feedback()` signature - **Stable**
- ✅ `GEPAResult` structure - **Stable**
- ⚠️ `GEPACandidate` fields - **May add optional fields**
- ⚠️ `ParetoStatistics` - **May add metrics**

**Known Issues** (may change):
- `max_lm_calls` not enforced (will be fixed)
- Non-deterministic sampling (may add seed parameter)
- `track_best_outputs` not implemented (may be added)

**Breaking Changes Policy**:
- Major version bump for breaking changes
- Deprecated features supported for one minor version
- Migration guides provided for breaking changes

---

## See Also

- **Data Model**: `../data-model.md` - Entity structures and relationships
- **Quickstart**: `../quickstart.md` - Step-by-step usage guide
- **Research**: `../research.md` - Implementation analysis and decisions
- **Implementation**: `crates/dspy-rs/src/optimizer/gepa.rs` - Source code
- **Pareto Frontier**: `crates/dspy-rs/src/optimizer/pareto.rs` - Frontier implementation
- **Examples**: `crates/dspy-rs/examples/13-optimize-gepa.rs` - Full working example
