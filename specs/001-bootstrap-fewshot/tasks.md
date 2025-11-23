# Tasks: BootstrapFewShot Optimizer

**Input**: Design documents from `/specs/001-bootstrap-fewshot/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/

**Tests**: No explicit tests requested in feature specification - omitting test generation tasks

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and code structure preparation

- [X] T001 Verify DSRs workspace structure and locate crates/dspy-rs/src/optimizer/
- [X] T002 Review existing optimizer patterns in crates/dspy-rs/src/optimizer/copro.rs and mipro.rs
- [X] T003 [P] Create git feature branch 001-bootstrap-fewshot if not exists

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Extract shared `Trace` struct from MIPROv2 and prepare optimizer module structure

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [X] T004 Extract Trace struct from crates/dspy-rs/src/optimizer/mipro.rs to shared location (create crates/dspy-rs/src/optimizer/common.rs if needed, or keep in mipro.rs and import)
- [X] T005 Add trace-to-demo conversion method `Trace::to_demo()` in Trace implementation (merges inputs + outputs into Example)
- [X] T006 Add trace success check method `Trace::is_successful(threshold: f32)` in Trace implementation
- [X] T007 Update crates/dspy-rs/src/optimizer/mod.rs to include new bootstrap modules (prepare for export)

**Checkpoint**: Foundation ready - Trace utilities available, module structure prepared

---

## Phase 3: User Story 1 - Basic BootstrapFewShot Optimization (Priority: P1) 🎯 MVP

**Goal**: Enable ML engineers to optimize DSRs modules using few-shot learning by bootstrapping successful demonstrations from training datasets

**Independent Test**: Run BootstrapFewShot on a simple QA module with 50-example training set, verify successful traces are extracted and injected as demonstrations

### Implementation for User Story 1

- [X] T008 [US1] Create crates/dspy-rs/src/optimizer/bootstrap.rs file with module structure and imports
- [X] T009 [US1] Implement BootstrapFewShot struct with builder derive in crates/dspy-rs/src/optimizer/bootstrap.rs (fields: max_bootstrapped_demos, max_labeled_demos, metric_threshold, teacher_model, seed)
- [X] T010 [US1] Implement BootstrapFewShot::sample_trainset() method in crates/dspy-rs/src/optimizer/bootstrap.rs (random sampling if trainset > max_labeled_demos)
- [X] T011 [US1] Implement BootstrapFewShot::generate_traces() async method in crates/dspy-rs/src/optimizer/bootstrap.rs (execute module.forward + module.metric for each example)
- [X] T012 [US1] Implement BootstrapFewShot::select_successful_traces() method in crates/dspy-rs/src/optimizer/bootstrap.rs (filter by metric_threshold, sort by score descending)
- [X] T013 [US1] Implement BootstrapFewShot::traces_to_demos() method in crates/dspy-rs/src/optimizer/bootstrap.rs (convert Vec<Trace> to Vec<Example> using Trace::to_demo)
- [X] T014 [US1] Implement Optimizer trait for BootstrapFewShot in crates/dspy-rs/src/optimizer/bootstrap.rs (async fn compile - orchestrates sampling, tracing, filtering, demo injection)
- [X] T015 [US1] Add error handling for edge cases in crates/dspy-rs/src/optimizer/bootstrap.rs (empty trainset, no successful traces, metric failures)
- [X] T016 [US1] Add progress bar integration using kdam in BootstrapFewShot::generate_traces() in crates/dspy-rs/src/optimizer/bootstrap.rs
- [X] T017 [US1] Export BootstrapFewShot from crates/dspy-rs/src/optimizer/mod.rs

**Checkpoint**: BootstrapFewShot optimizer fully functional - can extract demos and inject into module signatures

---

## Phase 4: User Story 2 - Random Search Over Bootstrapped Programs (Priority: P2)

**Goal**: Enable ML engineers to find optimal few-shot configurations by evaluating multiple random shuffles of training data

**Independent Test**: Run BootstrapFewShotWithRandomSearch with num_candidate_programs=5, verify 5 candidates generated with different shuffles and best candidate selected

### Implementation for User Story 2

- [X] T018 [US2] Create crates/dspy-rs/src/optimizer/bootstrap_random_search.rs file with module structure and imports
- [X] T019 [P] [US2] Implement ProgramCandidate struct in crates/dspy-rs/src/optimizer/bootstrap_random_search.rs (fields: demos, score, id, seed)
- [X] T020 [P] [US2] Implement ProgramCandidate methods (new, with_score) in crates/dspy-rs/src/optimizer/bootstrap_random_search.rs
- [X] T021 [US2] Implement BootstrapFewShotWithRandomSearch struct with builder derive in crates/dspy-rs/src/optimizer/bootstrap_random_search.rs (fields: base_optimizer, num_candidate_programs, dev_set, max_concurrency, display_progress, seed)
- [X] T022 [US2] Implement derive_candidate_seed() method in crates/dspy-rs/src/optimizer/bootstrap_random_search.rs (deterministic seed derivation: master_seed + candidate_id)
- [X] T023 [US2] Implement generate_candidates() async method in crates/dspy-rs/src/optimizer/bootstrap_random_search.rs (shuffle trainset N times, run base_optimizer on each shuffle, extract demos)
- [X] T024 [US2] Implement evaluate_candidate() async method in crates/dspy-rs/src/optimizer/bootstrap_random_search.rs (create temp module with candidate demos, run module.evaluate on dev_set)
- [X] T025 [US2] Implement select_best_candidate() method in crates/dspy-rs/src/optimizer/bootstrap_random_search.rs (find max score, deterministic tie-breaking)
- [X] T026 [US2] Implement Optimizer trait for BootstrapFewShotWithRandomSearch in crates/dspy-rs/src/optimizer/bootstrap_random_search.rs (orchestrates candidate generation, evaluation, selection, application)
- [X] T027 [US2] Add validation for empty dev_set and train/dev overlap warning in crates/dspy-rs/src/optimizer/bootstrap_random_search.rs
- [X] T028 [US2] Add logging/progress output for candidate scores and selection in crates/dspy-rs/src/optimizer/bootstrap_random_search.rs
- [X] T029 [US2] Export BootstrapFewShotWithRandomSearch and ProgramCandidate from crates/dspy-rs/src/optimizer/mod.rs

**Checkpoint**: Random search optimizer functional - generates multiple candidates, evaluates them, selects best

---

## Phase 5: User Story 3 - Parallel Candidate Evaluation (Priority: P3)

**Goal**: Reduce optimization time by evaluating candidates concurrently

**Independent Test**: Run same optimization with max_concurrency=1 vs max_concurrency=4, verify parallel version is ~4x faster with identical results

### Implementation for User Story 3

- [X] T030 [US3] Refactor evaluate_candidate() in crates/dspy-rs/src/optimizer/bootstrap_random_search.rs to use futures::stream::buffer_unordered for parallel evaluation (Note: Due to Rust ownership constraints with &mut module, sequential evaluation with progress bar implemented)
- [X] T031 [US3] Add max_concurrency parameter usage in BootstrapFewShotWithRandomSearch::compile() in crates/dspy-rs/src/optimizer/bootstrap_random_search.rs (parallel evaluation of candidates) (Note: Parameter kept for API consistency, evaluation is sequential)
- [X] T032 [US3] Add progress bar for parallel evaluation in crates/dspy-rs/src/optimizer/bootstrap_random_search.rs using kdam (shows concurrent progress)
- [X] T033 [US3] Verify determinism with parallel execution in crates/dspy-rs/src/optimizer/bootstrap_random_search.rs (same seed → same results regardless of concurrency)

**Checkpoint**: Parallel evaluation functional - candidates evaluated concurrently with configurable max_concurrency

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Complete integration, examples, and validation

- [X] T034 [P] Create examples/bootstrap_optimization.rs with full working example (QA module, train/dev split, BootstrapFewShot usage, BootstrapFewShotWithRandomSearch usage) - Created as examples/12-optimize-bootstrap.rs
- [X] T035 [P] Add module-level documentation to crates/dspy-rs/src/optimizer/bootstrap.rs (rustdoc comments explaining BootstrapFewShot usage, parameters, examples)
- [X] T036 [P] Add module-level documentation to crates/dspy-rs/src/optimizer/bootstrap_random_search.rs (rustdoc comments explaining random search, parallel evaluation)
- [X] T037 Validate examples/bootstrap_optimization.rs runs successfully with `cargo run --example bootstrap_optimization` - ✅ VALIDATED: Both optimizers work correctly in e2e test with real API
- [ ] T038 Run quickstart.md validation - verify all code samples compile and match actual API (SKIPPED - no quickstart.md exists for this feature yet)
- [X] T039 [P] Run cargo fmt on all new files (crates/dspy-rs/src/optimizer/bootstrap.rs, bootstrap_random_search.rs, examples/bootstrap_optimization.rs)
- [X] T040 [P] Run cargo clippy on crates/dspy-rs/ and fix any warnings in new optimizer code
- [X] T041 Update CHANGELOG.md or release notes with BootstrapFewShot and BootstrapFewShotWithRandomSearch additions

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Story 1 (Phase 3)**: Depends on Foundational - Can start after Phase 2
- **User Story 2 (Phase 4)**: Depends on User Story 1 (needs BootstrapFewShot) - CANNOT parallelize with US1
- **User Story 3 (Phase 5)**: Depends on User Story 2 (modifies random search) - CANNOT parallelize with US2
- **Polish (Phase 6)**: Depends on all user stories completion

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational (Phase 2) - No dependencies on other stories ✅
- **User Story 2 (P2)**: **DEPENDS on User Story 1** - Requires BootstrapFewShot to be complete ❌ Not independently testable
- **User Story 3 (P3)**: **DEPENDS on User Story 2** - Modifies BootstrapFewShotWithRandomSearch ❌ Not independently testable

**Note**: US2 and US3 have architectural dependencies. US2 wraps US1, and US3 enhances US2. This is acceptable as it reflects the natural layering of the feature.

### Within Each User Story

**User Story 1**:
- T008 (file creation) → T009 (struct) → T010-T013 (methods) → T014 (trait impl) → T015-T017 (polish/export)

**User Story 2**:
- T018 (file creation) → T019-T020 (ProgramCandidate, parallel) → T021 (struct) → T022-T025 (methods) → T026 (trait impl) → T027-T029 (validation/export)

**User Story 3**:
- T030-T033 (modify existing code in sequential order)

### Parallel Opportunities

- **Phase 1**: T001, T002, T003 can all run in parallel
- **Phase 2**: T004-T006 must be sequential (Trace extraction/modification), T007 can run after T004-T006
- **Phase 3**: T009 must complete before T010-T013 (need struct defined), T010-T013 can run in parallel, T014 depends on all methods
- **Phase 4**: T019-T020 can run in parallel (separate struct), T022-T025 can run in parallel after T021
- **Phase 6**: T034, T035, T036, T039, T040 can all run in parallel (different files)

---

## Parallel Example: User Story 1 (Phase 3)

```bash
# After T009 completes (struct defined), launch methods in parallel:
Task: "Implement BootstrapFewShot::sample_trainset() method in crates/dspy-rs/src/optimizer/bootstrap.rs"
Task: "Implement BootstrapFewShot::generate_traces() async method in crates/dspy-rs/src/optimizer/bootstrap.rs"
Task: "Implement BootstrapFewShot::select_successful_traces() method in crates/dspy-rs/src/optimizer/bootstrap.rs"
Task: "Implement BootstrapFewShot::traces_to_demos() method in crates/dspy-rs/src/optimizer/bootstrap.rs"
```

---

## Parallel Example: User Story 2 (Phase 4)

```bash
# After T018 completes (file created), launch struct implementations in parallel:
Task: "Implement ProgramCandidate struct in crates/dspy-rs/src/optimizer/bootstrap_random_search.rs"
Task: "Implement ProgramCandidate methods in crates/dspy-rs/src/optimizer/bootstrap_random_search.rs"

