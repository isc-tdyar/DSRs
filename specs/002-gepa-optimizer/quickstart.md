# GEPA Optimizer Quickstart Guide

**Goal**: Get started with GEPA optimizer in 10 minutes

**Prerequisites**:
- Rust toolchain installed (nightly recommended)
- OpenAI API key (or compatible LLM provider)
- Basic familiarity with DSPy-rs modules and signatures

---

## Step 1: Implement FeedbackEvaluator (5 minutes)

GEPA requires your module to implement `FeedbackEvaluator` trait, which returns both a numeric score and textual feedback.

### 1.1 Define Your Signature

```rust
use dspy_rs::*;
use dsrs_macros::Signature;

#[Signature]
struct SimpleQA {
    /// Answer the question accurately and concisely
    #[input]
    pub question: String,

    #[output(desc = "A short, accurate answer")]
    pub answer: String,
}
```

### 1.2 Create Module with Optimizable Predictor

```rust
use bon::Builder;

#[derive(Builder, Optimizable)]
pub struct SimpleQAModule {
    #[parameter]  // Mark as optimizable
    #[builder(default = Predict::new(SimpleQA::new()))]
    pub predictor: Predict,
}

impl Module for SimpleQAModule {
    async fn forward(&self, inputs: Example) -> Result<Prediction> {
        self.predictor.forward(inputs).await
    }
}
```

### 1.3 Implement FeedbackEvaluator

```rust
impl FeedbackEvaluator for SimpleQAModule {
    async fn feedback_metric(
        &self,
        example: &Example,
        prediction: &Prediction
    ) -> FeedbackMetric {
        // Extract expected and predicted answers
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

        // Calculate score (exact match = 1.0, contains = 0.5, else 0.0)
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

        FeedbackMetric { score, feedback }
    }
}
```

**Key Points**:
- `score`: Numeric value (0.0-1.0) for Pareto comparison
- `feedback`: Textual description used in LLM reflection
- Use symbols (✓, ✗, ⚠) for quick visual parsing

---

## Step 2: Prepare Training Data (2 minutes)

Create a small training dataset:

```rust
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
    ]
}
```

**Tips**:
- Start with 5-10 examples for fast iteration
- Examples should cover diverse scenarios
- Include both easy and hard examples

---

## Step 3: Configure and Run GEPA (3 minutes)

### 3.1 Configure LLM

```rust
use dspy_rs::*;

#[tokio::main]
async fn main() -> Result<()> {
    // Configure global LM (used for task execution)
    configure(
        LM::builder()
            .model("openai:gpt-4o-mini".to_string())
            .build()
            .await?,
        ChatAdapter {},
    );

    // ... rest of code
}
```

**Environment**: Ensure `OPENAI_API_KEY` is set:
```bash
export OPENAI_API_KEY="your-api-key-here"
```

### 3.2 Create and Run GEPA Optimizer

```rust
    // Create training data
    let trainset = create_sample_data();

    // Create module
    let mut module = SimpleQAModule::builder().build();

    println!("=== Before Optimization ===");
    println!("Initial instruction: {}", module.predictor.get_signature().instruction());

    // Create GEPA optimizer
    let optimizer = GEPA::builder()
        .num_iterations(5)        // Fewer iterations for quick test
        .minibatch_size(3)        // Small minibatch for speed
        .temperature(1.0)         // Default creativity
        .track_stats(true)        // Enable evolution tracking
        .build();

    // Run optimization
    println!("\n=== Running GEPA Optimization ===");
    let result = optimizer.compile_with_feedback(&mut module, trainset.clone()).await?;

    println!("\n=== After Optimization ===");
    println!("Best instruction: {}", result.best_candidate.instruction);
    println!("Final score: {:.3}", result.best_candidate.average_score());

    Ok(())
}
```

### 3.3 View Results

