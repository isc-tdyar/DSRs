# API Contract: BootstrapFewShot

**Feature**: 001-bootstrap-fewshot
**Date**: 2025-11-23
**Module**: `crates/dspy-rs/src/optimizer/bootstrap.rs`

This contract defines the public API for the BootstrapFewShot optimizer.

---

## Public Types

### BootstrapFewShot

```rust
#[derive(Builder)]
pub struct BootstrapFewShot {
    #[builder(default = 10)]
    pub max_bootstrapped_demos: usize,

    #[builder(default = 50)]
    pub max_labeled_demos: usize,

    #[builder(default = 0.5)]
    pub metric_threshold: f32,

    pub teacher_model: Option<LM>,

    pub seed: Option<u64>,
}
```

**Builder API** (via bon::Builder):
```rust
// Create with defaults
let optimizer = BootstrapFewShot::builder().build();

// Create with custom configuration
let optimizer = BootstrapFewShot::builder()
    .max_bootstrapped_demos(20)
    .max_labeled_demos(100)
    .metric_threshold(0.7)
    .teacher_model(Some(custom_lm))
    .seed(Some(42))
    .build();
```

**Field Constraints**:
- `max_bootstrapped_demos`: Must be > 0 (validated at runtime)
- `max_labeled_demos`: Must be > 0 (validated at runtime)
- `metric_threshold`: Must be in [0.0, 1.0] (validated at runtime)
- `teacher_model`: Optional (uses module's LM if None)
- `seed`: Optional (uses non-deterministic RNG if None)

**Builder Defaults**:
- `max_bootstrapped_demos`: 10
- `max_labeled_demos`: 50
- `metric_threshold`: 0.5
- `teacher_model`: None
- `seed`: None

---

## Trait Implementations

### Optimizer Trait

```rust
impl Optimizer for BootstrapFewShot {
    async fn compile<M>(
        &self,
        module: &mut M,
        trainset: Vec<Example>
    ) -> Result<()>
    where
        M: Module + Optimizable + Evaluator;
}
```

**Behavior**:
1. Samples `trainset` to `max_labeled_demos` examples if needed (random sampling)
2. Generates traces by executing `module.forward()` on each training example
3. Evaluates each trace using `module.metric()`
4. Filters traces where `score >= metric_threshold`
5. Selects up to `max_bootstrapped_demos` successful traces (highest scores first)
6. Converts traces to demonstration format (Example)
7. Injects demonstrations into module via `module.get_signature().set_demos()`

**Parameters**:
- `module: &mut M` - The module to optimize (mutated in-place)
- `trainset: Vec<Example>` - Training examples with expected outputs

**Returns**:
- `Ok(())` - Optimization successful, module has been updated
- `Err(anyhow::Error)` - Optimization failed

**Error Conditions**:
- `trainset` is empty → Error: "Training set cannot be empty"
- No successful traces (all scores < threshold) → Error: "No successful traces found. Lower metric_threshold or improve module."
- Module forward pass fails → Propagated error from module
- Module metric evaluation fails → Propagated error from evaluator

**Side Effects**:
- Mutates `module` by calling `set_demos()` on its signature
- May make many LM API calls (one per training example if teacher_model is Some)
- Displays progress bar during trace generation (via kdam)

**Concurrency**:
- Trace generation uses async/await (naturally concurrent)
- Respects Module::batch() concurrency settings
- Not internally parallelized (use BootstrapFewShotWithRandomSearch for parallelism)

**Example Usage**:
```rust
use dspy_rs::{BootstrapFewShot, Optimizer, Example};

// Setup
let mut my_module = MyModule::new();
let trainset: Vec<Example> = load_training_data();

// Configure optimizer
let optimizer = BootstrapFewShot::builder()
    .max_bootstrapped_demos(15)
    .metric_threshold(0.6)
    .build();

// Run optimization
optimizer.compile(&mut my_module, trainset).await?;

// my_module now has up to 15 demonstrations in its signature
```

---

## Error Handling

### Error Types

All errors are `anyhow::Error` with context strings:

| Error Context | Cause | Recovery |
|---------------|-------|----------|
| "Training set cannot be empty" | Empty trainset passed | Provide non-empty training data |
| "No successful traces found. Lower metric_threshold or improve module." | All traces scored below threshold | Lower `metric_threshold` or fix module |
| "Module forward pass failed: {details}" | Module.forward() returned Err | Fix module implementation or input data |
| "Metric evaluation failed: {details}" | Evaluator.metric() returned error | Fix metric implementation |
| "Invalid configuration: max_bootstrapped_demos must be > 0" | Builder validation | Use positive value |
| "Invalid configuration: max_labeled_demos must be > 0" | Builder validation | Use positive value |
| "Invalid configuration: metric_threshold must be in [0.0, 1.0]" | Builder validation | Use value in valid range |

### Validation

**Build-time validation** (via builder):
```rust
impl BootstrapFewShotBuilder {
    pub fn build(self) -> Result<BootstrapFewShot> {
        let optimizer = self.build_unchecked();

        if optimizer.max_bootstrapped_demos == 0 {
            return Err(anyhow!("max_bootstrapped_demos must be > 0"));
        }
        if optimizer.max_labeled_demos == 0 {
            return Err(anyhow!("max_labeled_demos must be > 0"));
        }
        if optimizer.metric_threshold < 0.0 || optimizer.metric_threshold > 1.0 {
            return Err(anyhow!("metric_threshold must be in [0.0, 1.0]"));
        }

        Ok(optimizer)
    }
}
```

**Runtime validation** (in compile()):
```rust
if trainset.is_empty() {
    return Err(anyhow!("Training set cannot be empty"));
}
```

---

## Performance Characteristics

**Time Complexity**:
- Trace generation: O(N) where N = min(trainset.len(), max_labeled_demos)
- Trace filtering: O(N)
- Trace sorting: O(N log N)
- Overall: O(N log N) + O(N * T) where T = module forward pass time

**Space Complexity**:
- Trace storage: O(N * S) where S = average trace size (~1-10 KB)
- Working set: O(max_bootstrapped_demos * S) after filtering
- Peak memory: ~2x trainset size

**Expected Runtime**:
- 50 examples with GPT-4: ~2-5 minutes
- 200 examples with GPT-4: ~8-20 minutes
- Scales linearly with trainset size and LM latency

---

## Thread Safety

- **BootstrapFewShot struct**: Send + Sync (no interior mutability)
- **compile() method**: Requires `&self` (immutable), safe to call from multiple threads with different modules
- **Module mutation**: Not thread-safe (mutable reference required), caller must ensure exclusive access
- **LM calls**: Thread-safe via Arc<LM> internally

---

## Versioning

**Stability**: Unstable (v0.x - API may change)

**Deprecation Policy**:
- Breaking changes will bump minor version (0.x → 0.y)
- Fields may be added with `#[builder(default)]` (non-breaking)
- Existing fields will not be removed without deprecation warning

**Future Compatibility**:
- Save serialized modules with demonstrations
- Modules optimized with BootstrapFewShot v0.x can be used with v0.y
- Demonstration format (Example) is stable across versions

---

## Integration Points

**Required Traits on Module**:
- `Module`: Provides `forward()` for trace generation
- `Optimizable`: Provides `get_signature()` for accessing signature (not mutating, despite name)
- `Evaluator`: Provides `metric()` for scoring predictions

**Signature Modification**:
```rust
// Via Optimizable trait
let signature: &dyn MetaSignature = module.get_signature();

// Via mutable access (requires module to expose this)
// Optimizer expects module to allow signature mutation via internal mechanisms
```

**Demonstration Format**:
```rust
// Trace converted to Example
let demo = Example::new(
    merged_data, // inputs.data + outputs.data
    trace.inputs.input_keys.clone(),
    trace.inputs.output_keys.clone(),
);
```

---

## Testing Contract

**Unit Tests** (in `tests/optimizer/test_bootstrap.rs`):
- Builder creates valid instances
- Builder rejects invalid configurations
- Trace generation works on simple examples
- Trace filtering respects metric_threshold
- Demo conversion preserves input/output keys
- Sampling reduces large trainsets correctly

**Integration Tests**:
- End-to-end optimization on QA task
- Optimized module performs better than baseline
- Demonstrations are actually injected into signature
- Works with different evaluator metrics
- Handles edge cases (no successful traces, all successful)

**Contract Tests**:
```rust
#[tokio::test]
async fn test_optimizer_trait_implementation() {
    let optimizer = BootstrapFewShot::builder().build();
    let mut module = MockModule::new();
    let trainset = vec![create_example()];

    // Must compile without error on valid input
    assert!(optimizer.compile(&mut module, trainset).await.is_ok());
}

#[tokio::test]
async fn test_empty_trainset_error() {
    let optimizer = BootstrapFewShot::builder().build();
    let mut module = MockModule::new();

    // Must error on empty trainset
    let result = optimizer.compile(&mut module, vec![]).await;
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("empty"));
}
```

---

## Backward Compatibility

**Breaking Changes Requiring Major Version Bump**:
- Changing field types
- Removing public fields
- Changing error types
- Changing Optimizer trait signature

**Non-Breaking Changes**:
- Adding new optional builder fields
- Adding new methods
- Improving error messages
- Performance optimizations

---

## Example Patterns

### Pattern 1: Basic Usage
```rust
let optimizer = BootstrapFewShot::builder().build();
optimizer.compile(&mut module, trainset).await?;
```

### Pattern 2: High-Precision Optimization
```rust
let optimizer = BootstrapFewShot::builder()
    .metric_threshold(0.8)  // Only use high-quality traces
    .max_bootstrapped_demos(5)  // Keep prompt concise
    .build();
optimizer.compile(&mut module, trainset).await?;
```

### Pattern 3: Large Dataset
```rust
let optimizer = BootstrapFewShot::builder()
    .max_labeled_demos(200)  // Process more examples
    .max_bootstrapped_demos(30)  // Extract more demos
    .seed(Some(42))  // Reproducible sampling
    .build();
optimizer.compile(&mut module, trainset).await?;
```

### Pattern 4: Distillation (Strong Teacher)
```rust
let teacher_lm = LM::builder()
    .model("openai:gpt-4".to_string())
    .build()
    .await?;

let optimizer = BootstrapFewShot::builder()
    .teacher_model(Some(teacher_lm))  // Use GPT-4 for traces
    .build();
optimizer.compile(&mut module, trainset).await?;
// module now uses demonstrations from GPT-4 but can run with cheaper model
```

---

**Contract Version**: 1.0
**Last Updated**: 2025-11-23
**Status**: Draft