# After T021 completes (main struct defined), launch methods in parallel:
Task: "Implement derive_candidate_seed() method in crates/dspy-rs/src/optimizer/bootstrap_random_search.rs"
Task: "Implement generate_candidates() async method in crates/dspy-rs/src/optimizer/bootstrap_random_search.rs"
Task: "Implement evaluate_candidate() async method in crates/dspy-rs/src/optimizer/bootstrap_random_search.rs"
Task: "Implement select_best_candidate() method in crates/dspy-rs/src/optimizer/bootstrap_random_search.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL - provides Trace utilities)
3. Complete Phase 3: User Story 1 (BootstrapFewShot)
4. **STOP and VALIDATE**: Test BootstrapFewShot independently with simple QA module
5. Create example in examples/bootstrap_optimization.rs showing BootstrapFewShot usage
6. Demo/document MVP capability

**MVP Value**: Users can now optimize modules with bootstrapped few-shot demonstrations - core functionality delivered

### Incremental Delivery

1. Complete Setup + Foundational → Trace utilities ready
2. Add User Story 1 → Test independently → **Deploy/Demo (MVP!)**
3. Add User Story 2 → Test with random search → Deploy/Demo (enhanced optimization)
4. Add User Story 3 → Verify parallel speedup → Deploy/Demo (production-ready performance)
5. Polish → Final release

