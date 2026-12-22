# 🩹 First Errors of `semio-framework-repo-cargo-request` (tests)

Workspace `Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T05:18:12Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-cargo-generated-sources -p semio-framework-repo-cargo-base -p semio-framework-repo-cargo-capture -p semio-framework-repo-cargo-lock -p semio-framework-repo-cargo-image-shards -p semio-framework-repo-cargo-unit-hashes-headroom -p semio-framework-repo-cargo-unit-hashes-kick -p semio-framework-repo-cargo-unit-hashes -p semio-framework-repo-cargo-unit-hashes-policy -p semio-framework-repo-cargo-unit-hashes-relief -p semio-framework-repo-cargo-gc-once -p semio-framework-repo-cargo-lanes -p semio-framework-repo-cargo-broker -p semio-framework-repo-cargo-spill -p semio-framework-repo-cargo-receipts -p semio-framework-repo-command-new -p semio-framework-repo-cli-build-request -p semio-framework-repo-cargo-request -p semio-framework-repo-profile -p semio-framework-repo-build-catalogue -p semio-framework-repo-remote-cache-staleness -p semio-framework-repo-remote-cache-status -p semio-framework-repo-fleet-sealed -p semio-framework-repo-fleet-http`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/📥️request/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:106)

```text
error[E0425]: cannot find function `transaction_check` in this scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/📥️request/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:106:17
    |
106 |     let check = transaction_check(&build).unwrap();
    |                 ^^^^^^^^^^^^^^^^^ not found in this scope
    |
help: consider importing this function
    |
  1 + use crate::transaction_check;
    |
```
