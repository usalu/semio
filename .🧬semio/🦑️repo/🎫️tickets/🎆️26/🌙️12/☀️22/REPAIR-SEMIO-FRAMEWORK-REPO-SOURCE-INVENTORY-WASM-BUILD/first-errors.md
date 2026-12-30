# 🩹 First Errors of `semio-framework-repo-source-inventory` (wasm)

Workspace `Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:12:04Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --lib --target wasm32-wasip2 --message-format=json --jobs 4 -p semio-framework-repo-cache-custody -p semio-framework-repo-dependency-ownership -p semio-framework-repo-command-schema -p semio-framework-repo-cargo-jobserver -p semio-framework-repo-cargo-generated-sources -p semio-framework-repo-cargo-image-shards -p semio-framework-repo-cargo-unit-hashes-kick -p semio-framework-repo-cargo-unit-hashes -p semio-framework-repo-cargo-gc-once -p semio-framework-repo-cargo-lanes -p semio-framework-repo-cargo-broker -p semio-framework-repo-cli-build-request -p semio-framework-repo-remote-cache-staleness -p semio-framework-repo-fleet-sealed -p semio-framework-repo-fleet-tls -p semio-framework-repo-disk-admission -p semio-framework-repo-build-reporting -p semio-framework-repo-source-materialization -p semio-framework-repo-command-build -p semio-framework-repo-source-inventory -p semio-framework-repo-test-file-plan -p semio-framework-repo-typecheck-command -p semio-framework-repo-typecheck-observations -p semio-framework-repo-cli-graph-reset`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/📋️inventory/📦️packages/🦀️rust/../../🦀️.rs:209)

```text
error[E0425]: cannot find function `identity` in this scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/📋️inventory/📦️packages/🦀️rust/../../🦀️.rs:209:41
    |
209 |                 let Some(observation) = identity(&physical, &stat) else { return Err(75); };
    |                                         ^^^^^^^^ not found in this scope
    |
note: found an item that was configured out
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/📋️inventory/📦️packages/🦀️rust/../../🦀️.rs:239:4
    |
238 | #[cfg(unix)]
    |       ---- the item is gated here
239 | fn identity(_: &Path, metadata: &Metadata) -> Option<Identity> {
    |    ^^^^^^^^
note: found an item that was configured out
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/📋️inventory/📦️packages/🦀️rust/../../🦀️.rs:245:4
    |
244 | #[cfg(windows)]
    |       ------- the item is gated here
245 | fn identity(path: &Path, _: &Metadata) -> Option<Identity> {
    |    ^^^^^^^^
help: consider importing this function
    |
  5 + use std::convert::identity;
    |
```
