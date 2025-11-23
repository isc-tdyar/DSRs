# Quickstart: BootstrapFewShot Optimizer

**Feature**: 001-bootstrap-fewshot
**Date**: 2025-11-23

This guide shows how to use the BootstrapFewShot and BootstrapFewShotWithRandomSearch optimizers to improve your DSRs modules with few-shot learning.

---

## Installation

Add to your `Cargo.toml` (already included in DSRs workspace):

```toml
[dependencies]
dspy-rs = "0.1"  # or latest version
```

---

## Basic Usage: BootstrapFewShot

### Step 1: Define Your Task

```rust
use dspy_rs::prelude::*;
use dsrs_macros::Signature;

// Define your task signature
#[Signature]
struct AnswerQuestion {
    /// A question that needs to be answered
    #[input]
    pub question: String,

    /// The answer to the question
    #[output]
    pub answer: String,
}
```

### Step 2: Create a Module with Evaluator

```rust
use bon::Builder;

#[derive(Builder, Clone)]
pub struct QAModule {
    predictor: Predict,
}

impl QAModule {
    pub fn new() -> Self {
        Self {
            predictor: Predict::new(AnswerQuestion::new()),
        }
    }
}

// Implement Module trait
impl Module for QAModule {
    async fn forward(&self, inputs: Example) -> Result<Prediction> {
        self.predictor.forward(inputs).await
    }
}

// Implement Evaluator trait with your metric
impl Evaluator for QAModule {
    async fn metric(&self, example: &Example, prediction: &Prediction) -> f32 {
        // Example: exact match
        let expected = example.get("answer", None).as_str().unwrap_or("");
        let predicted = prediction.get("answer", None).as_str().unwrap_or("");

        if expected.trim().eq_ignore_ascii_case(predicted.trim()) {
            1.0
        } else {
            0.0
        }
    }
}

// Implement Optimizable trait (usually via derive)
impl Optimizable for QAModule {
    fn get_signature(&self) -> &dyn MetaSignature {
        &self.predictor.signature
    }

    fn parameters(&mut self) -> IndexMap<String, &mut dyn Optimizable> {
        IndexMap::new()
    }
}
```

### Step 3: Prepare Training Data

```rust
use dspy_rs::example;

let trainset = vec![
    example! {
        "question": "input" => "What is the capital of France?",
        "answer": "output" => "Paris"
    },
    example! {
        "question": "input" => "What is 2 + 2?",
        "answer": "output" => "4"
    },
    example! {
        "question": "input" => "Who wrote Romeo and Juliet?",
        "answer": "output" => "William Shakespeare"
    },
    // ... add more examples
];
```

### Step 4: Run BootstrapFewShot Optimization

```rust
use dspy_rs::{BootstrapFewShot, Optimizer};

#[tokio::main]
async fn main() -> Result<()> {
    // Setup LM
    dspy_rs::configure()
        .default_lm(
            LM::builder()
                .model("openai:gpt-4o-mini".to_string())
                .build()
                .await?
        );

    // Create module
    let mut module = QAModule::new();

    // Configure optimizer
    let optimizer = BootstrapFewShot::builder()
        .max_bootstrapped_demos(10)  // Add up to 10 demos
        .metric_threshold(0.5)       // Only use successful traces
        .max_labeled_demos(50)       // Process up to 50 examples
        .build();

    // Run optimization
    println!("Optimizing module...");
    optimizer.compile(&mut module, trainset).await?;

    // Module now has demonstrations in its signature!
    println!("Optimization complete!");

    Ok(())
}
```

### Step 5: Test the Optimized Module

```rust
// Create test input
let test_input = example! {
    "question": "input" => "What is the largest planet?"
};

// Run optimized module
let prediction = module.forward(test_input).await?;
println!("Answer: {}", prediction.get("answer", None));
```

**Expected Behavior**: The optimized module now includes few-shot demonstrations in its prompts, improving accuracy on similar questions.

---

## Advanced Usage: Random Search for Best Configuration

When you want to find the best set of demonstrations automatically:

### Step 1: Create Development Set

```rust
// Split your data: 70% train, 30% dev
let (trainset, dev_set) = split_train_dev(&all_examples, 0.7);
```

### Step 2: Configure Random Search

```rust
use dspy_rs::{BootstrapFewShot, BootstrapFewShotWithRandomSearch, Optimizer};

// Configure base optimizer
let base = BootstrapFewShot::builder()
    .max_bootstrapped_demos(10)
    .metric_threshold(0.6)
    .build();

// Configure random search
let optimizer = BootstrapFewShotWithRandomSearch::builder()
    .base_optimizer(base)
    .dev_set(dev_set)
    .num_candidate_programs(15)  // Try 15 different shuffles
    .max_concurrency(4)          // Evaluate 4 candidates in parallel
    .seed(Some(42))              // Reproducible results
    .build();
```

### Step 3: Run Optimization

```rust
println!("Running random search (this may take 10-15 minutes)...");
optimizer.compile(&mut module, trainset).await?;
println!("Best candidate found and applied!");
```

**What Happens**:
1. Generates 15 candidate programs (each with different demo shuffles)
2. Evaluates each candidate on the dev set
3. Selects the highest-scoring candidate
4. Applies that candidate's demonstrations to your module

**Performance**: With 15 candidates and 100 dev examples, expect ~15 minutes on GPT-4.

