# 🩹 First Errors of `semio-os-kernel-db-engine-capability-open` (tests)

Workspace `Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T06:23:14Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-kernel-dsl-derive-tests -p semio-os-dsl -p semio-os-dsl-module-tests -p semio-os-dsl-tests -p semio-os-dsl-fixture-sweep-tests -p semio-os-io -p semio-os-services -p semio-os-services-native-paths -p semio-os-services-native-io -p semio-os-services-tests -p semio-os-kernel-db-cli -p semio-os-kernel-db-conflict -p semio-os-kernel-db-engine-handle -p semio-os-kernel-db-engine-catalog-create -p semio-os-kernel-db-engine-catalog-read -p semio-os-kernel-db-engine -p semio-os-kernel-db-engine-capability-open -p semio-os-kernel-db-engine-catalog-bootstrap -p semio-os-kernel-db-engine-base -p semio-os-kernel-db-ids -p semio-os-kernel-db-cluster -p semio-os-kernel-db-policy -p semio-os-kernel-db-actor -p semio-os-kernel-db-observe`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🔭️capability-open/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:517)

```text
error: type `DatabaseCapabilityOpenAdmissionSlot` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🔭️capability-open/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:517:9
    |
517 |         admission.slots[stale.state.slot].generation = stale_generation.checked_add(1).expect("fixture generation");
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ private type
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🔭️capability-open/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:524)

```text
error: type `DatabaseCapabilityOpenAdmissionSlot` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🔭️capability-open/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:524:9
    |
524 |         admission.slots[stale.state.slot].generation = stale_generation;
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ private type
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🔭️capability-open/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:654)

```text
error: type `DatabaseCapabilityOpenAdmissionSlot` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🔭️capability-open/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:654:17
    |
654 |                 admission.slots[slot].generation = generation.checked_add(1).expect("controlled stale generation");
    |                 ^^^^^^^^^^^^^^^^^^^^^ private type
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🔭️capability-open/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:668)

```text
error: type `DatabaseCapabilityOpenAdmissionSlot` is private
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/⚙️engine/🔭️capability-open/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:668:13
    |
668 | ...       DATABASE_CAPABILITY_OPEN_ADMISSION.lock().unwrap_or_else(std::sync::PoisonError::into_inner).slots[state.slot].generation...
    |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ private type
```
