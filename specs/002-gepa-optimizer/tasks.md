# Tasks: GEPA Optimizer Documentation & Examples

**Input**: Design documents from `/specs/002-gepa-optimizer/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Integration tests explicitly requested in feature specification

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and validation of existing code

- [ ] T001 Verify DSRs workspace structure and locate crates/dspy-rs/src/optimizer/
- [ ] T002 Review existing GEPA implementation in crates/dspy-rs/src/optimizer/gepa.rs and pareto.rs
- [ ] T003 Review BootstrapFewShot reference pattern in crates/dspy-rs/examples/12-optimize-bootstrap.rs
- [ ] T004 [P] Verify existing unit tests pass with `cargo test --lib test_gepa test_pareto`
- [ ] T005 [P] Verify git feature branch 002-gepa-optimizer exists and is current

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Ensure FeedbackEvaluator trait is understood and reference patterns are clear

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [ ] T006 Read and understand FeedbackEvaluator trait in crates/dspy-rs/src/evaluate/mod.rs
- [ ] T007 Study feedback_metric() implementation pattern from existing code examples
- [ ] T008 Review GEPAResult structure in crates/dspy-rs/src/optimizer/gepa.rs:86-111
- [ ] T009 Study evolution tracking pattern from research.md testable scenarios

**Checkpoint**: Foundation ready - FeedbackEvaluator understood, GEPAResult structure clear, reference patterns identified

---

## Phase 3: User Story 1 - Basic GEPA Optimization (Priority: P1) 🎯 MVP

**Goal**: Enable ML engineers to use GEPA optimizer with comprehensive end-to-end example and integration test

**Independent Test**: Run example with `cargo run --example 13-optimize-gepa`, verify evolution produces improving scores and best instruction is applied. Run integration test with `cargo test --test gepa_integration_test -- --ignored` (requires API key), verify GEPA completes successfully.

### Implementation for User Story 1

- [ ] T010 [US1] Create crates/dspy-rs/examples/13-optimize-gepa.rs file with imports and module structure
- [ ] T011 [US1] Define SimpleQA signature with #[Signature] macro in examples/13-optimize-gepa.rs (input: question, output: answer)
- [ ] T012 [US1] Implement SimpleQAModule struct with #[derive(Builder, Optimizable)] in examples/13-optimize-gepa.rs
- [ ] T013 [US1] Implement Module trait for SimpleQAModule in examples/13-optimize-gepa.rs (forward method)
- [ ] T014 [US1] Implement FeedbackEvaluator trait for SimpleQAModule in examples/13-optimize-gepa.rs (feedback_metric returning FeedbackMetric with score + textual feedback)
- [ ] T015 [US1] Create create_sample_data() function in examples/13-optimize-gepa.rs (8-10 QA examples using example! macro)
- [ ] T016 [US1] Implement main() function in examples/13-optimize-gepa.rs: configure LM, split data, create module
- [ ] T017 [US1] Add basic GEPA optimization example in examples/13-optimize-gepa.rs main() (num_iterations=5, minibatch_size=3, track_stats=true)
- [ ] T018 [US1] Add progress display in examples/13-optimize-gepa.rs: print config, before/after comparison, evolution history
- [ ] T019 [US1] Add GEPAResult analysis in examples/13-optimize-gepa.rs: best_candidate, total_rollouts, total_lm_calls, evolution_history
- [ ] T020 [US1] Test example runs successfully with `cargo run --example 13-optimize-gepa` (requires OPENAI_API_KEY)
- [ ] T021 [US1] Create crates/dspy-rs/tests/gepa_integration_test.rs file with test module structure
- [ ] T022 [US1] Define test module and SimpleQA signature in gepa_integration_test.rs (reuse from example pattern)
- [ ] T023 [US1] Implement SimpleQAModule with FeedbackEvaluator in gepa_integration_test.rs
- [ ] T024 [US1] Create create_test_data() function in gepa_integration_test.rs (5-6 simple QA examples for fast test)
- [ ] T025 [US1] Implement test_gepa_basic_evolution() in gepa_integration_test.rs: configure LM, run GEPA with 3 iterations, verify evolution_history exists
- [ ] T026 [US1] Add assertions in test_gepa_basic_evolution(): verify evolution_history.len() > 0, verify best_candidate exists
- [ ] T027 [US1] Add test attribute #[ignore] to test_gepa_basic_evolution() (requires API key)
- [ ] T028 [US1] Test integration test runs with `cargo test --test gepa_integration_test -- --ignored` (requires OPENAI_API_KEY)
- [ ] T029 [US1] Update CHANGELOG.md: add GEPA Optimizer entry under [Unreleased] > Added section
- [ ] T030 [US1] Add GEPA feature description in CHANGELOG.md: LLM-driven reflection, Pareto frontier, coverage-weighted sampling
- [ ] T031 [US1] Add ParetoFrontier feature description in CHANGELOG.md: per-example dominance, statistics tracking
- [ ] T032 [US1] Add GEPA usage example code snippet in CHANGELOG.md (basic usage with builder pattern)
- [ ] T033 [US1] Add technical notes in CHANGELOG.md: FeedbackEvaluator requirement, two-stage reflection, evolution tracking
- [ ] T034 [P] [US1] Run cargo fmt on examples/13-optimize-gepa.rs and tests/gepa_integration_test.rs
- [ ] T035 [P] [US1] Run cargo clippy on examples and tests, fix any warnings
- [ ] T036 [US1] Verify example compiles and runs: `cargo build --example 13-optimize-gepa && cargo run --example 13-optimize-gepa`
- [ ] T037 [US1] Verify integration test compiles: `cargo test --test gepa_integration_test --no-run`

**Checkpoint**: Basic GEPA example and integration test complete - users can run GEPA optimization end-to-end with real API

---

## Phase 4: User Story 2 - Track Evolution Progress (Priority: P2)

**Goal**: Enable researchers to analyze optimizer behavior through detailed evolution history and Pareto frontier statistics

**Independent Test**: Run example with evolution tracking enabled, verify evolution_history and frontier_history are populated and displayed. Integration test verifies statistics are collected correctly.

### Implementation for User Story 2

- [ ] T038 [US2] Add evolution tracking section to examples/13-optimize-gepa.rs after basic example
- [ ] T039 [US2] Create second GEPA instance in examples/13-optimize-gepa.rs with track_stats=true and higher iterations (10-15)
- [ ] T040 [US2] Add evolution_history printing in examples/13-optimize-gepa.rs: loop through (generation, score) tuples
- [ ] T041 [US2] Add frontier_history printing in examples/13-optimize-gepa.rs: show num_candidates, avg_coverage per generation
- [ ] T042 [US2] Add improvement calculation in examples/13-optimize-gepa.rs: final_score - initial_score, percentage improvement
- [ ] T043 [US2] Add convergence analysis in examples/13-optimize-gepa.rs: find generation where improvement < threshold
- [ ] T044 [US2] Implement test_gepa_evolution_tracking() in gepa_integration_test.rs
- [ ] T045 [US2] Add assertions in test_gepa_evolution_tracking(): verify evolution_history length matches iterations
- [ ] T046 [US2] Add assertions in test_gepa_evolution_tracking(): verify frontier_history contains ParetoStatistics
- [ ] T047 [US2] Add assertion in test_gepa_evolution_tracking(): verify scores improve or stay same (monotonic or near-monotonic)
- [ ] T048 [US2] Add test attribute #[ignore] to test_gepa_evolution_tracking() (requires API key)
- [ ] T049 [P] [US2] Add rustdoc examples to crates/dspy-rs/src/optimizer/gepa.rs showing evolution tracking usage
- [ ] T050 [P] [US2] Add rustdoc notes to crates/dspy-rs/src/optimizer/gepa.rs about typical convergence behavior (based on research.md findings)
- [ ] T051 [P] [US2] Run cargo test --test gepa_integration_test -- --ignored test_gepa_evolution_tracking to verify

**Checkpoint**: Evolution tracking fully demonstrated and tested - users can analyze GEPA convergence patterns

---

## Phase 5: User Story 3 - Budget-Constrained Optimization (Priority: P3)

**Goal**: Enable ML engineers to limit GEPA optimization costs through budget controls

**Independent Test**: Run example with max_rollouts limit, verify optimization terminates early and GEPAResult reports actual usage within budget.

### Implementation for User Story 3

- [ ] T052 [US3] Add budget-constrained optimization section to examples/13-optimize-gepa.rs
- [ ] T053 [US3] Create GEPA instance with max_rollouts(Some(50)) in examples/13-optimize-gepa.rs
- [ ] T054 [US3] Set high num_iterations(100) to ensure budget triggers termination in examples/13-optimize-gepa.rs
- [ ] T055 [US3] Add budget verification after optimization in examples/13-optimize-gepa.rs: print total_rollouts, verify <= max_rollouts
- [ ] T056 [US3] Add budget usage analysis in examples/13-optimize-gepa.rs: percentage of budget used, iterations completed
- [ ] T057 [US3] Implement test_gepa_budget_limits() in gepa_integration_test.rs (NOTE: Only tests max_rollouts - max_lm_calls not enforced yet)
- [ ] T058 [US3] Configure GEPA with max_rollouts(Some(30)) and num_iterations(100) in test_gepa_budget_limits()
- [ ] T059 [US3] Add assertion in test_gepa_budget_limits(): verify result.total_rollouts <= 30 (max_rollouts enforced)
- [ ] T060 [US3] Add assertion in test_gepa_budget_limits(): verify result.evolution_history.len() < 100 (early termination)
- [ ] T061 [US3] Add test attribute #[ignore] to test_gepa_budget_limits() (requires API key)
- [ ] T061b [US3] Add TODO comment in test_gepa_budget_limits(): "max_lm_calls not enforced - tracked for future enhancement"
- [ ] T062 [P] [US3] Add rustdoc examples to crates/dspy-rs/src/optimizer/gepa.rs showing budget control usage
- [ ] T063 [P] [US3] Run cargo test --test gepa_integration_test -- --ignored test_gepa_budget_limits to verify

**Checkpoint**: Budget controls demonstrated and tested - users can prevent runaway optimization costs

---

## Phase 6: User Story 4 - Dual-Model Setup (Priority: P3)

**Goal**: Enable cost-efficient optimization using separate models for task vs meta-prompting

**Independent Test**: Run example with dual-model setup, verify GEPA uses separate prompt_model for reflection/mutation.

### Implementation for User Story 4

- [ ] T064 [US4] Add dual-model setup section to examples/13-optimize-gepa.rs
- [ ] T065 [US4] Configure global LM as gpt-4o in dual-model section of examples/13-optimize-gepa.rs
- [ ] T066 [US4] Create separate prompt_model as gpt-4o-mini in examples/13-optimize-gepa.rs
- [ ] T067 [US4] Create GEPA with prompt_model parameter in examples/13-optimize-gepa.rs
- [ ] T068 [US4] Add cost analysis comments in examples/13-optimize-gepa.rs explaining savings from dual-model approach
- [ ] T069 [US4] Implement test_gepa_dual_model() in gepa_integration_test.rs
- [ ] T070 [US4] Create separate LM instances (task + prompt) in test_gepa_dual_model()
- [ ] T071 [US4] Configure GEPA with prompt_model in test_gepa_dual_model()
- [ ] T072 [US4] Add assertion in test_gepa_dual_model(): verify optimization completes successfully
- [ ] T073 [US4] Add test attribute #[ignore] to test_gepa_dual_model() (requires API key)
- [ ] T074 [P] [US4] Add rustdoc examples to crates/dspy-rs/src/optimizer/gepa.rs showing dual-model configuration
- [ ] T075 [P] [US4] Run cargo test --test gepa_integration_test -- --ignored test_gepa_dual_model to verify

**Checkpoint**: Dual-model setup demonstrated and tested - users can optimize costs with cheaper meta-prompting model

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: Complete integration, documentation, and validation

- [ ] T076 [P] Add comprehensive module-level rustdoc to crates/dspy-rs/src/optimizer/gepa.rs with full usage example
- [ ] T077 [P] Add **prominent** rustdoc notes about FeedbackEvaluator requirement in crates/dspy-rs/src/optimizer/gepa.rs module-level docs (MUST appear in first paragraph with example showing difference from Evaluator trait)
- [ ] T078 [P] Add rustdoc cross-references in crates/dspy-rs/src/optimizer/gepa.rs to BootstrapFewShot, MIPROv2, COPRO
- [ ] T079 [P] Enhance rustdoc in crates/dspy-rs/src/optimizer/pareto.rs with explanation of per-example dominance
- [ ] T080 [P] Add rustdoc example to crates/dspy-rs/src/optimizer/pareto.rs showing frontier usage
- [ ] T080a Add validation in compile_with_feedback() for empty trainset: return anyhow::bail!("Training set cannot be empty") before frontier initialization
- [ ] T081 Validate all examples compile with `cargo build --examples`
- [ ] T082 Validate all tests compile with `cargo test --tests --no-run`
- [ ] T083 Run cargo fmt --check on all modified files (examples, tests, src)
- [ ] T084 Run cargo clippy --all-targets --all-features and ensure no warnings in GEPA-related code
- [ ] T085 Verify CHANGELOG.md formatting and completeness (compare with BootstrapFewShot entry)
- [ ] T086 Create summary comment in examples/13-optimize-gepa.rs header explaining all 4 usage patterns
- [ ] T087 [P] Run full test suite: `cargo test --lib test_gepa test_pareto` (unit tests)
- [ ] T088 [P] Run integration tests: `cargo test --test gepa_integration_test -- --ignored` (requires API key)
- [ ] T089 Verify example output is clear and informative (run manually and review)
- [ ] T090 Update quickstart.md if any patterns changed during implementation (verify accuracy)
- [ ] T091 Final verification: all tasks completed, all tests pass, example runs successfully

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Story 1 (Phase 3)**: Depends on Foundational - Can start after Phase 2
- **User Story 2 (Phase 4)**: Depends on User Story 1 (modifies same example/test files) - Can run after US1
- **User Story 3 (Phase 5)**: Depends on User Story 1 (adds to same files) - Can run after US1
- **User Story 4 (Phase 6)**: Depends on User Story 1 (adds to same files) - Can run after US1
- **Polish (Phase 7)**: Depends on all user stories completion

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational (Phase 2) - No dependencies on other stories ✅
- **User Story 2 (P2)**: **DEPENDS on User Story 1** - Adds to same example/test files ⚠️
- **User Story 3 (P3)**: **DEPENDS on User Story 1** - Adds to same example/test files ⚠️
- **User Story 4 (P3)**: **DEPENDS on User Story 1** - Adds to same example/test files ⚠️

**Note**: US2, US3, US4 all modify the same files (examples/13-optimize-gepa.rs and gepa_integration_test.rs) created in US1. They add different sections/tests but must be done sequentially or carefully merged.

### Recommended Execution Strategy

**Sequential Delivery** (safest for single files):
1. Complete US1 → Verify example + basic integration test work
2. Add US2 sections → Verify evolution tracking
3. Add US3 sections → Verify budget limits
4. Add US4 sections → Verify dual-model setup
5. Polish → Final cleanup and documentation

**Alternative: Parallel with Merge**:
- US1 must complete first
- US2, US3, US4 can be developed in parallel in separate branches
- Merge sequentially: US1 → US2 → US3 → US4
- Resolve conflicts in example/test files

### Within Each User Story

**User Story 1**:
- T010 (file creation) → T011-T014 (module definition) → T015-T020 (example code) → T021-T028 (integration test) → T029-T033 (CHANGELOG) → T034-T037 (validation)

**User Story 2**:
- T038-T043 (evolution tracking in example, can parallelize) → T044-T048 (integration test) → T049-T051 (rustdoc)

**User Story 3**:
- T052-T056 (budget example, can parallelize) → T057-T061 (integration test) → T062-T063 (rustdoc)

**User Story 4**:
- T064-T068 (dual-model example, can parallelize) → T069-T073 (integration test) → T074-T075 (rustdoc)

### Parallel Opportunities

- **Phase 1**: T001, T002, T003, T004, T005 can all run in parallel
- **Phase 2**: T006-T009 are sequential (reading/understanding)
- **Phase 3 (US1)**: T011-T014 (module impl) can run after T010; T021-T024 (test file setup) can run in parallel with T015-T019 (example main); T034-T035 (fmt/clippy) can run in parallel after code complete
- **Phase 4 (US2)**: T038-T043 (example sections) can run in parallel with T044-T048 (test impl); T049-T050 (rustdoc) can run in parallel
- **Phase 5 (US3)**: T052-T056 can run in parallel with T057-T061; T062 standalone
- **Phase 6 (US4)**: T064-T068 can run in parallel with T069-T073; T074 standalone
- **Phase 7**: T076-T080 (rustdoc) can all run in parallel; T087-T088 (test runs) can run in parallel

---

## Parallel Example: User Story 1 (Phase 3)

```bash
# After T010 completes (file created), can parallelize module definition:
Task: "Implement SimpleQA signature in examples/13-optimize-gepa.rs"
Task: "Implement SimpleQAModule struct in examples/13-optimize-gepa.rs"

