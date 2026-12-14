# 🩹 First Errors of `semio-os-kernel-db-cli` (tests)

Workspace `Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T06:23:13Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-kernel-dsl-derive-tests -p semio-os-dsl -p semio-os-dsl-module-tests -p semio-os-dsl-tests -p semio-os-dsl-fixture-sweep-tests -p semio-os-io -p semio-os-services -p semio-os-services-native-paths -p semio-os-services-native-io -p semio-os-services-tests -p semio-os-kernel-db-cli -p semio-os-kernel-db-conflict -p semio-os-kernel-db-engine-handle -p semio-os-kernel-db-engine-catalog-create -p semio-os-kernel-db-engine-catalog-read -p semio-os-kernel-db-engine -p semio-os-kernel-db-engine-capability-open -p semio-os-kernel-db-engine-catalog-bootstrap -p semio-os-kernel-db-engine-base -p semio-os-kernel-db-ids -p semio-os-kernel-db-cluster -p semio-os-kernel-db-policy -p semio-os-kernel-db-actor -p semio-os-kernel-db-observe`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⌨️cli/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:269)

```text
error: type `MountedWalReplayCommandOwner<'_>` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⌨️cli/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:269:105
    |
269 |     let mut replay_fault: MountedWalReplayCommandClose<'static> = MountedWalReplayCommandClose { owner: None, opportunities: 7, ter...
    |                                                                                                         ^^^^ private type
```
