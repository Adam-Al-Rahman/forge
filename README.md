# Forge

A local-first coding agent harness written in Rust, powered by llama.cpp and locally hosted language models.

Status: Early development. The initial Rust project and local inference environment have been established.


## CI and Verification

Forge uses Dagger with the Dang SDK to run its development
verification pipeline in reproducible containers.

The Rust toolchain is pinned in `rust-toolchain.toml`.
The Dagger CI module is located at `.dagger/modules/forge-ci/`.

Run all verification checks:

```bash
dagger check
```

Run individual checks:

```bash
dagger check dag://forge-ci/fmt
dagger check dag://forge-ci/clippy
dagger check dag://forge-ci/test
dagger check dag://forge-ci/release
```

The pipeline verifies:

- Rust formatting.
- Clippy linting across all targets and features.
- Rust tests across all targets and features.
- Optimized release builds.