# After module complete, parallelize example and test creation:
Task: "Implement main() function with GEPA example in examples/13-optimize-gepa.rs"
Task: "Create gepa_integration_test.rs with test structure"

# After code complete, parallelize validation:
Task: "Run cargo fmt on example and test files"
Task: "Run cargo clippy on example and test files"
```

---

## Parallel Example: User Story 2 (Phase 4)

```bash
# Can parallelize example and test work:
Task: "Add evolution tracking section to examples/13-optimize-gepa.rs"
Task: "Implement test_gepa_evolution_tracking() in gepa_integration_test.rs"

# Parallelize rustdoc updates:
Task: "Add evolution tracking rustdoc to gepa.rs"
Task: "Add convergence notes rustdoc to gepa.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup (verify existing code)
2. Complete Phase 2: Foundational (understand FeedbackEvaluator)
3. Complete Phase 3: User Story 1 (basic GEPA example + integration test + CHANGELOG)
4. **STOP and VALIDATE**: Test example runs, integration test passes, CHANGELOG is accurate
5. Demo/document MVP capability

**MVP Value**: Users can now run GEPA optimization end-to-end with comprehensive example and verified integration test - core documentation delivered

### Incremental Delivery

1. Complete Setup + Foundational → FeedbackEvaluator understood
2. Add User Story 1 → Test independently → **Deploy/Demo (MVP!)**
3. Add User Story 2 → Verify evolution tracking → Deploy/Demo (enhanced analysis)
4. Add User Story 3 → Verify budget limits → Deploy/Demo (production safety)
5. Add User Story 4 → Verify dual-model → Deploy/Demo (cost optimization)
6. Polish → Final release