```rust
    // Print evolution history
    println!("\n=== Evolution History ===");
    for (gen, score) in &result.evolution_history {
        println!("Generation {}: {:.3}", gen, score);
    }

    // Print resource usage
    println!("\n=== Resource Usage ===");
    println!("Total rollouts: {}", result.total_rollouts);
    println!("Total LM calls: {}", result.total_lm_calls);

    // Print frontier statistics
    println!("\n=== Pareto Frontier ===");
    let final_stats = result.frontier_history.last().unwrap();
    println!("Candidates: {}", final_stats.num_candidates);
    println!("Avg coverage: {:.2}", final_stats.avg_coverage);
```

---

## Complete Example

Here's the full code in one place:

```rust
use anyhow::Result;
use bon::Builder;
use dspy_rs::*;
use dsrs_macros::Signature;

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
    async fn feedback_metric(&self, example: &Example, prediction: &Prediction) -> FeedbackMetric {
        let expected = example.data.get("answer").and_then(|v| v.as_str()).unwrap_or("");
        let predicted = prediction.data.get("answer").and_then(|v| v.as_str()).unwrap_or("");

        let score = if expected.trim().eq_ignore_ascii_case(predicted.trim()) {
            1.0
        } else if predicted.to_lowercase().contains(&expected.to_lowercase()) {
            0.5
        } else {
            0.0
        };

        let feedback = format!("Expected: '{}', Got: '{}'", expected, predicted);
        FeedbackMetric { score, feedback }
    }
}

fn create_sample_data() -> Vec<Example> {
    vec![
        example! { "question": "input" => "What is 2+2?", "answer": "output" => "4" },
        example! { "question": "input" => "What is the capital of France?", "answer": "output" => "Paris" },
        example! { "question": "input" => "How many days in a week?", "answer": "output" => "7" },
    ]
}

#[tokio::main]
async fn main() -> Result<()> {
    // Configure LM
    configure(LM::builder().model("openai:gpt-4o-mini".to_string()).build().await?, ChatAdapter {});

    // Create data and module
    let trainset = create_sample_data();
    let mut module = SimpleQAModule::builder().build();

    // Create and run GEPA
    let optimizer = GEPA::builder()
        .num_iterations(5)
        .minibatch_size(3)
        .track_stats(true)
        .build();

    let result = optimizer.compile_with_feedback(&mut module, trainset).await?;

    // Print results
    println!("Best instruction: {}", result.best_candidate.instruction);
    println!("Final score: {:.3}", result.best_candidate.average_score());

    Ok(())
}
```

**Run**:
```bash
cargo run --example your_example_name
```

---

## Common Patterns

### Pattern 1: Dual-Model Setup (Cost Optimization)

Use a cheaper model for meta-prompting (reflection/mutation):

```rust
// Expensive model for task
configure(LM::builder().model("openai:gpt-4o".to_string()).build().await?);

// Cheap model for meta-prompting
let prompt_model = LM::builder()
    .model("openai:gpt-4o-mini".to_string())
    .build()
    .await?;

let optimizer = GEPA::builder()
    .num_iterations(20)
    .prompt_model(Some(prompt_model))  // Use mini for mutations
    .build();
```

**Savings**: ~80% cost reduction for meta-prompting

---

### Pattern 2: Budget-Constrained Optimization

Limit optimization by rollouts or LM calls:

```rust
let optimizer = GEPA::builder()
    .num_iterations(100)  // High iterations
    .max_rollouts(Some(200))  // But limited budget
    .track_stats(true)
    .build();

let result = optimizer.compile_with_feedback(&mut module, trainset).await?;

// Verify budget respected
assert!(result.total_rollouts <= 200);
println!("Used {} of {} rollouts", result.total_rollouts, 200);
```

**Use Case**: Prevent runaway costs during experimentation

---

### Pattern 3: Evolution Analysis

Track and visualize optimization progress:

