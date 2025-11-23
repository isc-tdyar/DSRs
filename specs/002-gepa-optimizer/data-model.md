# Data Model: GEPA Optimizer Entities

**Date**: 2025-11-23
**Purpose**: Document existing data structures in GEPA optimizer implementation

**Note**: All entities described here **already exist** in the codebase. This document serves as reference for creating examples and tests.

---

## Core Entities

### 1. GEPACandidate

**Location**: `crates/dspy-rs/src/optimizer/gepa.rs:29-83`

**Purpose**: Represents a candidate program (instruction) in the evolutionary process

**Structure**:
```rust
pub struct GEPACandidate {
    /// Unique identifier assigned by Pareto frontier
    pub id: usize,

    /// The instruction/prompt for this candidate
    pub instruction: String,

    /// Name of the module this candidate targets
    pub module_name: String,

    /// Scores achieved on each evaluation example
    /// Length equals number of examples in validation set
    pub example_scores: Vec<f32>,

    /// Parent candidate ID (for lineage tracking)
    /// None for seed program (generation 0)
    pub parent_id: Option<usize>,

    /// Generation number in evolutionary process
    /// Starts at 0 for seed program, increments for mutations
    pub generation: usize,
}
```

**Methods**:

```rust
impl GEPACandidate {
    /// Create candidate from existing predictor
    pub fn from_predictor(
        predictor: &dyn Optimizable,
        module_name: impl Into<String>
    ) -> Self

    /// Calculate average score across all examples
    pub fn average_score(&self) -> f32

    /// Create mutated child candidate with new instruction
    pub fn mutate(
        &self,
        new_instruction: String,
        generation: usize
    ) -> Self
}
```

**Serialization**: Implements `Serialize` and `Deserialize` (via serde)

**Relationships**:
- Part of `ParetoFrontier.candidates` collection
- Referenced by `GEPAResult.best_candidate` and `GEPAResult.all_candidates`
- Forms parent-child relationships via `parent_id` field

**State Transitions**:
```
Creation:
  from_predictor() → GEPACandidate with id=0, generation=0, parent_id=None

Evolution:
  parent.mutate(instruction, gen) → Child with parent_id=Some(parent.id), generation=gen

Evaluation:
  Add to frontier → id assigned, example_scores populated

Selection:
  best_by_average() → Candidate with highest average score
```

**Validation Rules**:
- `id` is assigned by Pareto frontier (starts at 0, auto-increments)
- `instruction` must be non-empty string
- `example_scores` populated after evaluation (length = num_examples)
- `generation` starts at 0 and only increases
- `parent_id` is None only for generation 0

**Usage in Examples**:
```rust
// Create from seed program
let seed = GEPACandidate::from_predictor(&predictor, "qa_module");

// Access scores
let avg = seed.average_score();

// Create child
let child = seed.mutate("Improved instruction".to_string(), 1);
assert_eq!(child.parent_id, Some(seed.id));
assert_eq!(child.generation, 1);
```

---

### 2. ParetoFrontier

**Location**: `crates/dspy-rs/src/optimizer/pareto.rs:16-256`

**Purpose**: Manages non-dominated candidates using per-example dominance tracking

**Structure**:
```rust
pub struct ParetoFrontier {
    /// All candidates currently on the frontier
    candidates: Vec<GEPACandidate>,

    /// Maps example index to candidate IDs achieving max score
    /// example_id -> [candidate_ids]
    example_to_best: HashMap<usize, Vec<usize>>,

    /// Maps candidate ID to examples it wins on
    /// candidate_id -> {example_ids}
    candidate_to_examples: HashMap<usize, HashSet<usize>>,

    /// Next candidate ID to assign (auto-increment)
    next_id: usize,
}
```

**Methods**:

