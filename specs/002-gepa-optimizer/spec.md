# Feature Specification: GEPA Optimizer Documentation & Examples

**Feature Branch**: `002-gepa-optimizer`
**Created**: 2025-11-23
**Status**: Documentation Phase (Implementation Already Complete)
**Input**: User description: "implement GEPA optimization algorithm based on the DSPy codebase"

## Executive Summary

**IMPORTANT**: GEPA optimizer is **already fully implemented** in the codebase at `crates/dspy-rs/src/optimizer/gepa.rs` (534 lines) with supporting Pareto frontier management at `crates/dspy-rs/src/optimizer/pareto.rs` (275 lines). Basic unit tests exist.

**What's Missing**: End-to-end examples, integration tests with real API, and comprehensive documentation (following the pattern from BootstrapFewShot feature #001-bootstrap-fewshot).

**This Specification**: Documents the existing GEPA implementation and outlines the completion work needed to make it production-ready with examples and tests.

## User Scenarios & Testing

### User Story 1 - Basic GEPA Optimization (Priority: P1) 🎯 MVP

**Description**: As an ML engineer, I want to use GEPA to optimize my module's instruction through evolutionary search with LLM-driven reflection, so that I can discover high-quality prompts that outperform manual tuning.

**Why this priority**: Core value proposition of GEPA - enables automatic prompt optimization through reflective evolution. This is the primary use case and must work first.

**Current Status**: ✅ IMPLEMENTED in `gepa.rs:220-533` but ❌ MISSING example

**Independent Test**: Create a simple QA module with FeedbackEvaluator, run GEPA for 5 iterations, verify evolution produces improving scores and best instruction is applied to module.

**Acceptance Scenarios**:

1. **Given** a module implementing FeedbackEvaluator with initial instruction,
   **When** I run `GEPA::builder().num_iterations(10).build().compile_with_feedback(&mut module, trainset)`,
   **Then** GEPA returns GEPAResult with improved instruction and evolution history showing score improvements

2. **Given** GEPA is configured with minibatch_size=25,
   **When** optimization runs,
   **Then** each iteration samples 25 examples for trace collection and reflection

3. **Given** GEPA completes optimization,
   **When** I inspect the returned GEPAResult,
   **Then** I can access best_candidate, evolution_history, total_rollouts, and all_candidates for analysis

**Existing Code**:
- Core algorithm: `gepa.rs:384-533` (`compile_with_feedback` method)
- Frontier initialization: `gepa.rs:222-250`
- Trace collection: `gepa.rs:277-302`
- LLM reflection: `gepa.rs:305-366`

**TODO**:
- [ ] Create `examples/13-optimize-gepa.rs` demonstrating end-to-end usage
- [ ] Create integration test with real OpenAI API
- [ ] Update CHANGELOG.md with GEPA feature

---

### User Story 2 - Track Evolution Progress (Priority: P2)

**Description**: As a researcher analyzing optimizer behavior, I want to access detailed evolution history and Pareto frontier statistics, so that I can understand convergence patterns and candidate diversity.

**Why this priority**: Essential for debugging optimization and understanding GEPA's behavior. Secondary to basic functionality but critical for production use.

**Current Status**: ✅ IMPLEMENTED via GEPAResult struct but ❌ NO examples showing how to use it

**Independent Test**: Run GEPA with `track_stats=true`, verify GEPAResult contains evolution_history with (generation, best_score) tuples and frontier_history with ParetoStatistics.

**Acceptance Scenarios**:

1. **Given** GEPA is configured with `track_stats(true)`,
   **When** optimization completes,
   **Then** GEPAResult.evolution_history contains best score at each generation

2. **Given** GEPA has run for 10 iterations,
   **When** I inspect GEPAResult.frontier_history,
   **Then** I see Pareto frontier statistics (num_candidates, coverage) at each generation

