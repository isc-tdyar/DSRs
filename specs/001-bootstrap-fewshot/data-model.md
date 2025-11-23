# Data Model: BootstrapFewShot Optimizer

**Feature**: 001-bootstrap-fewshot
**Date**: 2025-11-23

This document defines the data structures and their relationships for the BootstrapFewShot optimizer implementation.

## Core Entities

### 1. Trace (Reused from MIPROv2)

**Purpose**: Represents a single execution of a module on an input example, capturing inputs, outputs, and evaluation score.

**Location**: `crates/dspy-rs/src/optimizer/mipro.rs:66-106` (existing) → Extract to `crates/dspy-rs/src/optimizer/common.rs` (new shared module)

**Structure**:
```rust
/// Represents a single execution trace of the program
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Trace {
    /// Input example
    pub inputs: Example,
    /// Output prediction
    pub outputs: Prediction,
    /// Evaluation score (if available)
    pub score: Option<f32>,
}
```

**Fields**:
- `inputs: Example` - The input data fed to the module (contains input_keys, output_keys, data HashMap)
- `outputs: Prediction` - The module's prediction result (contains data HashMap, lm_usage)
- `score: Option<f32>` - Metric score from evaluating this prediction against expected output (None if not evaluated)

**Methods**:
```rust
impl Trace {
    pub fn new(inputs: Example, outputs: Prediction, score: Option<f32>) -> Self;
    pub fn format_for_prompt(&self) -> String; // Human-readable representation
    pub fn to_demo(&self) -> Example; // Convert to demonstration format
    pub fn is_successful(&self, threshold: f32) -> bool; // Check if score meets threshold
}
```

**Validation Rules**:
- inputs.data must not be empty
- outputs.data must not be empty
- score must be in range [0.0, 1.0] if Some

**State Transitions**: None (immutable value object)

**Relationships**:
- Generated from: Module execution on Example
- Used by: BootstrapFewShot to create demonstrations
- Consumed by: Trace selection algorithms

---

### 2. BootstrapFewShot (Optimizer)

**Purpose**: Base optimizer that executes a module on training data, collects successful traces, and injects them as demonstrations.

**Location**: `crates/dspy-rs/src/optimizer/bootstrap.rs` (new)

**Structure**:
```rust
#[derive(Builder)]
pub struct BootstrapFewShot {
    /// Maximum number of bootstrapped demonstrations to add to signature
    #[builder(default = 10)]
    pub max_bootstrapped_demos: usize,

    /// Maximum number of labeled training examples to use for trace generation
    #[builder(default = 50)]
    pub max_labeled_demos: usize,

    /// Minimum score threshold for a trace to be considered successful
    #[builder(default = 0.5)]
    pub metric_threshold: f32,

    /// Optional separate LM for generating traces (if different from module's LM)
    pub teacher_model: Option<LM>,

    /// Random seed for deterministic sampling (if trainset > max_labeled_demos)
    pub seed: Option<u64>,
}
```

**Fields**:
- `max_bootstrapped_demos` - Limits demonstrations added to prevent prompt bloat
- `max_labeled_demos` - Limits training examples processed (for large datasets)
- `metric_threshold` - Defines success criteria for trace selection
- `teacher_model` - Allows using stronger model for trace generation than inference
- `seed` - Enables reproducible sampling and shuffling

**Methods**:
```rust
impl BootstrapFewShot {
    // Builder constructor
    pub fn builder() -> BootstrapFewShotBuilder;

    // Generate traces from training set
    async fn generate_traces<M>(&self, module: &M, examples: &[Example]) -> Result<Vec<Trace>>
    where M: Module + Evaluator;

    // Select successful traces above threshold
    fn select_successful_traces(&self, traces: &[Trace]) -> Vec<Trace>;

    // Convert traces to demonstration format
    fn traces_to_demos(&self, traces: &[Trace]) -> Vec<Example>;

    // Sample training set if too large
    fn sample_trainset(&self, trainset: Vec<Example>) -> Vec<Example>;
}

impl Optimizer for BootstrapFewShot {
    async fn compile<M>(&self, module: &mut M, trainset: Vec<Example>) -> Result<()>
    where M: Module + Optimizable + Evaluator;
}
```

**Validation Rules**:
- max_bootstrapped_demos must be > 0
- max_labeled_demos must be > 0
- metric_threshold must be in [0.0, 1.0]
- If successful traces < max_bootstrapped_demos, use all successful traces