```rust
impl ParetoFrontier {
    /// Create new empty frontier
    pub fn new() -> Self

    /// Get number of candidates on frontier
    pub fn len(&self) -> usize

    /// Check if frontier is empty
    pub fn is_empty(&self) -> bool

    /// Get all candidates on frontier (immutable)
    pub fn candidates(&self) -> &[GEPACandidate]

    /// Add or update candidate based on per-example scores
    /// Returns true if candidate was added (non-dominated)
    pub fn add_candidate(
        &mut self,
        candidate: GEPACandidate,
        scores: &[f32]
    ) -> bool

    /// Sample candidate with probability proportional to coverage
    /// Coverage = number of examples candidate wins on
    pub fn sample_proportional_to_coverage(&self) -> Option<&GEPACandidate>

    /// Get best candidate by average score
    pub fn best_by_average(&self) -> Option<&GEPACandidate>

    /// Get statistics about current frontier state
    pub fn statistics(&self) -> ParetoStatistics
}
```

**Internal Methods** (not public, but important to understand):

```rust
impl ParetoFrontier {
    /// Remove candidates that don't win on any example
    fn prune_dominated(&mut self)
}
```

**Dominance Rules**:
- Candidate is **non-dominated** if it achieves highest score on ≥1 example
- Candidate is **dominated** if another candidate achieves equal/better scores on all examples AND strictly better on ≥1
- Ties (within epsilon=1e-6) count as equal scores
- Frontier automatically prunes dominated candidates

**Coverage-Weighted Sampling**:
- Coverage = number of examples candidate wins on
- Sampling probability ∝ coverage
- Higher coverage → higher selection probability
- Balances exploration (diverse candidates) and exploitation (successful ones)

**Relationships**:
- Contains collection of `GEPACandidate` instances
- Used internally by `GEPA.compile_with_feedback()`
- Provides `ParetoStatistics` for tracking

**State Transitions**:
```
Initialization:
  new() → Empty frontier (no candidates)

Adding Seed:
  add_candidate(seed, scores) → Frontier with 1 candidate

Evolution:
  for each generation:
    sample_proportional_to_coverage() → Parent candidate
    add_candidate(child, scores) → Frontier grows or stays same
    prune_dominated() → Remove dominated candidates (automatic)

Selection:
  best_by_average() → Best candidate to return
```

**Usage in Examples**:
```rust
// Create frontier
let mut frontier = ParetoFrontier::new();

// Add candidates
let added = frontier.add_candidate(candidate, &scores);
assert!(added, "Non-dominated candidates should be added");

// Sample parent
let parent = frontier.sample_proportional_to_coverage().unwrap();

// Get best
let best = frontier.best_by_average().unwrap();

// Get statistics
let stats = frontier.statistics();
println!("Frontier size: {}", stats.num_candidates);
```

---

### 3. ParetoStatistics

**Location**: `crates/dspy-rs/src/optimizer/pareto.rs:257-274`

**Purpose**: Snapshot of Pareto frontier metrics at a point in time

**Structure**:
```rust
pub struct ParetoStatistics {
    /// Number of candidates on the frontier
    pub num_candidates: usize,

    /// Number of examples covered by at least one candidate
    pub num_examples_covered: usize,

    /// Average number of examples won by each candidate
    pub avg_coverage: f32,

    /// Maximum coverage (most examples won by any candidate)
    pub max_coverage: usize,

    /// Minimum coverage (fewest examples won by any candidate)
    pub min_coverage: usize,
}
```

**Serialization**: Implements `Serialize` and `Deserialize`

**Derived Metrics**:
- **Diversity**: Higher `num_candidates` indicates more diverse frontier
- **Specialization**: Lower `avg_coverage` suggests specialized candidates
- **Balance**: `max_coverage - min_coverage` shows distribution evenness

**Relationships**:
- Contained in `GEPAResult.frontier_history` (one per generation)
- Computed by `ParetoFrontier.statistics()`

**Usage in Examples**:
```rust
// Get current statistics
let stats = frontier.statistics();

println!("Frontier has {} candidates", stats.num_candidates);
println!("Covering {} examples", stats.num_examples_covered);
println!("Average coverage: {:.2}", stats.avg_coverage);
println!("Coverage range: {} - {}", stats.min_coverage, stats.max_coverage);

// Track over generations
for (gen, stats) in result.frontier_history.iter().enumerate() {
    println!("Gen {}: {} candidates, avg coverage {:.2}",
        gen, stats.num_candidates, stats.avg_coverage);
}
```