3. **Given** I want to analyze all explored candidates,
   **When** I access GEPAResult.all_candidates,
   **Then** I get Vec<GEPACandidate> with full lineage tracking (id, parent_id, generation)

**Existing Code**:
- GEPAResult struct: `gepa.rs:86-111`
- Statistics tracking: `gepa.rs:405-407` (initialization) and `gepa.rs:487-495` (per-iteration)
- ParetoStatistics: `pareto.rs:257-274`

**TODO**:
- [ ] Add example showing how to plot evolution_history
- [ ] Document typical convergence patterns in rustdoc

---

### User Story 3 - Budget-Constrained Optimization (Priority: P3)

**Description**: As an ML engineer with cost constraints, I want to limit GEPA optimization by max rollouts or LM calls, so that I can prevent runaway costs during experimentation.

**Why this priority**: Important for production use but not essential for initial MVP. Users can manually limit iterations in P1.

**Current Status**: ✅ IMPLEMENTED via `max_rollouts` and `max_lm_calls` parameters but ❌ NO examples

**Independent Test**: Run GEPA with `max_rollouts(100)`, verify optimization stops when rollout count reaches 100 and GEPAResult reports actual usage.

**Acceptance Scenarios**:

1. **Given** GEPA is configured with `.max_rollouts(Some(100))`,
   **When** total rollouts reaches 100,
   **Then** optimization terminates early and returns best candidate from partial evolution

2. **Given** GEPA is configured with `.max_lm_calls(Some(20))`,
   **When** LM calls for reflection/mutation reaches 20,
   **Then** optimization stops and GEPAResult shows actual LM calls used

3. **Given** both max_rollouts and max_lm_calls are set,
   **When** either limit is reached,
   **Then** optimization terminates and reports which limit was hit

**Existing Code**:
- Budget parameters: `gepa.rs:208-211` (builder fields)
- Budget checking: `gepa.rs:415-421` (max_rollouts check in main loop)
- Usage tracking: `gepa.rs:408-409` (total_rollouts, total_lm_calls counters)

**TODO**:
- [ ] Add example demonstrating budget-limited optimization
- [ ] Test that max_lm_calls actually terminates (currently only max_rollouts is checked)

---

### User Story 4 - Dual-Model Setup for Cost Efficiency (Priority: P3)

**Description**: As an ML engineer, I want to use a cheaper/faster model for reflection and mutation while using a high-quality model for task execution, so that I can reduce meta-prompting costs.

**Why this priority**: Nice-to-have optimization for production deployments. Not essential for MVP.

**Current Status**: ✅ IMPLEMENTED via `prompt_model` parameter but ❌ NO examples

**Independent Test**: Configure GEPA with `prompt_model(gpt-4o-mini)` while using `gpt-4o` for task execution, verify reflection/mutation uses mini model.

**Acceptance Scenarios**:

1. **Given** global LM is set to `gpt-4o` and GEPA has `.prompt_model(Some(gpt_4o_mini_instance))`,
   **When** GEPA performs reflection and mutation,
   **Then** the prompt_model (gpt-4o-mini) is used for LLM meta-prompting

2. **Given** GEPA has `.prompt_model(None)`,
   **When** reflection is performed,
   **Then** the global default LM is used

3. **Given** prompt_model is configured with custom temperature,
   **When** mutations are generated,
   **Then** temperature affects creativity of proposed instructions

**Existing Code**:
- Builder parameter: `gepa.rs:214` (prompt_model field)
- Usage in reflection: `gepa.rs:327-334` and `gepa.rs:350-357`
- Temperature application: `gepa.rs:196` (temperature field) and `gepa.rs:328`, `gepa.rs:351`

**TODO**:
- [ ] Add example showing dual-model configuration
- [ ] Document cost savings in rustdoc

---

### Edge Cases

