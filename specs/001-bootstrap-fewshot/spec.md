# Feature Specification: BootstrapFewShot Optimizer for DSRs

**Feature Branch**: `001-bootstrap-fewshot`
**Created**: 2025-11-23
**Status**: Draft
**Input**: User description: "Implement BootstrapFewShotWithRandomSearch optimizer in DSRs for pure Rust optimization without Python dependencies"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Basic BootstrapFewShot Optimization (Priority: P1)

A machine learning engineer wants to optimize their DSRs language model module using few-shot learning by bootstrapping successful demonstrations from a training dataset, without requiring Python dependencies.

**Why this priority**: This is the core functionality that BootstrapFewShotWithRandomSearch depends on. Without this base optimizer, the random search wrapper cannot function. This delivers immediate value by enabling trace-based few-shot learning.

**Independent Test**: Can be fully tested by running BootstrapFewShot on a simple signature with a training set and metric, and verifying that successful execution traces are extracted and used as demonstrations in the optimized module.

**Acceptance Scenarios**:

1. **Given** a DSRs module with a signature and a training dataset of 50 examples, **When** the engineer runs BootstrapFewShot optimization with a validation metric, **Then** the optimizer executes the module on training examples, extracts successful traces where the metric passes, and returns an optimized module with those traces as demonstrations

2. **Given** a training set where 30 out of 50 examples pass the validation metric, **When** BootstrapFewShot runs with max_bootstrapped_demos=10, **Then** the optimizer selects up to 10 successful traces and injects them as few-shot demonstrations into the module's signature

3. **Given** a module that fails on all training examples, **When** BootstrapFewShot optimization is attempted, **Then** the system handles the failure gracefully and returns an error indicating insufficient successful demonstrations

---

### User Story 2 - Random Search Over Bootstrapped Programs (Priority: P2)

A machine learning engineer wants to find the best few-shot configuration by trying multiple random shuffles of their training examples and selecting the best performing candidate.

**Why this priority**: This builds on the base BootstrapFewShot to add search capabilities, improving optimization quality through randomized exploration. It's the key differentiator of BootstrapFewShotWithRandomSearch.

**Independent Test**: Can be tested by running BootstrapFewShotWithRandomSearch with num_candidate_programs=5 on a dataset, verifying that 5 different random shuffles are tried, each producing a candidate program, and the best-scoring candidate is returned.

**Acceptance Scenarios**:

1. **Given** a training dataset of 100 examples and num_candidate_programs=10, **When** the engineer runs BootstrapFewShotWithRandomSearch, **Then** the optimizer generates 10 different random shuffles of the training data, runs BootstrapFewShot on each, evaluates all candidates on a dev set, and returns the highest-scoring program

2. **Given** a development set for evaluation and a composite validation metric, **When** multiple candidate programs are generated, **Then** each candidate is evaluated independently on the dev set and scored according to the metric

3. **Given** 10 candidate programs with varying scores (e.g., 0.65, 0.72, 0.68, 0.81, 0.75, 0.70, 0.66, 0.73, 0.69, 0.71), **When** the optimization completes, **Then** the system returns the candidate with score 0.81 as the best program

---

### User Story 3 - Parallel Candidate Evaluation (Priority: P3)

A machine learning engineer working with large datasets wants candidate program evaluation to run concurrently to reduce total optimization time.

**Why this priority**: This is a performance optimization that makes the tool practical for production use. While not essential for correctness, it significantly improves user experience with large-scale optimization.

**Independent Test**: Can be tested by running BootstrapFewShotWithRandomSearch with parallel evaluation enabled and disabled, measuring wall-clock time, and verifying that parallel execution completes faster while producing equivalent results.

**Acceptance Scenarios**:

1. **Given** num_candidate_programs=10 and a dev set with 100 examples, **When** parallel evaluation is enabled with max_concurrency=4, **Then** multiple candidate evaluations run simultaneously, utilizing available CPU cores

2. **Given** the same optimization task run sequentially vs in parallel, **When** both complete successfully, **Then** the parallel version completes in approximately 1/N the time (where N is the concurrency level) and both produce the same best candidate

---

### Edge Cases