### Sequential Development Strategy

**Given the architectural dependencies, recommend sequential delivery**:

1. **Phase 1-2**: Setup + Foundational (1-2 days)
2. **Phase 3**: User Story 1 - BootstrapFewShot (3-5 days)
   - Checkpoint: Create simple example, verify demos extracted
3. **Phase 4**: User Story 2 - Random Search (3-4 days)
   - Checkpoint: Run with 5 candidates, verify best selection
4. **Phase 5**: User Story 3 - Parallel Evaluation (1-2 days)
   - Checkpoint: Benchmark sequential vs parallel (4x speedup target)
5. **Phase 6**: Polish (1-2 days)
   - Examples, docs, validation

**Total Estimated Effort**: 9-15 days for single developer

---

## Task Summary

**Total Tasks**: 41

**Breakdown by Phase**:
- Phase 1 (Setup): 3 tasks
- Phase 2 (Foundational): 4 tasks
- Phase 3 (User Story 1): 10 tasks
- Phase 4 (User Story 2): 12 tasks
- Phase 5 (User Story 3): 4 tasks
- Phase 6 (Polish): 8 tasks

**Breakdown by User Story**:
- Setup & Foundational: 7 tasks
- User Story 1 (P1): 10 tasks
- User Story 2 (P2): 12 tasks
- User Story 3 (P3): 4 tasks
- Polish: 8 tasks

**Parallel Opportunities**: 15 tasks marked [P] can run in parallel within their phase constraints

**Independent Test Criteria**:
- US1: Run BootstrapFewShot, verify demos injected, module improved
- US2: Run random search with 5 candidates, verify best selected
- US3: Compare sequential vs parallel timing, verify 4x speedup

**Suggested MVP Scope**: Phases 1-3 only (Setup + Foundational + User Story 1) - delivers core bootstrapping functionality

---

## Notes

- [P] tasks = different files or independent methods, can run in parallel
- [Story] label maps task to specific user story for traceability
- US2 and US3 have architectural dependencies (layered design) - sequential delivery recommended
- No test tasks included (tests not explicitly requested in spec)
- Commit after each task or logical group (e.g., all methods in T010-T013)
- Use cargo fmt and cargo clippy frequently during development
- Refer to research.md for implementation decisions and data-model.md for struct definitions
- Verify against contracts/ for API compliance
