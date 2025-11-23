# API Contract: BootstrapFewShotWithRandomSearch

**Feature**: 001-bootstrap-fewshot
**Date**: 2025-11-23
**Module**: `crates/dspy-rs/src/optimizer/bootstrap_random_search.rs`

This contract defines the public API for the BootstrapFewShotWithRandomSearch optimizer.

---

## Public Types

### BootstrapFewShotWithRandomSearch

```rust
#[derive(Builder)]
pub struct BootstrapFewShotWithRandomSearch {
    pub base_optimizer: BootstrapFewShot,

    #[builder(default = 10)]
    pub num_candidate_programs: usize,

    pub dev_set: Vec<Example>,

    #[builder(default = 4)]
    pub max_concurrency: usize,

    #[builder(default = true)]
    pub display_progress: bool,

    pub seed: Option<u64>,
}
```

**Builder API** (via bon::Builder):
```rust
// Create with defaults
let base = BootstrapFewShot::builder().build();
let dev_set = load_dev_data();

let optimizer = BootstrapFewShotWithRandomSearch::builder()
    .base_optimizer(base)
    .dev_set(dev_set)
    .build();

// Create with custom configuration
let optimizer = BootstrapFewShotWithRandomSearch::builder()
    .base_optimizer(
        BootstrapFewShot::builder()
            .max_bootstrapped_demos(15)
            .metric_threshold(0.7)
            .build()
    )
    .dev_set(dev_set)
    .num_candidate_programs(20)
    .max_concurrency(8)
    .display_progress(false)
    .seed(Some(42))
    .build();
```

**Field Constraints**:
- `base_optimizer`: Required (no default)
- `dev_set`: Required, must not be empty
- `num_candidate_programs`: Must be > 0 (validated at runtime)
- `max_concurrency`: Must be > 0 (validated at runtime)
- `display_progress`: No constraints
- `seed`: Optional (uses non-deterministic RNG if None)

**Builder Defaults**:
- `base_optimizer`: No default (required)
- `dev_set`: No default (required)
- `num_candidate_programs`: 10
- `max_concurrency`: 4
- `display_progress`: true
- `seed`: None

---

### ProgramCandidate

```rust
#[derive(Clone, Debug)]
pub struct ProgramCandidate {
    pub demos: Vec<Example>,
    pub score: f32,
    pub id: usize,
    pub seed: u64,
}
```

**Public API**:
```rust
impl ProgramCandidate {
    pub fn new(id: usize, demos: Vec<Example>, seed: u64) -> Self;
    pub fn with_score(mut self, score: f32) -> Self;
}
```

**Usage**: Primarily internal, but exposed for inspection/debugging.

---

## Trait Implementations

### Optimizer Trait

```rust
impl Optimizer for BootstrapFewShotWithRandomSearch {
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
1. Validates `dev_set` is not empty
2. For each candidate program (0..num_candidate_programs):
   a. Derives deterministic seed from master seed + candidate_id
   b. Shuffles trainset with candidate seed
   c. Clones module for candidate
   d. Runs `base_optimizer.compile()` on candidate module with shuffled trainset
   e. Extracts demonstrations from optimized candidate module
   f. Creates ProgramCandidate with demos and candidate metadata
3. Evaluates all candidates **in parallel** (up to max_concurrency):
   a. For each candidate, creates temporary module clone with candidate's demos
   b. Runs module.evaluate(dev_set) to get average score
   c. Updates candidate with computed score
4. Selects candidate with highest score
5. Applies best candidate's demonstrations to original module

**Parameters**:
- `module: &mut M` - The module to optimize (mutated in-place with best candidate)
- `trainset: Vec<Example>` - Training examples (shuffled differently for each candidate)

**Returns**:
- `Ok(())` - Optimization successful, module updated with best candidate's demos
- `Err(anyhow::Error)` - Optimization failed

**Error Conditions**:
- `dev_set` is empty → Error: "Development set cannot be empty"
- `trainset` is empty → Propagated from base_optimizer
- Candidate generation fails → Propagated from base_optimizer
- Candidate evaluation fails → Propagated from evaluator
- All candidates have equal scores → Warning logged, selects first candidate

**Side Effects**:
- Mutates `module` with best candidate's demonstrations
- Makes num_candidate_programs * trainset.len() LM calls for trace generation
- Makes num_candidate_programs * dev_set.len() LM calls for evaluation
- Displays progress bars during candidate generation and evaluation (if display_progress)
- Logs candidate scores and selection decision

**Concurrency**:
- Candidate generation: Sequential (each shuffle is cheap, forward passes are async)
- Candidate evaluation: Parallel (up to max_concurrency candidates evaluated simultaneously)
- Uses `futures::stream::buffer_unordered` for parallel evaluation
- Total parallelism: max_concurrency * Module::MAX_CONCURRENCY (from batch evaluation)

**Determinism**:
- If `seed` is Some(s), produces identical results across runs with same inputs
- Seed derivation: candidate N uses seed = master_seed.wrapping_add(N as u64)
- If `seed` is None, results vary between runs (non-deterministic shuffle)

**Example Usage**:
```rust
use dspy_rs::{BootstrapFewShot, BootstrapFewShotWithRandomSearch, Optimizer};