- **Empty training set**: Should return error during frontier initialization (currently panics - needs graceful error)
- **All candidates dominated**: Frontier correctly rejects dominated candidates, evolution continues with existing frontier ✅
- **FeedbackEvaluator not implemented**: `compile()` method returns clear error message guiding user to implement trait ✅
- **Budget reached before first child**: Terminates early, returns seed program as best candidate ✅
- **LLM reflection fails**: Currently propagates error and terminates optimization (could be more graceful - skip mutation?)
- **Tied scores on all examples**: Frontier keeps all tied candidates via epsilon comparison ✅
- **Frontier sampling with empty frontier**: Returns None gracefully ✅
- **Module has no predictors**: Would fail during parameter access (needs error handling)

## Requirements

### Functional Requirements

**IMPORTANT**: All core functional requirements are ALREADY IMPLEMENTED. Requirements listed below describe existing functionality and identify gaps in testing/documentation.

- **FR-001**: GEPA MUST accept a module implementing FeedbackEvaluator and optimize its instruction through evolutionary search ✅ IMPLEMENTED (`gepa.rs:384-533`)

- **FR-002**: GEPA MUST maintain a Pareto frontier of non-dominated candidates based on per-example scores ✅ IMPLEMENTED (`pareto.rs:16-256`)

- **FR-003**: GEPA MUST use LLM-driven reflection on execution traces to generate improved instructions ✅ IMPLEMENTED (`gepa.rs:305-366`)

- **FR-004**: GEPA MUST support budget constraints via max_rollouts and max_lm_calls parameters ✅ IMPLEMENTED (`gepa.rs:415-421`) ⚠️ PARTIAL (only max_rollouts is checked)

- **FR-005**: GEPA MUST track detailed optimization statistics including evolution history and frontier metrics ✅ IMPLEMENTED (`gepa.rs:405-495`)

- **FR-006**: GEPA MUST support separate LM for meta-prompting (reflection/mutation) vs task execution ✅ IMPLEMENTED (`gepa.rs:327-357`)

- **FR-007**: Pareto frontier MUST perform coverage-weighted sampling for parent selection ✅ IMPLEMENTED (`pareto.rs:163-204`)

- **FR-008**: Pareto frontier MUST automatically prune dominated candidates ✅ IMPLEMENTED (`pareto.rs:140-160`)

- **FR-009**: GEPACandidate MUST track lineage (parent_id, generation) for analysis ✅ IMPLEMENTED (`gepa.rs:29-83`)

- **FR-010**: GEPA MUST return GEPAResult with comprehensive optimization details ✅ IMPLEMENTED (`gepa.rs:86-111`, `gepa.rs:522-532`)

### Non-Functional Requirements

- **NFR-001**: GEPA SHOULD support deterministic evolution via seed parameter ❌ NOT IMPLEMENTED (uses rand::thread_rng)

- **NFR-002**: Candidate evaluation MUST use parallel execution for performance ✅ IMPLEMENTED (`gepa.rs:252-275` with futures::join_all)

- **NFR-003**: API MUST be consistent with other optimizers (Optimizer trait, builder pattern) ✅ IMPLEMENTED

- **NFR-004**: Error messages MUST clearly guide users (e.g., FeedbackEvaluator requirement) ✅ IMPLEMENTED (`gepa.rs:376-380`)

- **NFR-005**: Documentation MUST include end-to-end examples ❌ NOT IMPLEMENTED

- **NFR-006**: Integration tests MUST verify real API usage ❌ NOT IMPLEMENTED

### Documentation Requirements

- **DR-001**: Create `examples/13-optimize-gepa.rs` with end-to-end example ❌ TODO
- **DR-002**: Create `tests/gepa_integration_test.rs` with real API test ❌ TODO
- **DR-003**: Update `CHANGELOG.md` with GEPA and Pareto features ❌ TODO
- **DR-004**: Enhance module-level rustdoc with comprehensive usage patterns ❌ TODO
- **DR-005**: Document FeedbackEvaluator requirement prominently ⚠️ PARTIAL (mentioned in error, needs rustdoc)

