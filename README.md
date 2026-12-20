<div align="center">

# RustForge

**From legacy C/C++ to native Rust.**

An open-source toolkit for analyzing, translating, and validating legacy game engine code.

[![CI](https://github.com/roxas458/RustForge/actions/workflows/ci.yml/badge.svg)](https://github.com/roxas458/RustForge/actions/workflows/ci.yml)
![Version](https://img.shields.io/badge/version-0.1.0--dev-orange)
![Language](https://img.shields.io/badge/language-Rust-orange)
![License](https://img.shields.io/badge/license-MIT-blue)

[Getting started](#getting-started) · [Architecture](#architecture) · [Capabilities](#capabilities) · [Roadmap](#roadmap)

</div>

---

## Overview

RustForge is a developer-oriented migration toolkit for existing C and C++ codebases, with a particular focus on game engines. It combines Clang-based analysis, intermediate representations, native Rust code generation, and differential testing.

RustForge is **not a game engine** and is not yet a general-purpose C++ transpiler. Its goal is to make incremental migration auditable, reproducible, and practical.

## Design principles

- **Native Rust:** generate readable Rust rather than relying on a permanent C++ runtime.
- **Semantic fidelity:** preserve defined source behavior wherever supported.
- **Explicit limitations:** report unsupported constructs instead of silently inventing translations.
- **Incremental migration:** translate small, independently testable components first.
- **Verification:** compare generated code with the original implementation.

## Architecture

```mermaid
flowchart TD
    A[C / C++ source] --> B[Clang AST]
    C[Compilation database] --> B
    B --> D[Analysis and dependency graph]
    B --> E[Intermediate representation]
    E --> F[Native Rust code generation]
    F --> G[Rust compiler]
    A --> H[C compiler]
    G --> I[Differential validation]
    H --> I
```

| Crate | Responsibility |
| --- | --- |
| `rustforge-core` | AST extraction, symbol analysis, compilation replay and dependency graphs |
| `rustforge-ir` | Types, records, expressions, functions and statements |
| `rustforge-codegen` | Native Rust source generation |
| `rustforge-cli` | Command-line interface and validation tools |

## Capabilities

| Feature | Development status |
| --- | --- |
| Clang JSON AST analysis | Available |
| Compilation database replay | Experimental; structured arguments only |
| Direct call graph and template discovery | Basic |
| Scalar records and fixed-size arrays | Available for supported layouts |
| Scalar function translation | Experimental |
| Initialized locals and assignments | Experimental |
| Nested blocks, comparisons, if/else, while | Experimental |
| Differential C/Rust testing | Available for selected fixtures |
| C2Rust integration | External tool wrapper |
| For loops, function calls and enums | Planned |
| Ownership and lifetime inference | Planned |
| Full C++ object model and templates | Planned |

## Getting started

### Prerequisites

- Rust stable and Cargo
- Clang available on PATH
- Git
- Optional: C2Rust for its separate C translation workflow

```sh
git clone https://github.com/roxas458/RustForge.git
cd RustForge
cargo build --workspace --release
cargo test --workspace
```

### Analyze and translate

```sh
cargo run -p rustforge-cli -- analyze examples/vector.c
cargo run -p rustforge-cli -- ir examples/vector.c
cargo run -p rustforge-cli -- generate examples/vector.c > generated.rs
cargo run -p rustforge-cli -- validate generated.rs
```

Translate supported functions:

```sh
cargo run -p rustforge-cli -- functions examples/arithmetic.c > functions.rs
cargo run -p rustforge-cli -- validate functions.rs
```

### Example

C input:

```c
unsigned int add(unsigned int a, unsigned int b) {
    return a + b;
}
```

Representative generated Rust:

```rust
pub fn r#add(mut p0: u32, mut p1: u32) -> u32 {
    return p0.wrapping_add(p1);
}
```

Unsigned arithmetic uses explicit wrapping operations to preserve modulo arithmetic.

## CLI reference

| Command | Purpose |
| --- | --- |
| `analyze FILE` | Inspect symbols and source constructs |
| `ir FILE` | Export record IR as JSON |
| `generate FILE` | Generate supported Rust records |
| `functions FILE` | Generate supported Rust functions |
| `graph FILE` | Inspect direct calls and templates |
| `database FILE` | List compilation database entries |
| `replay FILE` | Replay supported compilation arguments |
| `validate FILE` | Check generated Rust with rustc |
| `c2rust FILE` | Invoke an externally installed C2Rust |

## Validation

The CI workflow builds and tests the workspace on Windows, Linux and macOS. A Linux integration job additionally uses Clang and rustc to validate generated source and compare C and Rust execution results.

The arithmetic fixtures cover boundary values, unsigned overflow, local variables and experimental control flow. These tests are not a proof of equivalence for arbitrary programs.

## Project layout

```text
RustForge/
├── crates/
│   ├── rustforge-core/
│   ├── rustforge-ir/
│   ├── rustforge-codegen/
│   └── rustforge-cli/
├── examples/
├── tests/
├── docs/
└── .github/workflows/
```

## Roadmap

- [x] Core Clang AST analysis
- [x] Initial dependency graph and compilation replay
- [x] Record and scalar function generation
- [x] Initial differential validation
- [ ] Complete control flow and scope analysis
- [ ] Function calls, enums and mixed-type conversions
- [ ] Pointer, ownership and lifetime analysis
- [ ] Quake math subsystem integration tests
- [ ] First public alpha release
- [ ] Broader C++ game engine compatibility

## Current limitations

RustForge is under active development. Generated code must be reviewed and tested before production use. Unsupported pointers, complex layouts, implicit conversions, C++ inheritance and other advanced constructs may be rejected or require manual migration. Function translation currently targets a restricted scalar subset and assumes conventional 32-bit C int types. Signed overflow and floating-point edge cases require further validation.

Use trusted source trees and compilation databases. External tools execute locally.

## Documentation

- [Architecture](docs/architecture.md)
- [Translation pipeline](docs/translation.md)
- [CI results](https://github.com/roxas458/RustForge/actions)

## Contributing

Issues, reproducible test cases and pull requests are welcome. Keep changes focused, document unsupported behavior, and include regression tests for new translation rules.

## License

MIT. Third-party tools and source projects retain their respective licenses.

---

<div align="center">

**Analyze. Translate. Validate.**

Built for the next generation of native Rust game engine migrations.

</div>