---

## Common Patterns

### Pattern 1: Quick Optimization (Low Latency)

```rust
let optimizer = BootstrapFewShot::builder()
    .max_bootstrapped_demos(5)   // Fewer demos = faster inference
    .max_labeled_demos(30)       // Process fewer examples
    .metric_threshold(0.7)       // Only high-quality traces
    .build();
```

**Use Case**: When you need fast inference and have high-quality training data.

---

### Pattern 2: Maximum Quality (Willing to Wait)

```rust
let base = BootstrapFewShot::builder()
    .max_bootstrapped_demos(20)
    .max_labeled_demos(200)
    .metric_threshold(0.5)
    .build();

let optimizer = BootstrapFewShotWithRandomSearch::builder()
    .base_optimizer(base)
    .dev_set(dev_set)
    .num_candidate_programs(30)
    .max_concurrency(8)
    .build();
```

**Use Case**: Research or production with quality > latency.

---

### Pattern 3: Distillation (Strong Teacher, Cheap Student)

```rust
// Use GPT-4 to generate demos
let teacher_lm = LM::builder()
    .model("openai:gpt-4".to_string())
    .build()
    .await?;

let optimizer = BootstrapFewShot::builder()
    .max_bootstrapped_demos(15)
    .teacher_model(Some(teacher_lm))  // GPT-4 for traces
    .build();

// Configure module to use cheaper model (GPT-3.5)
dspy_rs::configure()
    .default_lm(
        LM::builder()
            .model("openai:gpt-3.5-turbo".to_string())
            .build()
            .await?
    );

optimizer.compile(&mut module, trainset).await?;

// Module uses GPT-3.5 at inference but has GPT-4 quality demos!
```

**Use Case**: Reduce inference costs while maintaining quality.

---

### Pattern 4: Reproducible Research

```rust
let base = BootstrapFewShot::builder()
    .seed(Some(42))  // Deterministic sampling
    .build();

let optimizer = BootstrapFewShotWithRandomSearch::builder()
    .base_optimizer(base)
    .dev_set(dev_set)
    .seed(Some(42))  // Deterministic shuffling
    .build();

// Run multiple times → identical results
```

**Use Case**: Academic papers, benchmarks, debugging.

---

## Tips & Best Practices

### Training Set Size

- **Minimum**: 20-30 examples (enough for diversity)
- **Recommended**: 50-100 examples (good balance)
- **Maximum**: 200+ examples (diminishing returns)

If you have >200 examples, the optimizer automatically samples down to `max_labeled_demos`.

---

### Development Set Size

- **Minimum**: 30 examples (statistical significance)
- **Recommended**: 100 examples (reliable comparison)

Keep dev set **separate** from training set to avoid overfitting.

---

### Choosing `max_bootstrapped_demos`

- **Fewer demos (5-10)**: Faster inference, lower cost, good for simple tasks
- **More demos (15-30)**: Better quality, slower inference, good for complex tasks

Rule of thumb: Start with 10, increase if quality is insufficient.

---

### Choosing `metric_threshold`

- **Lower (0.3-0.5)**: More demos extracted, even from partial successes
- **Higher (0.7-0.9)**: Only high-quality traces, fewer but better demos

If you get "No successful traces found" error, lower the threshold.

---

### Choosing `num_candidate_programs`

- **Fewer (5-10)**: Faster, good for initial experiments
- **More (15-30)**: Better quality, longer wait, good for final optimization

Diminishing returns after ~20 candidates for most tasks.

---

## Troubleshooting

### Error: "No successful traces found"

**Cause**: All training examples scored below `metric_threshold`.

**Fix**:
1. Lower `metric_threshold` (try 0.3)
2. Improve your module's base performance
3. Check that your metric function is correct
4. Verify training data quality

---

### Error: "Development set cannot be empty"

**Cause**: Using `BootstrapFewShotWithRandomSearch` without providing dev set.

**Fix**: Split your data:
```rust
let (trainset, dev_set) = split_train_dev(&all_examples, 0.7);
```

---

### Slow Performance

**Symptoms**: Optimization takes >30 minutes for small datasets.

**Fix**:
1. Reduce `num_candidate_programs` (try 5)
2. Reduce `max_labeled_demos` (try 30)
3. Use faster LM for teacher_model (GPT-3.5 instead of GPT-4)
4. Increase `max_concurrency` if you have quota

---

### Poor Quality After Optimization

**Symptoms**: Optimized module performs worse than baseline.

**Debugging**:
1. Check that metric function correctly measures quality
2. Verify train/dev split is representative
3. Inspect extracted demonstrations manually
4. Try different `metric_threshold` values
5. Use random search instead of basic BootstrapFewShot

---

## Full Example

See `examples/bootstrap_optimization.rs` for a complete working example with:
- Custom metric implementation
- Train/dev split utility
- Progress reporting
- Error handling
- Before/after comparison

Run with:
```bash
cargo run --example bootstrap_optimization
```

---

## Next Steps

- Read the [API contracts](./contracts/) for detailed documentation
- Review [data-model.md](./data-model.md) for internal architecture
- Check [research.md](./research.md) for implementation decisions
- Explore advanced optimizers: COPRO, MIPROv2, GEPA

---

**Last Updated**: 2025-11-23
**Status**: Draft
