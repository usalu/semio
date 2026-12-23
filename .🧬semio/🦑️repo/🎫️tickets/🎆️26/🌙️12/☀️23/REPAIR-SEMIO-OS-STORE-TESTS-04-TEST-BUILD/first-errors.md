# 🩹 First Errors of `semio-os-store-tests-04` (tests)

Workspace `Cargo.toml`, revision `tree-20261223T0000`, checked on g1-server at 2026-12-23T07:52:31Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-store-tests-02 -p semio-os-store-tests-03 -p semio-os-store-tests-04 -p semio-os-store-tests-07 -p semio-os-store-tests-06 -p semio-os-store-tests-08 -p semio-os-store-tests-09 -p semio-os-store-tests-10 -p semio-os-store-tests-01 -p semio-os-store-original-batch-abort-tests -p semio-os-store-space-schema -p semio-os-store-snapshot-clone -p semio-os-store-cursor -p semio-os-store-test-support -p semio-os-store-canonical-json -p semio-os-store-operation-wire -p semio-os-store-document -p semio-os-store-child -p semio-os-store-ephemeral -p semio-os-inference -p semio-os-directory -p semio-os-directory-client -p semio-os-directory-client-tests -p semio-os-directory-binary`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌌️bin-04/🔬️unit/📮️document-codec-replay-and-projection-gate-laws/🦀️.rs:172)

```text
error: couldn't read `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌌️bin-04/🔬️unit/📮️document-codec-replay-and-projection-gate-laws/🔣️pair-progress.json`: No such file or directory (os error 2)
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🌌️bin-04/🔬️unit/📮️document-codec-replay-and-projection-gate-laws/🦀️.rs:172:55
    |
172 |     let law: serde_json::Value = serde_json::from_str(include_str!("🔣️pair-progress.json")).unwrap();
    |                                                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