```rust
let result = optimizer.compile_with_feedback(&mut module, trainset).await?;

// Compute improvement
let initial = result.evolution_history[0].1;
let final_score = result.evolution_history.last().unwrap().1;
let improvement = final_score - initial;

println!("Improvement: {:.3} ({:.1}%)", improvement, improvement / initial * 100.0);

// Find convergence point
let converged_at = result.evolution_history
    .windows(2)
    .position(|w| (w[1].1 - w[0].1).abs() < 0.01)
    .map(|i| i + 1)
    .unwrap_or(result.evolution_history.len());

println!("Converged at generation: {}", converged_at);
```

**Use Case**: Understand optimizer behavior and tune parameters

---

## Troubleshooting

### Error: "GEPA requires FeedbackEvaluator trait"

**Cause**: Module only implements `Evaluator`, not `FeedbackEvaluator`

**Solution**: Implement `feedback_metric()` method:
```rust
impl FeedbackEvaluator for YourModule {
    async fn feedback_metric(&self, example: &Example, prediction: &Prediction) -> FeedbackMetric {
        // Return both score and textual feedback
    }
}
```

---

### Error: "Training set cannot be empty"

**Cause**: Trainset has no examples

**Solution**: Provide at least one training example:
```rust
let trainset = vec![example! { "input": "input" => "value", "output": "output" => "result" }];
```

---

### Error: "LLM request failed"

**Cause**: API key missing or invalid, network issues, rate limiting

**Solutions**:
1. Check API key: `echo $OPENAI_API_KEY`
2. Verify network connectivity
3. Reduce `num_iterations` to avoid rate limits
4. Use `max_lm_calls` for budget control

---

### Warning: Non-Deterministic Evolution

**Cause**: GEPA uses `rand::thread_rng()` for parent sampling in ParetoFrontier

**Impact**: Different runs produce different results (but similar quality). Evolution trajectories will vary, but final scores should be comparable.

**Example**: Running GEPA twice with identical data:
- Run 1: Generations 0→5→10: 0.3 → 0.5 → 0.7
- Run 2: Generations 0→5→10: 0.3 → 0.6 → 0.75 (different path, similar endpoint)

**Workaround**:
- Accept variability and focus on improvement trends
- Run multiple trials and take the best result
- Track average improvement across runs for benchmarking

**Acceptance Criterion (Future)**: When seed parameter is added, "Given seed=42, two GEPA runs with identical trainset MUST produce identical evolution_history"

**Status**: Seed parameter tracked in NFR-001, planned for future release

---

## Next Steps

### 1. Experiment with Parameters

Try different configurations:
- **num_iterations**: More iterations = better quality (but slower)
- **minibatch_size**: Larger batch = better reflection quality
- **temperature**: Higher = more creative mutations (0.7-1.5 typical)

### 2. Improve FeedbackEvaluator

Make feedback more informative:
- Include error analysis
- Suggest specific improvements
- Use domain knowledge

Example:
```rust
let feedback = if exact_match {
    "Perfect match!".to_string()
} else {
    format!(
        "Incorrect. Expected '{expected}' but got '{predicted}'. \
         Common error: {}",
        diagnose_error(expected, predicted)
    )
};
```

### 3. Use Separate Validation Set

Evaluate on held-out data:
```rust
let (trainset, valset) = split_data(all_data);

let optimizer = GEPA::builder()
    .num_iterations(20)
    .valset(Some(valset.clone()))  // Separate validation
    .build();
```

### 4. Explore Advanced Features

- **Multiple modules**: Optimize different modules in program
- **Custom metrics**: Implement domain-specific scoring
- **Hybrid approaches**: Combine GEPA with other optimizers

---

## Performance Tips

### Tip 1: Start Small

Begin with small configurations:
```rust
// Quick test (1-2 minutes)
.num_iterations(3)
.minibatch_size(2)

// Production (10-20 minutes)
.num_iterations(20)
.minibatch_size(25)
```

### Tip 2: Use Cheaper Models

For meta-prompting:
```rust
.prompt_model(Some(cheap_model))  // gpt-4o-mini, claude-instant, etc.
```