---

### 4. GEPAResult

**Location**: `crates/dspy-rs/src/optimizer/gepa.rs:86-111`

**Purpose**: Comprehensive results from GEPA optimization

**Structure**:
```rust
pub struct GEPAResult {
    /// Best candidate found (by average score)
    pub best_candidate: GEPACandidate,

    /// All candidates evaluated during optimization
    pub all_candidates: Vec<GEPACandidate>,

    /// Total number of rollouts performed
    /// (module executions for trace collection + evaluation)
    pub total_rollouts: usize,

    /// Total LM calls made during optimization
    /// (for reflection and mutation)
    pub total_lm_calls: usize,

    /// Evolution history: (generation, best_score_at_generation)
    pub evolution_history: Vec<(usize, f32)>,

    /// Highest score achieved on each validation task
    /// (Currently empty, TODO for future)
    pub highest_score_achieved_per_val_task: Vec<f32>,

    /// Best outputs on validation set (if tracked)
    /// (Currently None, TODO for future)
    pub best_outputs_valset: Option<Vec<Prediction>>,

    /// Pareto frontier statistics over time
    /// (one entry per generation)
    pub frontier_history: Vec<ParetoStatistics>,
}
```

**Serialization**: Implements `Serialize` and `Deserialize`

**Derived Metrics**:
```rust
// Evolution trajectory
let improvement = result.evolution_history.last().unwrap().1
                - result.evolution_history.first().unwrap().1;

// Convergence speed
let iterations_to_converge = result.evolution_history
    .windows(2)
    .position(|w| (w[1].1 - w[0].1).abs() < 0.01)
    .unwrap_or(result.evolution_history.len());

// Final frontier diversity
let final_frontier = result.frontier_history.last().unwrap();
```

**Relationships**:
- Returned by `GEPA.compile_with_feedback()`
- Contains `GEPACandidate` instances
- Contains `ParetoStatistics` snapshots

**Usage in Examples**:
```rust
// Run optimization
let result = optimizer.compile_with_feedback(&mut module, trainset).await?;

// Access best candidate
println!("Best instruction: {}", result.best_candidate.instruction);
println!("Best score: {:.3}", result.best_candidate.average_score());

// Show evolution
for (gen, score) in &result.evolution_history {
    println!("Generation {}: {:.3}", gen, score);
}

// Resource usage
println!("Total rollouts: {}", result.total_rollouts);
println!("Total LM calls: {}", result.total_lm_calls);

// Frontier evolution
for (gen, stats) in result.frontier_history.iter().enumerate() {
    println!("Gen {}: {} candidates, {:.2} avg coverage",
        gen, stats.num_candidates, stats.avg_coverage);
}
```

---

### 5. FeedbackMetric

**Location**: `crates/dspy-rs/src/evaluate/mod.rs`

**Purpose**: Return type for FeedbackEvaluator, provides both score and textual feedback

**Structure**:
```rust
pub struct FeedbackMetric {
    /// Numeric score for Pareto comparison (0.0 to 1.0 typical)
    pub score: f32,

    /// Textual feedback for LLM reflection
    pub feedback: String,
}
```

**Usage in GEPA**:
- `score` field used for per-example dominance in Pareto frontier
- `feedback` field used in `ReflectOnTrace` signature to analyze weaknesses

**Example Implementation**:
```rust
impl FeedbackEvaluator for SimpleQAModule {
    async fn feedback_metric(
        &self,
        example: &Example,
        prediction: &Prediction
    ) -> FeedbackMetric {
        let expected = example.get("answer").as_str().unwrap_or("");
        let predicted = prediction.get("answer", None).as_str().unwrap_or("");

        let exact_match = expected.trim().eq_ignore_ascii_case(predicted.trim());
        let partial_match = predicted.to_lowercase().contains(&expected.to_lowercase());

        let score = if exact_match {
            1.0
        } else if partial_match {
            0.5
        } else {
            0.0
        };

        let feedback = if exact_match {
            format!("✓ Correct answer: '{}'", expected)
        } else if partial_match {
            format!("⚠ Partial match: expected '{}', got '{}'", expected, predicted)
        } else {
            format!("✗ Incorrect: expected '{}', got '{}'", expected, predicted)
        };

        FeedbackMetric { score, feedback }
    }
}
```