**State Transitions**: Stateless (functional optimizer)

**Relationships**:
- Generates: Vec<Trace> from Module + trainset
- Filters: Traces by metric_threshold
- Mutates: Module signature via set_demos()
- Extends: Optimizer trait

---

### 3. ProgramCandidate

**Purpose**: Represents a single candidate program variant generated during random search, with its configuration and evaluation score.

**Location**: `crates/dspy-rs/src/optimizer/bootstrap_random_search.rs` (new)

**Structure**:
```rust
/// Represents a candidate program generated during random search
#[derive(Clone, Debug)]
pub struct ProgramCandidate {
    /// The demonstrations bootstrapped for this candidate
    pub demos: Vec<Example>,

    /// Evaluation score on development set
    pub score: f32,

    /// Candidate identifier (for tracking)
    pub id: usize,

    /// Random seed used to generate this candidate (for reproducibility)
    pub seed: u64,
}
```

**Fields**:
- `demos` - The few-shot demonstrations injected into this candidate's signature
- `score` - Average metric score on dev set (higher is better)
- `id` - Unique identifier within this search run (0 to num_candidate_programs-1)
- `seed` - Seed value used for shuffling that created this candidate

**Methods**:
```rust
impl ProgramCandidate {
    pub fn new(id: usize, demos: Vec<Example>, seed: u64) -> Self;
    pub fn with_score(mut self, score: f32) -> Self;
}
```

**Validation Rules**:
- demos must not be empty (candidate must have at least one demonstration)
- score must be in [0.0, 1.0]
- id must be unique within search run

**State Transitions**:
```
Created (score = 0.0)
   ↓
Evaluated (score = computed from dev set)
   ↓
Selected or Discarded (based on ranking)
```

**Relationships**:
- Contains: Vec<Example> (demonstrations)
- Created by: BootstrapFewShotWithRandomSearch
- Compared to: Other ProgramCandidates by score
- Applied to: Module if selected as best

---

### 4. BootstrapFewShotWithRandomSearch (Optimizer)

**Purpose**: Wrapper optimizer that runs BootstrapFewShot multiple times with different random shuffles and selects the best candidate.

**Location**: `crates/dspy-rs/src/optimizer/bootstrap_random_search.rs` (new)

**Structure**:
```rust
#[derive(Builder)]
pub struct BootstrapFewShotWithRandomSearch {
    /// Base BootstrapFewShot optimizer configuration
    pub base_optimizer: BootstrapFewShot,

    /// Number of candidate programs to generate and evaluate
    #[builder(default = 10)]
    pub num_candidate_programs: usize,

    /// Development set for evaluating candidates
    pub dev_set: Vec<Example>,

    /// Maximum concurrency for parallel candidate evaluation
    #[builder(default = 4)]
    pub max_concurrency: usize,

    /// Whether to display progress bars during search
    #[builder(default = true)]
    pub display_progress: bool,

    /// Random seed for reproducibility (affects all candidate generation)
    pub seed: Option<u64>,
}
```

**Fields**:
- `base_optimizer` - Configured BootstrapFewShot instance (reused for each candidate)
- `num_candidate_programs` - Search space size (more = better exploration, slower)
- `dev_set` - Held-out examples for candidate evaluation (must be distinct from trainset)
- `max_concurrency` - Parallel workers for candidate evaluation
- `display_progress` - Toggle progress bars (useful for CI/testing)
- `seed` - Master seed (derives per-candidate seeds deterministically)

**Methods**:
```rust
impl BootstrapFewShotWithRandomSearch {
    pub fn builder() -> BootstrapFewShotWithRandomSearchBuilder;

    // Generate N candidates with different shuffles
    async fn generate_candidates<M>(
        &self,
        module: &M,
        trainset: Vec<Example>
    ) -> Result<Vec<ProgramCandidate>>
    where M: Module + Evaluator;

    // Evaluate a single candidate on dev set
    async fn evaluate_candidate<M>(
        &self,
        candidate: &ProgramCandidate,
        module: &M
    ) -> Result<f32>
    where M: Module + Evaluator;

    // Find best candidate by score
    fn select_best_candidate(&self, candidates: &[ProgramCandidate]) -> &ProgramCandidate;

    // Derive deterministic seed for candidate N
    fn derive_candidate_seed(&self, candidate_id: usize) -> u64;
}

impl Optimizer for BootstrapFewShotWithRandomSearch {
    async fn compile<M>(&self, module: &mut M, trainset: Vec<Example>) -> Result<()>
    where M: Module + Optimizable + Evaluator;
}
```

