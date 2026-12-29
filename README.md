# AttoAssembly Rust Reference Toolchain

The Rust reference implementation of the AttoAssembly instruction
set, binary format and module toolchain.

## Responsibilities

- Typed instruction representations.
- Module representations.
- Binary encoding and decoding.
- Text-format parsing and serialization.
- Canonical binary generation.
- Version and feature negotiation.
- Import and export resolution.
- Static and dynamic linking support.
- Relocation processing.
- Ownership and effect metadata.
- Integration with independent validators.
- Integration with native AOT backends.

## Proposed workspace

- crates/atto-assembly-types
- crates/atto-assembly-binary
- crates/atto-assembly-text
- crates/atto-assembly-linker
- crates/atto-assembly-metadata
- crates/atto-assembly-api

## Engineering policies

- Rust-first implementation.
- No Python implementation code.
- No interpreter or bytecode execution loop.
- No tracing garbage collection.
- Untrusted input must be handled safely.
- Malformed modules must fail closed.
- Resource consumption must be bounded.
- Unsafe Rust requires documented safety invariants.
- Binary parsing must be fuzz tested.

## Dependencies

- https://github.com/atto-lang/atto-assembly
- https://github.com/atto-lang/atto-assembly-validator.rs
- https://github.com/atto-lang/atto-assembly-conformance

## Status

Initial implementation planned.
