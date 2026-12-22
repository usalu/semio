# 🩹 First Errors of `semio-framework-process-lease-status` (tests)

Workspace `Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m07 at 2026-12-22T00:48:16Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-native-storage-metadata -p semio-framework-native-storage-extent -p semio-native-build-component-pass -p semio-framework-process-stdio -p semio-framework-physical-lock -p semio-framework-process-lease-status -p semio-framework-process-lease-transaction -p semio-framework-process-identity -p semio-framework-tool-registry -p semio-framework-process-owned-child -p semio-framework-agent-sessions -p semio-framework-agent-sessions-tests -p semio-framework-filesystem-file-claims -p semio-framework-filesystem-folder-watch -p semio-framework-watch-policy -p semio-framework-event-log -p semio-framework-store-gate -p semio-framework-toml-syntax -p semio-framework-ecma-syntax -p semio-framework-rust-syntax -p semio-framework-pixels-gif -p semio-framework-pixels-png -p semio-framework-pixels-jpeg -p semio-framework-pixels-image`

## Error 1 (🧰️framework/🔨️modules/🏃️process/🔒️leases/📋️status/🧪️tests/🦀️.rs:45)

```text
error: couldn't read `🧰️framework/🔨️modules/🏃️process/🔒️leases/📋️status/🧪️tests/🧫️fixtures/incompatible-writer.json`: No such file or directory (os error 2)
  --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/📋️status/🧪️tests/🦀️.rs:45:47
   |
45 |     let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/incompatible-writer.json")).expect("fixture");
   |                                               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
