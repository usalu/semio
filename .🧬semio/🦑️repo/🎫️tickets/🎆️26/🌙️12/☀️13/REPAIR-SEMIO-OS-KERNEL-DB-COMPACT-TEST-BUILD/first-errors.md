# 🩹 First Errors of `semio-os-kernel-db-compact` (tests)

Workspace `Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T06:32:04Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-kernel-db-storage-sqlite -p semio-os-kernel-db-compact -p semio-os-kernel-db-artifact-engine -p semio-os-kernel-db-artifact-history -p semio-os-kernel-db-artifact -p semio-os-kernel-db-artifact-contract -p semio-os-kernel-db-fault-testing -p semio-os-kernel-neural-engine-budgeted -p semio-os-kernel-neural-engine-registry -p semio-os-kernel-neural-engine -p semio-os-kernel-neural-engine-model -p semio-os-extension -p semio-os-semio -p semio-os-host-space -p semio-framework-artifact-space-collection -p semio-framework-artifact-space-space -p semio-os-space-testing-sqlite-preflight -p semio-os-space-testing-sqlite-oracle -p semio-os-space-testing-sqlite-native-caller -p semio-os-space-sqlite-cells -p semio-os-list-delta -p semio-os-identity -p semio-os-host-codec-abi -p semio-os`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗜️compact/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:500)

```text
error: type `CompactionRetirementReservation` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗜️compact/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:500:16
    |
500 |     assert_eq!(refusal.retirement.map(|reservation| reservation.tier), Some(2));
    |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ private type
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗜️compact/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:501)

```text
error: type `CompactionRetirementReservation` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗜️compact/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:501:16
    |
501 |     assert_eq!(second_refusal.retirement.map(|reservation| reservation.tier), Some(2));
    |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ private type
```