**Validation Rules**:
- num_candidate_programs must be > 0
- dev_set must not be empty
- max_concurrency must be > 0
- dev_set should be disjoint from trainset (warning if overlap detected)
- base_optimizer must be valid BootstrapFewShot instance

**State Transitions**: Stateless (functional optimizer)

**Relationships**:
- Contains: BootstrapFewShot as component
- Generates: Vec<ProgramCandidate>
- Evaluates: Candidates against dev_set
- Mutates: Module with best candidate's demos
- Extends: Optimizer trait

---

## Entity Relationships Diagram

```
Optimizer Trait
    ↑
    ├─ BootstrapFewShot
    │    ├─ uses → Trace (generates)
    │    ├─ uses → Example (as demonstrations)
    │    └─ mutates → Module (via Optimizable)
    │
    └─ BootstrapFewShotWithRandomSearch
         ├─ contains → BootstrapFewShot
         ├─ creates → ProgramCandidate
         │              └─ contains → Vec<Example>
         └─ mutates → Module (via Optimizable)

Trace
    ├─ contains → Example (inputs)
    ├─ contains → Prediction (outputs)
    └─ converts to → Example (demo)

Module (trait)
    ├─ implements → Optimizable
    ├─ implements → Evaluator
    ├─ contains → MetaSignature
    └─ modified by → Optimizer
```

---

## Data Flow

### BootstrapFewShot Workflow

```
Input: Module, Trainset
  ↓
1. Sample trainset if > max_labeled_demos
  ↓
2. Generate Traces (Module.forward + Evaluator.metric for each example)
  ↓
3. Filter Traces (score >= metric_threshold)
  ↓
4. Select top max_bootstrapped_demos Traces
  ↓
5. Convert Traces to Demos (Example format)
  ↓
6. Inject Demos into Module.signature.set_demos()
  ↓
Output: Optimized Module
```

### BootstrapFewShotWithRandomSearch Workflow

```
Input: Module, Trainset, DevSet
  ↓
For i in 0..num_candidate_programs (parallel):
  │
  1. Derive candidate seed from master seed + i
  │
  2. Shuffle trainset with candidate seed
  │
  3. Run BootstrapFewShot.compile() on shuffled trainset
  │
  4. Clone module with bootstrapped demos
  │
  5. Evaluate candidate on dev_set
  │
  6. Create ProgramCandidate with score
  ↓
Select candidate with highest score
  ↓
Apply best candidate's demos to module
  ↓
Output: Optimized Module
```

---

## Serialization Format

All entities use standard Rust serde serialization:

```rust
// Example serialized Trace (JSON)
{
  "inputs": {
    "data": {"question": "What is 2+2?"},
    "input_keys": ["question"],
    "output_keys": ["answer"]
  },
  "outputs": {
    "data": {"answer": "4"},
    "lm_usage": {"total_tokens": 50, ...}
  },
  "score": 1.0
}

// Example serialized ProgramCandidate (JSON)
{
  "id": 3,
  "seed": 42,
  "score": 0.82,
  "demos": [
    {"data": {"question": "...", "answer": "..."}, ...},
    ...
  ]
}
```

---

## Memory Considerations

**Trace Storage**:
- Single trace: ~1-10 KB (depends on field sizes)
- 50 traces: ~50-500 KB
- 200 traces: ~200 KB - 2 MB
- All fit comfortably in memory

**Candidate Storage**:
- Single candidate: ~10-100 KB (depends on demo count)
- 10 candidates: ~100 KB - 1 MB
- 20 candidates: ~200 KB - 2 MB
- Sequential processing can drop candidates after evaluation to reduce peak memory

**Peak Memory**:
- Worst case: Trainset (200 examples) + Traces (200) + Candidates (20) = ~6 MB
- Well within constraints (<2x module size requirement from spec)

---

## Extension Points

Future enhancements can extend these entities:

1. **Trace**: Add intermediate reasoning steps, token usage per step
2. **BootstrapFewShot**: Add trace diversity metrics, clustering-based selection
3. **ProgramCandidate**: Add confidence intervals, per-class scores
4. **BootstrapFewShotWithRandomSearch**: Add early stopping, Bayesian optimization

All extensions maintain backward compatibility via optional fields and builder pattern.
