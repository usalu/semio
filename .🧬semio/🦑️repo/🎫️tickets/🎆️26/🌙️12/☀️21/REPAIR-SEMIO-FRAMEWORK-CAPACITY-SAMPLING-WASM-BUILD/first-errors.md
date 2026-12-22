# 🩹 First Errors of `semio-framework-capacity-sampling` (wasm)

Workspace `Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:09:49Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --lib --target wasm32-wasip2 --message-format=json --jobs 4 -p semio-framework-runtime-language -p semio-framework-capacity-ledger -p semio-framework-capacity-estimates -p semio-framework-capacity-sampling -p semio-framework-warden-pause -p semio-framework-repo-run-record -p semio-framework-checkout-snapshot-lease -p semio-framework-repo-compiler-scheduler -p semio-framework-native-storage-mount-directory -p semio-framework-native-storage-platform-contract -p semio-framework-native-image-attach -p semio-framework-native-image-shard-growth -p semio-framework-native-directory-grow -p semio-framework-native-storage-retirement-file -p semio-framework-native-storage-measurement -p semio-framework-native-storage-metadata -p semio-native-build-component-pass -p semio-framework-process-stdio -p semio-framework-physical-lock -p semio-framework-process-lease-transaction -p semio-framework-process-identity -p semio-framework-tool-registry -p semio-framework-process-owned-child -p semio-framework-agent-sessions`

## Error 1 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/📦️packages/🦀️rust/../../🦀️.rs:95)

```text
error[E0433]: cannot find module or crate `platform` in this scope
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/📦️packages/🦀️rust/../../🦀️.rs:95:15
   |
95 |     let facts=platform::facts(query,cancelled)?;
   |               ^^^^^^^^ use of unresolved module or unlinked crate `platform`
   |
   = help: if you wanted to use a crate named `platform`, use `cargo add platform` to add it to your `Cargo.toml`
```
