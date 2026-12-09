# 🩹 First Errors of `semio-os-run` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:14:53Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-flow-host -p semio-os-flow-host-core -p semio-os-flow-operators -p semio-framework-artifact-flow-flow-mutation-laws -p semio-framework-artifact-flow-flow -p semio-framework-artifact-flow-flow-snapshot-laws -p semio-framework-artifact-flow-flow-model -p semio-framework-artifact-flow-flow-copy -p semio-framework-artifact-flow-flow-document -p semio-os-flow-component -p semio-os-flow-extensions-laws -p semio-os-flow-extensions -p semio-os-vcs-history-page-stack -p semio-os-vcs -p semio-os-vcs-owned-apply -p semio-os-vcs-entity-identity -p semio-os-vcs-tests -p semio-os-pack-tools -p semio-os-pack -p semio-os-run -p semio-os-store-retirement -p semio-os-store-engine-checkpoint-graph -p semio-os-store-engine-branch -p semio-os-store-engine-live`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏃️run/📦️packages/🦀️rust/../../👁️watch/🦀️.rs:253)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏃️run/📦️packages/🦀️rust/../../👁️watch/🦀️.rs:253:8
    |
253 |     Ok(parsed.snapshot)
    |     -- ^^^^^^^^^^^^^^^ expected `WorkflowSnapshot`, found `Arc<WorkflowSnapshot>`
    |     |
    |     arguments to this enum variant are incorrect
    |
    = note: expected struct `WorkflowSnapshot`
               found struct `SharedAllocation<WorkflowSnapshot>`
help: the type constructed contains `SharedAllocation<WorkflowSnapshot>` due to the type of the argument passed
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏃️run/📦️packages/🦀️rust/../../👁️watch/🦀️.rs:253:5
    |
253 |     Ok(parsed.snapshot)
    |     ^^^---------------^
    |        |
    |        this argument influences the type of `Ok`
note: tuple variant defined here
   --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/result.rs:561:5
    |
561 |     Ok(#[stable(feature = "rust1", since = "1.0.0")] T),
    |     ^^
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏃️run/📦️packages/🦀️rust/../../👁️watch/🦀️.rs:253)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏃️run/📦️packages/🦀️rust/../../👁️watch/🦀️.rs:253:8
    |
253 |     Ok(parsed.snapshot)
    |     -- ^^^^^^^^^^^^^^^ expected `WorkflowSnapshot`, found `Arc<WorkflowSnapshot>`
    |     |
    |     arguments to this enum variant are incorrect
    |
    = note: expected struct `WorkflowSnapshot`
               found struct `SharedAllocation<WorkflowSnapshot>`
help: the type constructed contains `SharedAllocation<WorkflowSnapshot>` due to the type of the argument passed
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏃️run/📦️packages/🦀️rust/../../👁️watch/🦀️.rs:253:5
    |
253 |     Ok(parsed.snapshot)
    |     ^^^---------------^
    |        |
    |        this argument influences the type of `Ok`
note: tuple variant defined here
   --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/result.rs:561:5
    |
561 |     Ok(#[stable(feature = "rust1", since = "1.0.0")] T),
    |     ^^
```