### Tip 3: Set Budget Limits

Prevent unexpected costs:
```rust
.max_rollouts(Some(500))  // Limit total executions
.max_lm_calls(Some(50))   // Limit LLM calls (TODO: not enforced yet)
```

### Tip 4: Cache Results

Save optimization results:
```rust
let result = optimizer.compile_with_feedback(&mut module, trainset).await?;

// Serialize to JSON
let json = serde_json::to_string_pretty(&result)?;
std::fs::write("gepa_result.json", json)?;

// Later: load and apply best instruction
let loaded: GEPAResult = serde_json::from_str(&json)?;
module.predictor.update_signature_instruction(loaded.best_candidate.instruction)?;
```

---

## API Reference

For complete API documentation, see:
- **API Contract**: `contracts/gepa-api.md`
- **Data Model**: `data-model.md`
- **Research**: `research.md`
- **Source Code**: `crates/dspy-rs/src/optimizer/gepa.rs`

For more examples, see:
- **Example Code**: `crates/dspy-rs/examples/13-optimize-gepa.rs`
- **Integration Tests**: `crates/dspy-rs/tests/gepa_integration_test.rs`

---

## Comparison with Other Optimizers

| Feature | GEPA | BootstrapFewShot | MIPROv2 | COPRO |
|---------|------|------------------|---------|-------|
| **Approach** | Evolutionary + LLM reflection | Demo bootstrapping | Grid search | Breadth-first |
| **Requires** | FeedbackEvaluator | Evaluator | Evaluator | Evaluator |
| **Optimizes** | Instructions | Demonstrations | Instructions + Demos | Instructions |
| **Diversity** | Pareto frontier | N/A | Grid | Breadth-first |
| **Cost** | Medium-High (LLM calls) | Low (no LLM) | High (many trials) | Medium |
| **Quality** | Very High | Medium | High | Medium-High |
| **Speed** | Slow (iterative) | Fast (one-pass) | Slow (grid) | Medium |

**When to Use GEPA**:
- ✅ Need highest quality instructions
- ✅ Have budget for LLM reflection calls
- ✅ Want diverse instruction candidates
- ✅ Can provide textual feedback (not just scores)

**When to Use Alternatives**:
- ❌ Budget-constrained → BootstrapFewShot
- ❌ Need speed → BootstrapFewShot or COPRO
- ❌ Only have numeric scores → MIPROv2 or COPRO
- ❌ Want comprehensive search → MIPROv2

---

## FAQ

**Q: How long does GEPA take to run?**
A: Depends on configuration. Typical: 5-30 minutes for 20 iterations with gpt-4o-mini.

**Q: Can I use GEPA without API keys?**
A: No, GEPA requires LLM for reflection and mutation. Consider local LLMs (Ollama, vLLM).

**Q: Is GEPA deterministic?**
A: No, currently uses non-deterministic sampling. Seed parameter planned for future.

**Q: Why FeedbackEvaluator instead of Evaluator?**
A: GEPA needs textual feedback for LLM reflection, not just numeric scores.

**Q: How many examples do I need?**
A: Minimum 5-10. More examples = better quality but slower. 20-50 typical.

**Q: Can I interrupt and resume optimization?**
A: No, currently must complete all iterations. Save results and manually resume if needed.

**Q: What's the difference between trainset and valset?**
A: Trainset for trace collection (reflection), valset for Pareto evaluation. Falls back to trainset if valset not provided.

---

## Support

- **Issues**: https://github.com/anthropics/dspy-rs/issues
- **Discussions**: https://github.com/anthropics/dspy-rs/discussions
- **Documentation**: https://docs.rs/dspy-rs

**Related Documentation**:
- [BootstrapFewShot Example](../001-bootstrap-fewshot/quickstart.md)
- [MIPROv2 Optimizer](../../docs/optimizers/miprov2.md)
- [FeedbackEvaluator Trait](../../docs/traits/feedback-evaluator.md)