- What happens when all training examples fail the validation metric? (No successful traces to bootstrap)
- What happens when the training set is smaller than max_labeled_demos? (Use all available examples)
- What happens when two or more candidates have identical scores? (Select first encountered or use deterministic tiebreaker)
- What happens when a candidate program fails during evaluation on the dev set? (Skip that candidate and continue with others)
- What happens when random shuffling produces duplicate orderings across candidates? (Unlikely with proper RNG, but duplicates are harmless)
- What happens when max_bootstrapped_demos exceeds the number of successful traces? (Use all successful traces available)

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST implement BootstrapFewShot base optimizer that executes a module on training examples and collects execution traces
- **FR-002**: System MUST extract successful execution traces based on a provided validation metric (examples where metric evaluates to true/passing score)
- **FR-003**: System MUST convert successful traces into demonstration format compatible with DSRs signature system
- **FR-004**: System MUST inject extracted demonstrations into the module's signature to create an optimized module
- **FR-005**: System MUST support configurable max_bootstrapped_demos parameter to limit the number of demonstrations added to a signature
- **FR-006**: System MUST support configurable max_labeled_demos parameter to limit the number of labeled training examples used
- **FR-007**: System MUST implement BootstrapFewShotWithRandomSearch wrapper that generates multiple candidate programs via random shuffling
- **FR-008**: System MUST support configurable num_candidate_programs parameter (number of random shuffle attempts)
- **FR-009**: System MUST randomly shuffle training examples using a cryptographically-sound random number generator from the `rand` crate
- **FR-010**: System MUST evaluate each candidate program on a provided development set using the validation metric
- **FR-011**: System MUST select and return the candidate program with the highest evaluation score
- **FR-012**: System MUST support parallel evaluation of candidates using rayon or tokio concurrent execution
- **FR-013**: System MUST preserve determinism when a random seed is provided
- **FR-014**: System MUST integrate with DSRs existing `Optimizable` trait and module system
- **FR-015**: System MUST handle cases where no training examples pass the validation metric by returning an appropriate error
- **FR-016**: System MUST maintain compatibility with existing DSRs signatures created via `#[Signature]` derive macro
- **FR-017**: System MUST support both sync and async execution patterns consistent with DSRs Module trait

### Key Entities

- **BootstrapFewShot Optimizer**: Base optimizer that executes a module on training data, collects successful traces, and creates an optimized module with demonstrations
- **BootstrapFewShotWithRandomSearch Optimizer**: Wrapper optimizer that runs BootstrapFewShot multiple times with different random shuffles and selects the best result
- **Execution Trace**: Record of a module's execution on a single example, including inputs, outputs, and intermediate steps
- **Demonstration**: A successful execution trace converted into few-shot example format for injection into prompts
- **Candidate Program**: A module variant generated by BootstrapFewShot with a specific set of demonstrations
- **Validation Metric**: A function that evaluates whether a module's prediction on an example is successful (returns boolean or score)
- **Training Set**: Collection of labeled examples used to bootstrap demonstrations
- **Development Set**: Collection of examples used to evaluate and compare candidate programs

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: BootstrapFewShot optimizer successfully extracts demonstrations from training sets with at least 10 successful examples and produces a working optimized module
- **SC-002**: BootstrapFewShotWithRandomSearch evaluates 10 candidate programs on a 100-example dev set and completes within 15 minutes on standard hardware
- **SC-003**: Optimized modules show measurable improvement in validation metric scores compared to zero-shot baseline (target: 15-30% improvement as stated in analysis document)
- **SC-004**: Parallel candidate evaluation with concurrency=4 completes in approximately 25% of the sequential execution time for the same task
- **SC-005**: System handles edge cases (no successful traces, empty datasets, metric failures) without crashes and provides clear error messages
- **SC-006**: Implementation integrates with existing DSRs optimizer ecosystem (COPRO, MIPROv2) with consistent API patterns
- **SC-007**: Optimized modules are serializable and can be saved/loaded for reuse without re-optimization
- **SC-008**: Random seed control produces identical optimization results across multiple runs with the same seed value
- **SC-009**: Memory usage remains within 2x the baseline module size during optimization (no memory leaks from trace collection)
- **SC-010**: Optimization completes successfully on datasets ranging from 50 to 200 examples (target range from analysis document)

## Assumptions

- DSRs already has a trace collection system or the components needed to build one (execution hooks, intermediate state capture)
- The existing `Module` trait and `Optimizable` trait provide sufficient hooks for demonstration injection
- The `rand` crate and `rayon` crate are already dependencies of DSRs (confirmed in Cargo.toml analysis)
- Metrics/evaluators in DSRs return numeric scores or boolean pass/fail that can be compared for candidate selection
- The DSRs signature system supports adding demonstrations programmatically (not just via derive macro)
- Standard Rust serialization (serde) can handle trace and demonstration structures
- The target use case is offline optimization (not online/incremental learning during inference)

## Dependencies

- Base implementation requires understanding of DSRs module system, signature system, and trace collection
- Random search wrapper depends on completed BootstrapFewShot base implementation
- Integration testing requires access to a training corpus (e.g., the 100-200 example corpus mentioned in analysis document)
- Performance validation requires baseline measurements from existing optimizers (COPRO, MIPROv2) for comparison

## Out of Scope

- GEPA optimizer implementation (explicitly excluded in analysis document as overkill for this use case)
- Online learning or incremental optimization during inference
- Multi-objective optimization (Pareto frontier) - this is handled by separate Pareto optimizer in DSRs
- Genetic algorithm-based search strategies - only random search is in scope
- LLM-based reflection or mutation of programs - this is MIPROv2/GEPA functionality
- Cross-validation or k-fold validation strategies - simple train/dev split is sufficient
- Automatic hyperparameter tuning (num_candidate_programs, max_bootstrapped_demos values are user-specified)
- Python interop or DSPy compatibility layers - pure Rust implementation only