### Sequential Development Strategy

**Given the shared file dependencies, recommend sequential delivery**:

1. **Phase 1-2**: Setup + Foundational (1 day)
2. **Phase 3**: User Story 1 - Basic GEPA Example + Integration Test + CHANGELOG (2-3 days)
   - Checkpoint: Example runs successfully, integration test passes with real API
3. **Phase 4**: User Story 2 - Evolution Tracking (1 day)
   - Checkpoint: Evolution history displays correctly, frontier statistics tracked
4. **Phase 5**: User Story 3 - Budget Controls (1 day)
   - Checkpoint: Budget limits work, early termination verified
5. **Phase 6**: User Story 4 - Dual-Model Setup (1 day)
   - Checkpoint: Separate models work, cost savings demonstrated
6. **Phase 7**: Polish (1 day)
   - Rustdoc, validation, final checks

**Total Estimated Effort**: 7-9 days for single developer

---

## Task Summary

**Total Tasks**: 91

**Breakdown by Phase**:
- Phase 1 (Setup): 5 tasks
- Phase 2 (Foundational): 4 tasks
- Phase 3 (User Story 1): 28 tasks
- Phase 4 (User Story 2): 14 tasks
- Phase 5 (User Story 3): 12 tasks
- Phase 6 (User Story 4): 12 tasks
- Phase 7 (Polish): 16 tasks

