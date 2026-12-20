# RustForge 0.1.0 architecture

The initial workspace separates the CLI from the analysis library. Clang emits JSON ASTs, which are reduced to a preliminary symbol inventory. Compilation databases can be parsed but are not yet replayed. Pointer and virtual method counts are preliminary indicators, not a validated complexity score.

Planned: translation-unit-aware symbol IDs, include and call graphs, typed IR, safe Rust generation for supported constructs, C2Rust adapter, and behavioral validation. Unsupported constructs must be reported rather than silently translated.