### Key Entities

- **GEPACandidate**: Represents a candidate program in evolution
  - Attributes: id, instruction, module_name, example_scores, parent_id, generation
  - Methods: from_predictor, average_score, mutate
  - Location: `gepa.rs:29-83`

- **ParetoFrontier**: Manages non-dominated candidates with per-example tracking
  - Attributes: candidates, example_to_best map, candidate_to_examples map
  - Methods: add_candidate, sample_proportional_to_coverage, best_by_average, prune_dominated
  - Location: `pareto.rs:16-256`

- **GEPAResult**: Comprehensive optimization results
  - Attributes: best_candidate, all_candidates, total_rollouts, total_lm_calls, evolution_history, frontier_history
  - Location: `gepa.rs:86-111`

- **ParetoStatistics**: Metrics about frontier state
  - Attributes: num_candidates, num_examples_covered, avg_coverage, max_coverage, min_coverage
  - Location: `pareto.rs:257-274`

## Success Criteria

### Measurable Outcomes

- **SC-001**: Example code MUST successfully run GEPA optimization with real API and produce improved instructions ❌ TODO (needs example)

- **SC-002**: Integration test MUST show evolution improving scores over iterations (e.g., generation 0: 0.3, generation 10: 0.7) ❌ TODO (needs test)

- **SC-003**: Pareto frontier MUST maintain 2-5 diverse candidates during typical optimization runs ✅ IMPLEMENTED (needs validation in integration test)

- **SC-004**: Documentation MUST enable a new user to run GEPA optimization in < 10 minutes ❌ TODO (needs comprehensive docs/examples)

- **SC-005**: Budget limits MUST terminate optimization within ±1 iteration of specified limit ⚠️ PARTIAL (needs test validation)

- **SC-006**: All existing unit tests MUST pass ✅ VERIFIED (`test_gepa.rs`, `test_pareto.rs`)

### Completion Checklist

#### Already Complete ✅
- [x] Core GEPA algorithm implementation
- [x] Pareto frontier management
- [x] LLM-based reflection and mutation (ReflectOnTrace, ProposeImprovedInstruction)
- [x] Budget control mechanisms (max_rollouts, max_lm_calls parameters)
- [x] Basic unit tests (GEPACandidate, ParetoFrontier)
- [x] Coverage-weighted sampling
- [x] Lineage tracking
- [x] Statistics and result reporting
- [x] Optimizer trait implementation
- [x] Module exports in mod.rs

#### Needs Completion ❌
- [ ] End-to-end example (`examples/13-optimize-gepa.rs`)
- [ ] Integration test with real API (`tests/gepa_integration_test.rs`)
- [ ] CHANGELOG.md documentation
- [ ] Enhanced rustdoc with usage examples
- [ ] Add seed parameter for deterministic evolution (optional enhancement)
- [ ] Fix max_lm_calls budget checking (currently only max_rollouts is checked)
- [ ] Add error handling for empty training set
- [ ] Test edge cases (empty frontier, reflection failures, tied scores)

## Implementation Notes

### Existing Code Structure

**Core Algorithm** (`gepa.rs:1-534`):
1. **LLM Signatures** (`gepa.rs:120-174`):
   - `ReflectOnTrace`: Analyzes execution traces and identifies weaknesses
   - `ProposeImprovedInstruction`: Generates improved instruction based on reflection
   - `SelectModuleToImprove`: (Not currently used) Selects module to optimize in multi-module programs

2. **GEPA Struct** (`gepa.rs:180-218`):
   - Configuration via builder pattern
   - Fields: num_iterations, minibatch_size, num_trials, temperature, track_stats, etc.

