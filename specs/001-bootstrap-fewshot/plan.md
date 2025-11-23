# Implementation Plan: BootstrapFewShot Optimizer

**Branch**: `001-bootstrap-fewshot` | **Date**: 2025-11-23 | **Spec**: [spec.md](./spec.md)
**Input**: Feature specification from `/specs/001-bootstrap-fewshot/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Implement BootstrapFewShot and BootstrapFewShotWithRandomSearch optimizers for DSRs to enable pure Rust few-shot learning without Python dependencies. The optimizers will execute modules on training data, extract successful execution traces based on validation metrics, and inject them as demonstrations into module signatures. The random search variant will generate multiple candidate programs via shuffling and select the best performer on a dev set.

## Technical Context

**Language/Version**: Rust edition 2024 (nightly toolchain)
**Primary Dependencies**:
- tokio (async runtime)
- rayon (parallel processing)
- rand (random shuffling)
- bon (builder macros)
- serde (serialization)
- kdam (progress bars)
- Existing DSRs modules: core::Module, core::Optimizable, data::Example, data::Prediction, evaluate::Evaluator

**Storage**: N/A (in-memory optimization, serialized modules via serde)
**Testing**: cargo test with existing DSRs test infrastructure (unit + integration tests in tests/)
**Target Platform**: Linux/macOS/Windows (any platform supporting Rust nightly)
**Project Type**: Single library crate within DSRs workspace (crates/dspy-rs/src/optimizer/)
**Performance Goals**:
- Evaluate 10 candidate programs on 100-example dev set in <15 minutes
- Parallel evaluation at concurrency=4 should achieve ~4x speedup vs sequential
- NEEDS CLARIFICATION: Trace collection overhead - what is acceptable performance impact during training?

**Constraints**:
- Memory usage <2x baseline module size during optimization
- Pure Rust implementation (no Python dependencies)
- Must integrate with existing Module/Optimizable traits
- NEEDS CLARIFICATION: Maximum trace size limits for serialization?

**Scale/Scope**:
- Training sets: 50-200 examples (typical use case)
- max_bootstrapped_demos: 10-50 demonstrations per signature
- num_candidate_programs: 5-20 candidates per optimization run
- NEEDS CLARIFICATION: How to handle very large training sets (>1000 examples)?

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

**Status**: ✅ PASS (No project constitution defined)

**Analysis**: The `.specify/memory/constitution.md` file contains only a template structure with no specific principles or gates defined for this project. Once a constitution is established, this section should be re-evaluated.

**Placeholder Gates** (to be replaced when constitution is ratified):
- [ ] Test-first development followed
- [ ] Integration tests for public API contracts
- [ ] Documentation complete before implementation
- [ ] No external Python dependencies (aligned with feature spec)

## Project Structure

### Documentation (this feature)

```text
specs/[###-feature]/
├── plan.md              # This file (/speckit.plan command output)
├── research.md          # Phase 0 output (/speckit.plan command)
├── data-model.md        # Phase 1 output (/speckit.plan command)
├── quickstart.md        # Phase 1 output (/speckit.plan command)
├── contracts/           # Phase 1 output (/speckit.plan command)
└── tasks.md             # Phase 2 output (/speckit.tasks command - NOT created by /speckit.plan)
```

### Source Code (repository root)

```text
crates/dspy-rs/src/
├── optimizer/
│   ├── mod.rs                        # Re-exports + optimizer trait
│   ├── bootstrap.rs                  # NEW: BootstrapFewShot optimizer
│   ├── bootstrap_random_search.rs    # NEW: BootstrapFewShotWithRandomSearch
│   ├── copro.rs                      # Existing COPRO optimizer
│   ├── miprov2.rs                    # Existing MIPROv2 optimizer
│   ├── gepa.rs                       # Existing GEPA optimizer
│   └── pareto.rs                     # Existing Pareto optimizer
├── core/
│   ├── module.rs                     # Existing Module trait (may need trace hooks)
│   ├── signature.rs                  # Existing signature system (demo injection)
│   └── ...
├── data/
│   ├── example.rs                    # Existing Example type
│   ├── prediction.rs                 # Existing Prediction type (trace data)
│   └── ...
└── evaluate/
    └── evaluator.rs                  # Existing Evaluator trait

crates/dspy-rs/tests/
├── optimizer/
│   ├── test_bootstrap.rs             # NEW: Unit tests for BootstrapFewShot
│   └── test_bootstrap_random.rs      # NEW: Integration tests for random search
└── ...

examples/
└── bootstrap_optimization.rs         # NEW: Example usage
```

**Structure Decision**: Single library crate structure. DSRs is already a workspace with dspy-rs as the main library crate. The new optimizers will be added to the existing `optimizer/` module alongside COPRO, MIPROv2, GEPA, and Pareto. Integration with existing Module/Optimizable traits means minimal changes to core APIs.

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| [e.g., 4th project] | [current need] | [why 3 projects insufficient] |
| [e.g., Repository pattern] | [specific problem] | [why direct DB access insufficient] |
