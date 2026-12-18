# Store artifacts by SHA-256 digest

Publish immutable byte blobs with an atomic no-overwrite write, or retrieve a blob after recomputing its digest. Repeated puts return the same key.

## Input

Use `digest` with bytes on stdin, `put DIRECTORY` to store stdin, or `get DIRECTORY KEY` to retrieve verified bytes.

## Run

```sh
cargo run --locked -- digest < examples/input.txt
```

Expected stdout:

```text
ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

Run the tests with `cargo test --locked`.

## Current scope

The cache stores artifacts by content. Build graph invalidation, garbage collection and shared cache coordination are future work.

## Input limits

File inputs must be regular files and are limited to 16 MiB per file. Standard input is limited to 16 MiB.

## AI implementation handoff (proposed, not verified)

### Architectural purpose

Own content-addressed immutable artifact storage; integration qualification remains in atto-integration.rs and compiler invalidation in atto-index.rs.

### Module boundaries

Current inspected entry point: `src/main.rs`, with `input` module and unit tests. `Cargo.toml` defines the package. Preserve existing examples and CLI behavior. Proposed files (create only after inspecting current tree): digest.rs: SHA-256 keys; store.rs: local publication/retrieval; manifest.rs: proposed provenance; gc.rs: proposed lease-aware retention; tests/: crash/concurrency/corruption cases.

### Dependencies and integration contracts

atto-index.rs provides dependency fingerprints; atto-integration.rs supplies tree/toolchain/environment identities; keep digest identity separate from qualification identity. Pin schema versions and source revisions; reject missing or incompatible inputs rather than silently translating semantics. Backend support must be recorded per target, not inferred from a host-only test.

### Implementation phases

- [ ] Preserve bounded CLI behavior and split storage from interface.
- [ ] Document trusted root and harden path/race/crash handling.
- [ ] Add versioned provenance and domain-separated build keys.
- [ ] Add pin/lease and safe GC with concurrent readers.
- [ ] Qualify optional remote CAS with authorization, integrity and replay controls.

### Acceptance and verification

Identical bytes yield the same digest; bad keys, oversized files, symlinks and corruption fail closed. Model put/get/pin/GC interleavings and prove live pins prevent eviction within stated bounds; inject crashes before/after publication. Never trust a digest alone as permission or a CI receipt.

Run `cargo fmt --check`, `cargo test --locked`, and `cargo clippy --locked --all-targets -- -D warnings` where supported; execute documented examples and assert stdout, stderr and exit status. Record toolchain, exact head/tree SHA, commands, actual steps, results, fixture counts and negative controls. These commands are proposed gates, not an executed receipt. Distinguish bounded models, solver proofs, unit tests and actual generated guest execution.

### Agent instructions

Read [organization AGENTS.md](https://github.com/atto-lang/.github/blob/main/AGENTS.md) and local instructions first. Inspect main, existing PRs, issues and relevant legacy work. Update existing candidates rather than duplicate changes; resolve conflicts semantically and requalify changed trees. Start each implementation slice with a failing regression and a scoped draft PR. Use [atto-spec](https://github.com/atto-lang/atto-spec), [compiler parity](https://github.com/atto-lang/atto-compilers-parity-testing) and [platform conformance](https://github.com/atto-lang/atto-platform-conformance) contracts; distinguish Java, Rust, LLVM, .NET, Cranelift, Wasm, JS, Forge and Wasmtime support where applicable. Zero-step CI is NOT_EXECUTED. Alternate private CI requires independently approved exact source/destination transfer, verified tree identity and no cross-org credentials. Preserve all review gates. At handoff record status, blockers and the next smallest testable slice.

<!-- atto-cli-bootstrap:begin -->

## AttoLang CLI component

AttoLang content-addressed build cache CLI.

### Responsibilities

Artifact identity, cache invalidation and dependency fingerprints.

### Command-line interface

Target launcher interface:

```bash
atto cache --help
```

Command availability depends on implementation,
launcher registration and release qualification.

### Architecture requirements

- All user-facing executables must be written in Rust.
- Use flags-2-env for command-line argument parsing.
- Maintain a versioned .cli-flags.toml.
- Use atto-cli-core.rs for shared CLI infrastructure.
- Support independent installation and versioning.
- Support delegation from the canonical atto launcher.
- Preserve argument ordering, boundaries and exit codes.
- Do not require Python for CLI execution.
- Preserve explicit error handling.
- Reject unsupported operations instead of silently succeeding.

### Installation and distribution

Qualified components should support:

- Atto managed component catalogs.
- Versioned HTTPS release archives.
- Homebrew, where an approved package exists.
- Local Rust source builds.

Installation instructions must distinguish available
release channels from planned distribution methods.

### Testing and conformance

Maintain appropriate:

- Rust unit tests.
- Integration tests.
- CLI argument parsing tests.
- Positive and negative acceptance tests.
- Property-based tests.
- Direct executable conformance tests.
- Launcher-mediated conformance tests.
- Cross-backend equivalence tests.
- Formal models and verification where applicable.

Tests must distinguish:

- PASSED
- FAILED
- UNSUPPORTED
- NOT_EXECUTED
- INCONCLUSIVE

A source-only check, skipped test or zero-step CI
workflow does not establish executable conformance.

### Repository metadata

| Property | Desired value |
| --- | --- |
| Repository | atto-lang/atto-cache.rs |
| Language | Rust |
| Category | build-cache |
| Homepage | https://atto-lang.github.io |
| Topics | atto-lang, rust, cli, developer-tools, build-cache |

### Related repositories

- [AttoLang](https://github.com/atto-lang)
- [atto-cli](https://github.com/atto-lang/atto-cli)
- [atto-cli-core.rs](https://github.com/atto-lang/atto-cli-core.rs)
- [atto-spec](https://github.com/atto-lang/atto-spec)
- [atto-cli-spec.md](https://github.com/atto-lang/atto-cli-spec.md)
- [atto-cli-conformance](https://github.com/atto-lang/atto-cli-conformance)
- [atto-platform-conformance](https://github.com/atto-lang/atto-platform-conformance)
- [atto-tooling-conformance](https://github.com/atto-lang/atto-tooling-conformance)
- [atto-formal-verification](https://github.com/atto-lang/atto-formal-verification)
- [flags-2-env](https://github.com/flags-2-env/flags-2-env)

### Implementation status

Consult the repository implementation, exact-commit
test evidence and qualified release catalog.

This documentation does not independently establish
feature availability or backend parity.

<!-- atto-cli-bootstrap:end -->