3. **Core Methods**:
   - `initialize_frontier`: Sets up Pareto frontier with seed program (`gepa.rs:222-250`)
   - `evaluate_candidate`: Parallel evaluation on examples (`gepa.rs:252-275`)
   - `collect_traces`: Gathers execution traces with feedback (`gepa.rs:277-302`)
   - `generate_mutation`: Two-stage LLM reflection and mutation (`gepa.rs:305-366`)
   - `compile_with_feedback`: Main evolutionary loop (`gepa.rs:384-533`)

**Pareto Frontier** (`pareto.rs:1-275`):
1. **ParetoFrontier Struct** (`pareto.rs:16-256`):
   - Maintains candidates with per-example dominance tracking
   - Methods: add_candidate, prune_dominated, sample_proportional_to_coverage, best_by_average

2. **Key Algorithms**:
   - Per-example dominance check (`pareto.rs:75-100`)
   - Dominated candidate pruning (`pareto.rs:140-160`)
   - Coverage-weighted sampling (`pareto.rs:163-204`)
   - Frontier statistics (`pareto.rs:216-248`)

### Testing Strategy

**Unit Tests** (✅ Implemented):
- `test_gepa.rs`: GEPACandidate creation, average_score, mutation
- `test_pareto.rs`: Frontier operations, dominance, sampling, statistics

**Integration Tests** (❌ TODO):
- Full GEPA run with real OpenAI API
- Verify evolution produces improving scores
- Test budget limits actually work
- Verify Pareto frontier maintains diversity
- Test graceful handling of edge cases

**Examples** (❌ TODO):
- Simple QA module with FeedbackEvaluator implementation
- GEPA configuration with all key parameters
- Evolution tracking and visualization
- Dual-model setup (task LM vs meta-prompting LM)
- Budget-constrained optimization

### Completion Work Plan

Following the BootstrapFewShot pattern from #001-bootstrap-fewshot:

**Phase 1: Create Example**
1. Define module implementing FeedbackEvaluator (similar to SimpleQAModule in bootstrap example)
2. Implement feedback_metric() returning both score and textual feedback
3. Configure GEPA with reasonable defaults
4. Run optimization and print evolution progress
5. Compare optimized vs non-optimized performance
6. File: `examples/13-optimize-gepa.rs` (~200-250 lines)

**Phase 2: Create Integration Test**
1. Test GEPA with real OpenAI API
2. Verify scores improve over iterations
3. Test budget limits (max_rollouts, max_lm_calls)
4. Verify Pareto frontier behavior
5. Test edge cases
6. File: `tests/gepa_integration_test.rs` (~150-200 lines)

**Phase 3: Documentation**
1. Update CHANGELOG.md with GEPA and Pareto features
2. Add comprehensive example usage
3. Document FeedbackEvaluator requirement
4. Add technical notes about evolution process
5. Enhance rustdoc in gepa.rs and pareto.rs

**Phase 4: Optional Enhancements**
1. Add seed parameter for deterministic evolution
2. Fix max_lm_calls budget checking
3. Improve error handling for edge cases
4. Add multi-module optimization support (using SelectModuleToImprove)

### Reference Implementation

Based on existing BootstrapFewShot example (`examples/12-optimize-bootstrap.rs`):