**Breakdown by User Story**:
- Setup & Foundational: 9 tasks
- User Story 1 (P1): 28 tasks
- User Story 2 (P2): 14 tasks
- User Story 3 (P3): 12 tasks
- User Story 4 (P3): 12 tasks
- Polish: 16 tasks

**Parallel Opportunities**: 23 tasks marked [P] can run in parallel within their phase constraints

**Independent Test Criteria**:
- US1: Run example and integration test, verify GEPA completes successfully with real API
- US2: Run evolution tracking, verify history and statistics populated
- US3: Run budget-constrained test, verify early termination and budget respected
- US4: Run dual-model test, verify separate models used

**Suggested MVP Scope**: Phases 1-3 only (Setup + Foundational + User Story 1) - delivers complete working example with integration test and CHANGELOG documentation

---

## Notes

- All tasks follow strict checklist format: `- [ ] [TaskID] [P?] [Story?] Description with file path`
- [P] tasks = different files or independent sections, can run in parallel
- [Story] label maps task to specific user story for traceability (US1, US2, US3, US4)
- US2, US3, US4 modify same files as US1 - must be sequential or carefully merged
- Integration tests marked with #[ignore] attribute (require OPENAI_API_KEY)
- Follow BootstrapFewShot pattern from examples/12-optimize-bootstrap.rs
- Refer to research.md for implementation decisions and testable scenarios
- Refer to data-model.md for entity structures
- Refer to contracts/gepa-api.md for API usage patterns
- Verify against quickstart.md for accuracy after implementation