// Setup
let mut module = MyModule::new();
let trainset = load_training_data();
let dev_set = load_dev_data();

// Configure base optimizer
let base = BootstrapFewShot::builder()
    .max_bootstrapped_demos(10)
    .metric_threshold(0.6)
    .build();

// Configure random search
let optimizer = BootstrapFewShotWithRandomSearch::builder()
    .base_optimizer(base)
    .dev_set(dev_set)
    .num_candidate_programs(15)
    .max_concurrency(6)
    .seed(Some(42))
    .build();

// Run optimization (evaluates 15 candidates in parallel)
optimizer.compile(&mut module, trainset).await?;

// module now has demos from best-performing candidate
```

---

## Error Handling

### Error Types

All errors are `anyhow::Error` with context strings:

| Error Context | Cause | Recovery |
|---------------|-------|----------|
| "Development set cannot be empty" | Empty dev_set passed | Provide non-empty dev set |
| "Invalid configuration: num_candidate_programs must be > 0" | Builder validation | Use positive value |
| "Invalid configuration: max_concurrency must be > 0" | Builder validation | Use positive value |
| "Candidate generation failed: {details}" | base_optimizer.compile() failed | Fix base optimizer config or trainset |
| "Candidate evaluation failed: {details}" | module.evaluate() failed | Fix module or dev set |
| "Failed to extract demos from candidate" | Candidate module has no demos after optimization | Lower base_optimizer.metric_threshold |

### Validation

**Build-time validation**:
```rust
impl BootstrapFewShotWithRandomSearchBuilder {
    pub fn build(self) -> Result<BootstrapFewShotWithRandomSearch> {
        let optimizer = self.build_unchecked();

        if optimizer.num_candidate_programs == 0 {
            return Err(anyhow!("num_candidate_programs must be > 0"));
        }
        if optimizer.max_concurrency == 0 {
            return Err(anyhow!("max_concurrency must be > 0"));
        }
        if optimizer.dev_set.is_empty() {
            return Err(anyhow!("dev_set cannot be empty"));
        }

        Ok(optimizer)
    }
}
```

**Runtime validation**:
```rust
// Check for train/dev overlap (warning only)
let overlap = trainset.iter()
    .filter(|ex| dev_set.contains(ex))
    .count();

if overlap > 0 {
    eprintln!("Warning: {} examples appear in both trainset and dev_set. \
               This may lead to overfitting.", overlap);
}
```

---

## Performance Characteristics

**Time Complexity**:
- Candidate generation: O(K * N log N) where K = num_candidate_programs, N = trainset size
  - O(N log N) for shuffling
  - O(N * T) for base_optimizer.compile() per candidate
- Candidate evaluation: O(K * D * E) where D = dev_set size, E = module evaluation time
  - Parallelized across max_concurrency workers
- Overall: O(K * (N*T + D*E/C)) where C = max_concurrency

**Space Complexity**:
- Candidate storage: O(K * M) where M = max_bootstrapped_demos * demo size
- Peak memory during parallel eval: O(C * module_size)
- Typical: 10 candidates * 10 demos * 5KB = ~500 KB

**Expected Runtime**:
- 10 candidates, 50 train examples, 100 dev examples, GPT-4:
  - Generation: ~10 minutes (sequential)
  - Evaluation: ~5 minutes (with concurrency=4)
  - Total: ~15 minutes ✅ (meets spec requirement)

**Parallelism Scaling**:
- max_concurrency=1: Baseline time T
- max_concurrency=4: ~T/4 (ideal: T/4, actual: T/3.5 due to overhead)
- max_concurrency=8: ~T/8 (ideal: T/8, actual: T/6 due to diminishing returns)

---

## Thread Safety

- **BootstrapFewShotWithRandomSearch struct**: Send + Sync (no interior mutability)
- **compile() method**: Requires `&self` (immutable), safe to call from multiple threads with different modules
- **Parallel candidate evaluation**: Uses tokio tasks, inherently thread-safe
- **Module cloning**: Each candidate gets independent module clone, no shared state

---

## Versioning

**Stability**: Unstable (v0.x - API may change)

**Deprecation Policy**:
- Same as BootstrapFewShot
- ProgramCandidate structure may change (currently no serialization guarantees)

**Future Compatibility**:
- Random search algorithm may improve (better exploration strategies)
- Parallel evaluation strategy may change (dynamic concurrency, early stopping)
- Core API (builder, compile) will remain stable

---

## Integration Points

**Required Traits on Module**:
- Same as BootstrapFewShot: `Module + Optimizable + Evaluator`

**Cloning Requirement**:
- Module must be cheaply cloneable for candidate evaluation
- If Clone is expensive, consider using Arc<Module> internally (future optimization)

**Progress Reporting**:
```rust
// If display_progress = true
println!("Generating {} candidates...", num_candidate_programs);
for i in 0..num_candidate_programs {
    println!("  Candidate {}/{}", i+1, num_candidate_programs);
    // progress bar during base_optimizer.compile()
}

