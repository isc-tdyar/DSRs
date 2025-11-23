# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

DSRs (DSPy Rust) is a ground-up rewrite of the DSPy framework in Rust for building Language Model-powered applications. It's a workspace with two main crates:
- `dspy-rs` (alias: `dsrs`): The main library implementing DSPy concepts in Rust
- `dsrs-macros`: Procedural macros for `#[Signature]` and `#[Optimizable]` derives

Published as `dspy-rs` on crates.io with the alias `dsrs` for convenience.

## Build Commands

```bash
# Build entire workspace
cargo build

# Build specific crate
cargo build -p dspy-rs

# Run tests (all features)
cargo test --all-features

# Run MIRI tests (requires nightly-2025-05-16)
cargo miri test --all-features

# Format check
cargo fmt --check

# Lint
cargo clippy --all-targets --all-features

# Run example
cargo run --example 01-simple
cargo run --example 04-optimize-hotpotqa  # With parquet feature
```

## Core Architecture

DSRs follows a layered architecture inspired by DSPy but redesigned for Rust's type system:

### 1. Core Layer (`crates/dspy-rs/src/core/`)
- **LM** (`lm/`): Language model client abstraction using `rig-core` for provider support
  - Supports OpenAI-compatible APIs (with `base_url` + `api_key`)
  - Local servers like vLLM/Ollama (with `base_url` only)
  - Provider-specific via model string format `"provider:model"` (openai, anthropic, gemini, etc.)
  - Uses `enum_dispatch` for zero-cost abstraction over different providers
  - Includes response caching via `foyer` and usage tracking
  - Tool calling support with automatic loop handling (max iterations configurable)

- **Signature** (`signature.rs`): Defines input/output specifications via `MetaSignature` trait
  - Implemented via `#[Signature]` derive macro from `dsrs-macros`
  - Supports chain-of-thought with `#[Signature(cot)]`
  - Manages demos (few-shot examples) and field descriptions

- **Module** (`module.rs`): Composable pipeline components
  - `Module` trait defines `forward()` for single predictions and `batch()` for concurrent processing
  - `Optimizable` trait enables prompt optimization via COPRO/MIPROv2

- **Settings** (`settings.rs`): Global configuration using thread-local storage

### 2. Data Layer (`crates/dspy-rs/src/data/`)
- **Example**: Input/output pairs with field tracking (input_keys/output_keys)
- **Prediction**: LM outputs with usage statistics
- **DataLoader**: Supports CSV and Parquet (via `hf-hub` for HuggingFace datasets)

### 3. Adapter Layer (`crates/dspy-rs/src/adapter/`)
- **ChatAdapter**: Converts signatures to chat-based prompts
- Extensible for other prompting strategies

### 4. Predictors (`crates/dspy-rs/src/predictors/`)
- **Predict**: Basic predictor wrapping a signature
- Implements both `Module` and `Predictor` traits

### 5. Evaluation (`crates/dspy-rs/src/evaluate/`)
- **Evaluator** trait for defining custom metrics
- **Feedback** system for LLM-as-judge evaluation patterns
- Built-in metrics (exact match, etc.)

### 6. Optimization (`crates/dspy-rs/src/optimizer/`)
- **COPRO**: Iterative prompt refinement via breadth-first search
- **MIPROv2**: Advanced LLM-guided prompt generation with best practices
- **GEPA**: Generalized prompt adaptation
- **Pareto**: Multi-objective optimization support

## Key Design Patterns

### Signature Definition
Use `#[Signature]` macro on structs with `#[input]` and `#[output]` fields:
```rust
#[Signature(cot)]  // Optional: enables chain-of-thought
struct MySignature {
    /// Field descriptions become part of the prompt
    #[input]
    pub question: String,

    #[output]
    pub answer: String,
}
```

### Module Implementation
Custom modules compose predictors:
```rust
#[derive(Builder)]
pub struct MyModule {
    predictor: Predict,
}

impl Module for MyModule {
    async fn forward(&self, inputs: Example) -> Result<Prediction> {
        self.predictor.forward(inputs).await
    }
}
```

### Optimizable Modules
Mark predictors with `#[parameter]` to make them optimizable:
```rust
#[derive(Optimizable)]
pub struct MyModule {
    #[parameter]  // This will be optimized
    predictor: Predict,

    // Non-parameter fields won't be optimized
    config: Config,
}
```

### LM Configuration
Three initialization patterns:
1. OpenAI-compatible with auth: `base_url` + `api_key`
2. Local server: `base_url` only (for vLLM, Ollama)
3. Provider string: `model` as `"provider:model"` (reads API keys from env)

```rust
// Pattern 1: Custom OpenAI-compatible
LM::builder()
    .base_url("https://custom.api.com".to_string())
    .api_key("key".to_string())
    .model("gpt-4".to_string())
    .build()
    .await?

// Pattern 2: Local vLLM
LM::builder()
    .base_url("http://localhost:11434".to_string())
    .model("llama3".to_string())
    .build()
    .await?

// Pattern 3: Provider via string
LM::builder()
    .model("openai:gpt-4o-mini".to_string())  // Reads OPENAI_API_KEY
    .build()
    .await?
```

## Macros

The crate provides several convenience macros in `lib.rs`:
- `example!`: Create Example instances with field type annotations
- `prediction!`: Create Prediction instances
- `field!`: Define signature fields programmatically
- `sign!`: Inline signature definition
- `hashmap!`: HashMap literal syntax (from external source, MIT licensed)

## Testing

Tests are organized by feature in `crates/dspy-rs/tests/`:
- Signature/field macro tests
- Predictor tests
- Optimizer tests (COPRO, MIPROv2, GEPA, Pareto)
- DataLoader tests
- Adapter tests

Environment variables for tests:
- `OPENAI_API_KEY`: Required for LM tests
- API keys for other providers as needed (e.g., `ANTHROPIC_API_KEY`)

## Dependencies

Key dependencies:
- `rig-core`: Multi-provider LM client abstraction
- `bon`: Builder pattern macros
- `tokio`: Async runtime
- `foyer`: Response caching
- `kdam`: Progress bars
- `parquet`/`arrow`: Dataset loading (optional feature)
- `rayon`: Parallel processing
- `indexmap`: Ordered maps for field tracking

## Edition and Toolchain

- Rust edition: `2024` (requires nightly for some features)
- MIRI tests: Use `nightly-2025-05-16` due to known issues
- CI uses `dtolnay/rust-toolchain@nightly`

## Active Technologies
- Rust edition 2024 (nightly toolchain) (001-bootstrap-fewshot)
- N/A (in-memory optimization, serialized modules via serde) (001-bootstrap-fewshot)
- Rust 2024 edition (nightly required for some features) (002-gepa-optimizer)
- N/A (in-memory optimization, results returned in GEPAResult struct) (002-gepa-optimizer)

## Recent Changes
- 001-bootstrap-fewshot: Added Rust edition 2024 (nightly toolchain)
