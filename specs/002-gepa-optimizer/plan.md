# Implementation Plan: GEPA Optimizer Documentation & Examples

**Branch**: `002-gepa-optimizer` | **Date**: 2025-11-23 | **Spec**: [spec.md](./spec.md)
**Input**: Feature specification from `/specs/002-gepa-optimizer/spec.md`

**Note**: This is a **documentation and testing completion task** for existing GEPA implementation. Core algorithm already complete.

## Summary

**Primary Requirement**: Create comprehensive examples, integration tests, and documentation for the existing GEPA (Genetic-Pareto) optimizer implementation.

**Technical Approach**: Following the BootstrapFewShot pattern (#001-bootstrap-fewshot), create:
1. End-to-end example demonstrating GEPA with FeedbackEvaluator
2. Integration test with real OpenAI API verifying evolution
3. CHANGELOG documentation with usage examples
4. Enhanced rustdoc with comprehensive patterns

**Current Status**: GEPA optimizer fully implemented (809 lines across gepa.rs + pareto.rs), basic unit tests exist, but missing examples and documentation.

## Technical Context

**Language/Version**: Rust 2024 edition (nightly required for some features)
**Primary Dependencies**:
- `dspy-rs` core library (Module, Optimizable, FeedbackEvaluator traits)
- `tokio` for async runtime
- `bon` for builder pattern
- `serde` for serialization
- `futures` for parallel execution
- `rand` for Pareto frontier sampling
- `anyhow` for error handling

**Storage**: N/A (in-memory optimization, results returned in GEPAResult struct)
**Testing**:
- Existing: `cargo test` for unit tests (`test_gepa.rs`, `test_pareto.rs`)
- TODO: Integration tests with real API, example validation

**Target Platform**: Same as DSPy-rs library (Linux, macOS, Windows - any tokio-supported platform)
**Project Type**: Library feature completion (examples + tests + docs)
**Performance Goals**:
- Parallel candidate evaluation via `futures::join_all`
- Minibatch-based trace collection (configurable size)
- Target: ~10-20 iterations in reasonable time with GPT-4o-mini for meta-prompting

**Constraints**:
- Must implement FeedbackEvaluator trait (not just Evaluator) - returns score + textual feedback
- Examples must use real API (require OPENAI_API_KEY)
- Sequential candidate evaluation due to `&mut module` ownership constraints

**Scale/Scope**:
- Add 1 comprehensive example (~200-250 lines)
- Add 1 integration test (~150-200 lines)
- Update CHANGELOG with ~50-100 lines of documentation
- No new implementation code (existing code is complete)

## Constitution Check

*GATE: Since this is a completion task for existing implementation, standard library development practices apply.*

**Applicable Principles from DSPy-rs Codebase**:

1. **Example-Driven Documentation**: All optimizers should have runnable examples
   - Status: ✅ COPRO, MIPROv2, BootstrapFewShot have examples
   - GEPA Status: ❌ Missing example (to be created in Phase 1)

2. **Integration Testing**: Optimizers should be tested with real API calls
   - Status: ✅ BootstrapFewShot has integration test pattern
   - GEPA Status: ⚠️ Only unit tests exist (integration test in Phase 1)

3. **CHANGELOG Documentation**: New features must be documented
   - Status: ✅ BootstrapFewShot documented in CHANGELOG
   - GEPA Status: ❌ Missing (to be added in Phase 1)

4. **Rustdoc Completeness**: Public APIs must have comprehensive documentation
   - Status: ⚠️ GEPA has basic rustdoc but needs enhancement
   - Action: Enhance with usage examples and patterns

**Gates Status**:
- ✅ No new dependencies required
- ✅ No breaking API changes
- ✅ Follows existing optimizer patterns
- ✅ Uses established testing infrastructure

**Post-Design Re-check**: Will verify after Phase 1 that examples and tests follow established patterns.

## Project Structure

### Documentation (this feature)

```text
specs/002-gepa-optimizer/
├── spec.md              # Feature specification (COMPLETE)
├── plan.md              # This file (/speckit.plan output)
├── research.md          # Phase 0 output (existing code analysis)
├── data-model.md        # Phase 1 output (existing entities documentation)
├── quickstart.md        # Phase 1 output (GEPA usage guide)
├── contracts/           # Phase 1 output (API signatures)
│   └── gepa-api.md     # Public API documentation
└── tasks.md             # Phase 2 output (/speckit.tasks - NOT created yet)
```

### Source Code (repository root - existing files)

```text
crates/dspy-rs/
├── src/
│   ├── optimizer/
│   │   ├── gepa.rs              # Core GEPA algorithm (534 lines) ✅ EXISTS
│   │   ├── pareto.rs            # Pareto frontier (275 lines) ✅ EXISTS
│   │   ├── bootstrap.rs         # Reference pattern ✅ EXISTS
│   │   └── mod.rs               # Exports (includes GEPA) ✅ EXISTS
│   └── evaluate/
│       └── mod.rs               # FeedbackEvaluator trait ✅ EXISTS
├── examples/
│   ├── 12-optimize-bootstrap.rs # Reference pattern ✅ EXISTS
│   └── 13-optimize-gepa.rs      # TO BE CREATED ❌
└── tests/
    ├── test_gepa.rs             # Unit tests ✅ EXISTS
    ├── test_pareto.rs           # Unit tests ✅ EXISTS
    ├── bootstrap_optimizer_test.rs # Reference pattern ✅ EXISTS
    └── gepa_integration_test.rs # TO BE CREATED ❌

CHANGELOG.md                     # TO BE UPDATED ❌
```

**Structure Decision**: Following existing DSPy-rs patterns - examples in `crates/dspy-rs/examples/`, tests in `crates/dspy-rs/tests/`, no new source files needed (implementation complete).

## Complexity Tracking

> **No violations - this is a completion task for existing code**

This task adds examples and tests following established patterns. No new complexity introduced.

---

## Phase 0: Research (Existing Code Analysis)

**Objective**: Document existing GEPA implementation to guide example and test creation

### Research Tasks

1. **Analyze existing GEPA implementation**:
   - Read `gepa.rs:1-534` - understand compile_with_feedback flow
   - Read `pareto.rs:1-275` - understand frontier management
   - Identify key configuration parameters and their defaults

2. **Study reference implementation (BootstrapFewShot)**:
   - Analyze `examples/12-optimize-bootstrap.rs` structure
   - Identify FeedbackEvaluator implementation pattern
   - Note progress display and result reporting patterns

3. **Document FeedbackEvaluator requirements**:
   - Understand difference from standard Evaluator trait
   - Document FeedbackMetric structure (score + feedback text)
   - Identify how feedback is used in LLM reflection

4. **Identify testable scenarios**:
   - Budget constraints (max_rollouts, max_lm_calls)
   - Evolution convergence (improving scores over iterations)
   - Pareto frontier diversity (multiple non-dominated candidates)
   - Dual-model setup (separate prompt_model for meta-prompting)

**Output**: `research.md` with existing implementation analysis and example/test requirements

---

## Phase 1: Design (Data Model & Contracts)

**Prerequisites**: `research.md` complete

### 1. Data Model Documentation (`data-model.md`)

Document existing entities (not creating new ones):

- **GEPACandidate**: Candidate program in evolution
  - Fields: id, instruction, module_name, example_scores, parent_id, generation
  - Methods: from_predictor, average_score, mutate

- **ParetoFrontier**: Non-dominated candidate management
  - Fields: candidates, example_to_best, candidate_to_examples
  - Methods: add_candidate, prune_dominated, sample_proportional_to_coverage, best_by_average

- **GEPAResult**: Optimization results
  - Fields: best_candidate, all_candidates, total_rollouts, total_lm_calls, evolution_history, frontier_history

- **ParetoStatistics**: Frontier metrics
  - Fields: num_candidates, num_examples_covered, avg_coverage, max_coverage, min_coverage

### 2. API Contracts (`contracts/gepa-api.md`)

Document public API signatures:

```rust
// GEPA Builder
GEPA::builder()
    .num_iterations(20)           // Default: 20
    .minibatch_size(25)           // Default: 25
    .num_trials(10)               // Default: 10
    .temperature(1.0)             // Default: 1.0
    .track_stats(true)            // Default: true
    .max_rollouts(Option<usize>)  // Optional budget limit
    .max_lm_calls(Option<usize>)  // Optional budget limit
    .prompt_model(Option<LM>)     // Optional separate LM for meta-prompting
    .valset(Option<Vec<Example>>) // Optional validation set
    .build()

// Compilation (requires FeedbackEvaluator)
async fn compile_with_feedback<M>(
    &self,
    module: &mut M,
    trainset: Vec<Example>
) -> Result<GEPAResult>
where
    M: Module + Optimizable + FeedbackEvaluator
```

### 3. Quickstart Guide (`quickstart.md`)

Step-by-step guide:
1. Implement FeedbackEvaluator for your module
2. Configure GEPA optimizer
3. Run optimization
4. Access results and evolution history

### 4. Agent Context Update

Run: `.specify/scripts/bash/update-agent-context.sh claude`

This will update CLAUDE.md with:
- GEPA optimizer availability
- FeedbackEvaluator requirement
- Example usage patterns
- Link to documentation

**Outputs**:
- `data-model.md` - Existing entity documentation
- `contracts/gepa-api.md` - Public API reference
- `quickstart.md` - Usage guide
- Updated `CLAUDE.md` or agent-specific context

---

## Phase 2: Implementation Tasks

**Prerequisites**: Phase 0 and Phase 1 complete

**Note**: Phase 2 (task generation via `/speckit.tasks`) will create detailed implementation tasks for:

1. **Example Creation** (`examples/13-optimize-gepa.rs`):
   - SimpleQA module with FeedbackEvaluator
   - GEPA configuration demonstrating key parameters
   - Evolution progress display
   - Result analysis and comparison

2. **Integration Test** (`tests/gepa_integration_test.rs`):
   - Full GEPA run with real API
   - Verify evolution improves scores
   - Test budget limits
   - Verify Pareto frontier behavior

3. **Documentation**:
   - Update CHANGELOG.md with GEPA/Pareto features
   - Enhance rustdoc in gepa.rs and pareto.rs
   - Add comprehensive usage examples

4. **Validation**:
   - Run example with `cargo run --example 13-optimize-gepa`
   - Run integration test with `cargo test --test gepa_integration_test`
   - Verify all formatting and linting passes

**Task File**: Will be generated by `/speckit.tasks` command (NOT part of `/speckit.plan`)

---

## Success Metrics

**Phase 0 Complete When**:
- research.md documents all existing GEPA components
- FeedbackEvaluator requirements clearly documented
- Reference patterns from BootstrapFewShot analyzed

**Phase 1 Complete When**:
- data-model.md documents all existing entities
- contracts/gepa-api.md has complete API reference
- quickstart.md provides step-by-step usage guide
- Agent context updated with GEPA information

**Overall Feature Complete When**:
- Example runs successfully with real API ✅
- Integration test passes with score improvements ✅
- CHANGELOG.md documents GEPA features ✅
- All formatting/linting passes ✅
- Documentation enables new users to use GEPA in <10 minutes ✅

---

## Dependencies & Risks

**Dependencies**:
- Existing GEPA implementation (complete ✅)
- FeedbackEvaluator trait (exists ✅)
- BootstrapFewShot pattern as reference (exists ✅)
- OpenAI API key for testing (user must provide)

**Risks**:
- **Low Risk**: Example/test creation follows established patterns
- **Low Risk**: No new implementation needed, only documentation
- **Medium Risk**: User may not have OPENAI_API_KEY - document workaround (skip real API tests)

**Mitigation**:
- Follow BootstrapFewShot example structure exactly
- Reuse FeedbackEvaluator pattern from existing code
- Document API key requirement clearly
- Provide conditional compilation for API-dependent tests

---

## Notes

- This is **NOT a new feature implementation** - it's completion work for existing code
- All algorithms and core logic already exist and are tested (unit tests pass)
- Focus is entirely on examples, integration tests, and documentation
- Pattern to follow: BootstrapFewShot (#001-bootstrap-fewshot) which just completed this same process
- GEPA is more complex than BootstrapFewShot (requires FeedbackEvaluator, not just Evaluator)
- Example must demonstrate both basic usage and advanced features (dual-model, budget limits, statistics)