println!("Evaluating candidates on dev set ({} examples)...", dev_set.len());
// progress bar during parallel evaluation

println!("Best candidate: #{} (score: {:.3})", best.id, best.score);
```

---

## Testing Contract

**Unit Tests** (in `tests/optimizer/test_bootstrap_random.rs`):
- Builder creates valid instances
- Builder rejects invalid configurations
- Seed derivation is deterministic
- Candidate generation creates N distinct candidates
- Best candidate selection chooses highest score
- Handles tie-breaking (equal scores) gracefully

**Integration Tests**:
- End-to-end random search on QA task
- Best candidate outperforms random candidate
- Deterministic results with fixed seed
- Non-deterministic results without seed
- Parallel evaluation produces same results as sequential

**Performance Tests**:
- Parallel evaluation is faster than sequential (by ~max_concurrency factor)
- Memory usage stays within bounds during parallel eval
- Completes 10 candidates on 100 dev examples in <15 minutes

**Contract Tests**:
```rust
#[tokio::test]
async fn test_parallel_speedup() {
    let base = BootstrapFewShot::builder().build();
    let dev_set = create_dev_set(100);

    // Sequential
    let optimizer_seq = BootstrapFewShotWithRandomSearch::builder()
        .base_optimizer(base.clone())
        .dev_set(dev_set.clone())
        .num_candidate_programs(8)
        .max_concurrency(1)
        .build();

    let start = Instant::now();
    optimizer_seq.compile(&mut module.clone(), trainset.clone()).await?;
    let seq_duration = start.elapsed();

    // Parallel
    let optimizer_par = BootstrapFewShotWithRandomSearch::builder()
        .base_optimizer(base)
        .dev_set(dev_set)
        .num_candidate_programs(8)
        .max_concurrency(4)
        .build();

    let start = Instant::now();
    optimizer_par.compile(&mut module, trainset).await?;
    let par_duration = start.elapsed();

    // Should be at least 2x faster (conservative, ideal is 4x)
    assert!(par_duration < seq_duration / 2);
}
```

---

## Backward Compatibility

Same policies as BootstrapFewShot.

---

## Example Patterns

### Pattern 1: Quick Search
```rust
let base = BootstrapFewShot::builder().build();

let optimizer = BootstrapFewShotWithRandomSearch::builder()
    .base_optimizer(base)
    .dev_set(dev_set)
    .num_candidate_programs(5)  // Fast, less exploration
    .build();

optimizer.compile(&mut module, trainset).await?;
```

### Pattern 2: Exhaustive Search
```rust
let base = BootstrapFewShot::builder()
    .max_bootstrapped_demos(20)
    .build();

let optimizer = BootstrapFewShotWithRandomSearch::builder()
    .base_optimizer(base)
    .dev_set(dev_set)
    .num_candidate_programs(50)  // More exploration
    .max_concurrency(10)  // High parallelism
    .build();

optimizer.compile(&mut module, trainset).await?;
```

### Pattern 3: Reproducible Research
```rust
let base = BootstrapFewShot::builder()
    .seed(Some(42))  // Deterministic sampling
    .build();

let optimizer = BootstrapFewShotWithRandomSearch::builder()
    .base_optimizer(base)
    .dev_set(dev_set)
    .seed(Some(42))  // Deterministic shuffling
    .build();

// Same results across runs
optimizer.compile(&mut module, trainset).await?;
```

### Pattern 4: Silent Optimization (CI/Testing)
```rust
let optimizer = BootstrapFewShotWithRandomSearch::builder()
    .base_optimizer(base)
    .dev_set(dev_set)
    .display_progress(false)  // No progress bars
    .build();

optimizer.compile(&mut module, trainset).await?;
```

### Pattern 5: GPU-Limited Environment
```rust
let optimizer = BootstrapFewShotWithRandomSearch::builder()
    .base_optimizer(base)
    .dev_set(dev_set)
    .max_concurrency(2)  // Limit parallel API calls
    .build();

optimizer.compile(&mut module, trainset).await?;
```

---

## Algorithm Details

### Seed Derivation Strategy

```rust
fn derive_candidate_seed(&self, candidate_id: usize) -> u64 {
    match self.seed {
        Some(master_seed) => master_seed.wrapping_add(candidate_id as u64),
        None => rand::random(),
    }
}
```

**Properties**:
- Deterministic if master seed provided
- Each candidate gets unique seed (assuming < 2^64 candidates)
- Wrapping arithmetic prevents overflow
- Independent random seeds if master seed is None

### Best Candidate Selection

```rust
fn select_best_candidate(&self, candidates: &[ProgramCandidate]) -> &ProgramCandidate {
    candidates
        .iter()
        .max_by(|a, b| a.score.partial_cmp(&b.score).unwrap_or(Ordering::Equal))
        .expect("Candidates list is non-empty")
}
```

**Tie-breaking**: If multiple candidates have equal scores, selects first encountered (lowest id).

---

**Contract Version**: 1.0
**Last Updated**: 2025-11-23
**Status**: Draft