```rust
// Example structure for 13-optimize-gepa.rs

#[Signature]
struct SimpleQA {
    #[input]
    pub question: String,

    #[output]
    pub answer: String,
}

#[derive(Builder, Optimizable)]
pub struct SimpleQAModule {
    #[parameter]
    pub predictor: Predict,
}

impl Module for SimpleQAModule {
    async fn forward(&self, inputs: Example) -> Result<Prediction> {
        self.predictor.forward(inputs).await
    }
}

impl FeedbackEvaluator for SimpleQAModule {
    async fn feedback_metric(&self, example: &Example, prediction: &Prediction) -> FeedbackMetric {
        // Return both score and textual feedback
        let expected = example.get("answer").as_str().unwrap_or("");
        let predicted = prediction.get("answer", None).as_str().unwrap_or("");

        let score = if expected == predicted { 1.0 } else { 0.0 };
        let feedback = format!(
            "Expected: {}, Got: {}, Match: {}",
            expected, predicted, expected == predicted
        );

        FeedbackMetric { score, feedback }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // Configure LM
    configure(LM::builder().model("openai:gpt-4o-mini".to_string()).build().await?);

    // Create data
    let (trainset, devset) = create_sample_data();

    // Create optimizer
    let optimizer = GEPA::builder()
        .num_iterations(10)
        .minibatch_size(5)
        .temperature(1.0)
        .track_stats(true)
        .build();

    // Optimize
    let mut module = SimpleQAModule::builder().build();
    let result = optimizer.compile_with_feedback(&mut module, trainset).await?;

    // Display results
    println!("Best instruction: {}", result.best_candidate.instruction);
    println!("Best score: {:.3}", result.best_candidate.average_score());

    // Show evolution
    for (gen, score) in result.evolution_history {
        println!("Generation {}: {:.3}", gen, score);
    }

    Ok(())
}
```

## References

- **Paper**: "GEPA: Reflective Prompt Evolution Can Outperform Reinforcement Learning" (Agrawal et al., 2025)
  - arXiv: 2507.19457
  - Key Concepts: Per-example dominance, coverage-weighted sampling, LLM-driven reflection

- **Related DSPy Optimizers**:
  - COPRO: Breadth-first search with coordinate descent (`crates/dspy-rs/src/optimizer/copro.rs`)
  - MIPROv2: Grid-based search with best practices (`crates/dspy-rs/src/optimizer/mipro.rs`)
  - BootstrapFewShot: Demonstration bootstrapping (`crates/dspy-rs/src/optimizer/bootstrap.rs`)

- **Pattern Reference**:
  - BootstrapFewShot example: `examples/12-optimize-bootstrap.rs`
  - BootstrapFewShot tests: `tests/bootstrap_optimizer_test.rs`
  - BootstrapFewShot CHANGELOG: `CHANGELOG.md:10-62`

##Files Involved

**Existing Implementation** (✅ Complete):
- `crates/dspy-rs/src/optimizer/gepa.rs` (534 lines) - Core GEPA algorithm
- `crates/dspy-rs/src/optimizer/pareto.rs` (275 lines) - Pareto frontier
- `crates/dspy-rs/src/optimizer/mod.rs` (lines 4, 11) - Module exports
- `crates/dspy-rs/tests/test_gepa.rs` (33 lines) - Basic unit tests
- `crates/dspy-rs/tests/test_pareto.rs` (84 lines) - Pareto unit tests

**To Be Created** (❌ TODO):
- `crates/dspy-rs/examples/13-optimize-gepa.rs` - End-to-end example
- `crates/dspy-rs/tests/gepa_integration_test.rs` - Integration test with real API
- `CHANGELOG.md` - Add GEPA/Pareto documentation
- Enhanced rustdoc in `gepa.rs` and `pareto.rs`

## Open Questions

1. **Q**: Should we add seed parameter for reproducible evolution?
   **A**: Yes, add to GEPA builder and use seeded RNG in Pareto frontier sampling

2. **Q**: Should we implement multi-module optimization (SelectModuleToImprove)?
   **A**: Defer to future iteration - focus on single-module optimization for MVP

3. **Q**: Should we track best outputs on validation set (track_best_outputs)?
   **A**: Defer to future iteration - implement if use case emerges

4. **Q**: How should we handle LLM reflection failures?
   **A**: Currently propagates error. Could improve by skipping mutation and continuing evolution.

5. **Q**: Should max_lm_calls be checked in main loop?
   **A**: Yes, currently only max_rollouts is checked - add max_lm_calls check

6. **Q**: What is reasonable default for num_iterations?
   **A**: Current default is 20 - reasonable for initial runs, users can increase for better results