**Best Practices**:
- **score**: Should be normalized (0.0-1.0) for consistent Pareto comparison
- **feedback**: Should be concise but informative for LLM reflection
- **feedback**: Use symbols (✓, ✗, ⚠) for quick visual parsing
- **feedback**: Include both expected and actual values for context

---

## Entity Relationships

### Containment Hierarchy

```
GEPAResult
├── best_candidate: GEPACandidate
├── all_candidates: Vec<GEPACandidate>
├── evolution_history: Vec<(usize, f32)>
└── frontier_history: Vec<ParetoStatistics>

ParetoFrontier (internal to GEPA)
├── candidates: Vec<GEPACandidate>
├── example_to_best: HashMap<usize, Vec<usize>>
└── candidate_to_examples: HashMap<usize, HashSet<usize>>

GEPACandidate
├── id: usize
├── instruction: String
├── module_name: String
├── example_scores: Vec<f32>
├── parent_id: Option<usize>
└── generation: usize
```

### Evolution Flow

```
┌─────────────────────────────────────────────┐
│ 1. Initialize Frontier with Seed           │
│    from_predictor() → GEPACandidate        │
│    add_candidate() → ParetoFrontier        │
└─────────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────────┐
│ 2. For Each Generation:                     │
│    sample_proportional_to_coverage() → Parent│
│    collect_traces() → FeedbackMetric[]     │
│    generate_mutation() → new_instruction    │
│    mutate() → Child GEPACandidate          │
│    add_candidate() → Update Frontier       │
│    statistics() → ParetoStatistics         │
└─────────────────────────────────────────────┘
                    ↓
┌─────────────────────────────────────────────┐
│ 3. Select Best:                             │
│    best_by_average() → Best GEPACandidate  │
│    Build GEPAResult with all candidates    │
└─────────────────────────────────────────────┘
```

---

## Validation Summary

### GEPACandidate Validation
- ✅ `id` assigned by frontier (auto-increment)
- ✅ `instruction` non-empty
- ✅ `example_scores` matches num_examples after evaluation
- ✅ `parent_id` None only for generation 0
- ✅ `generation` monotonically increasing

### ParetoFrontier Invariants
- ✅ All candidates on frontier are non-dominated
- ✅ Each candidate wins on at least 1 example
- ✅ `example_to_best` maps every example to candidate(s)
- ✅ `candidate_to_examples` bidirectional consistency with `example_to_best`
- ✅ Frontier size bounded by (num_candidates ≤ num_examples)

### GEPAResult Consistency
- ✅ `best_candidate` exists in `all_candidates`
- ✅ `evolution_history` length ≤ num_iterations
- ✅ `frontier_history` length matches evolution_history
- ✅ `total_rollouts` ≥ num_examples (at least one evaluation)
- ✅ `total_lm_calls` = 2 × num_mutations (reflection + proposal)

---

## Notes for Example/Test Creation

1. **Module Requirements**:
   - Must implement `Module` trait (forward method)
   - Must implement `Optimizable` trait (parameters method)
   - Must implement `FeedbackEvaluator` trait (feedback_metric method)

2. **Data Requirements**:
   - Training set: 5-10 examples recommended for examples
   - Validation set: Optional, falls back to training set
   - Examples must have input and output fields matching signature

3. **Evolution Tracking**:
   - Enable `track_stats(true)` to get evolution_history and frontier_history
   - Use evolution_history to verify score improvements
   - Use frontier_history to verify diversity maintenance

4. **Budget Testing**:
   - Set `max_rollouts` to small value to test early termination
   - Verify `total_rollouts` in result respects limit
   - Note: `max_lm_calls` not currently enforced (known issue)

5. **Determinism**:
   - GEPA evolution is currently non-deterministic (uses thread_rng)
   - Don't expect exact reproducibility across runs
   - Focus on qualitative improvements (scores should generally improve)
