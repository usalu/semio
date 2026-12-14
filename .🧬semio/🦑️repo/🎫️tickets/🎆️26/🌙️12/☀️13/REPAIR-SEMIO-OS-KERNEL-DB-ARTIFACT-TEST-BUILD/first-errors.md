# 🩹 First Errors of `semio-os-kernel-db-artifact` (tests)

Workspace `Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T06:32:05Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-kernel-db-storage-sqlite -p semio-os-kernel-db-compact -p semio-os-kernel-db-artifact-engine -p semio-os-kernel-db-artifact-history -p semio-os-kernel-db-artifact -p semio-os-kernel-db-artifact-contract -p semio-os-kernel-db-fault-testing -p semio-os-kernel-neural-engine-budgeted -p semio-os-kernel-neural-engine-registry -p semio-os-kernel-neural-engine -p semio-os-kernel-neural-engine-model -p semio-os-extension -p semio-os-semio -p semio-os-host-space -p semio-framework-artifact-space-collection -p semio-framework-artifact-space-space -p semio-os-space-testing-sqlite-preflight -p semio-os-space-testing-sqlite-oracle -p semio-os-space-testing-sqlite-native-caller -p semio-os-space-sqlite-cells -p semio-os-list-delta -p semio-os-identity -p semio-os-host-codec-abi -p semio-os`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🗝️hash-projection-and-recovery-fixtures/🦀️.rs:120)

```text
error[E0407]: method `absorb` is not a member of trait `protocol::ColdDiffAlgebra`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🗝️hash-projection-and-recovery-fixtures/🦀️.rs:120:5
    |
120 | /     fn absorb(&mut self, other: HashDiff) {
121 | |         if other.hash.is_some() {
122 | |             self.hash = other.hash;
123 | |         }
124 | |     }
    | |_____^ not a member of trait `protocol::ColdDiffAlgebra`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🗝️hash-projection-and-recovery-fixtures/🦀️.rs:302)

```text
error[E0433]: cannot find `SnapshotRetirementStep` in `store`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🗝️hash-projection-and-recovery-fixtures/🦀️.rs:302:30
    |
302 |             return Ok(store::SnapshotRetirementStep::Pending { released_items: 0, released_bytes: 0 });
    |                              ^^^^^^^^^^^^^^^^^^^^^^ could not find `SnapshotRetirementStep` in `store`
    |
help: a trait with a similar name exists
    |
302 -             return Ok(store::SnapshotRetirementStep::Pending { released_items: 0, released_bytes: 0 });
302 +             return Ok(store::SnapshotRetirementFactory::Pending { released_items: 0, released_bytes: 0 });
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🗝️hash-projection-and-recovery-fixtures/🦀️.rs:305)

```text
error[E0433]: cannot find `SnapshotRetirementStep` in `store`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🗝️hash-projection-and-recovery-fixtures/🦀️.rs:305:30
    |
305 |             return Ok(store::SnapshotRetirementStep::Pending { released_items: 1, released_bytes: 0 });
    |                              ^^^^^^^^^^^^^^^^^^^^^^ could not find `SnapshotRetirementStep` in `store`
    |
help: a trait with a similar name exists
    |
305 -             return Ok(store::SnapshotRetirementStep::Pending { released_items: 1, released_bytes: 0 });
305 +             return Ok(store::SnapshotRetirementFactory::Pending { released_items: 1, released_bytes: 0 });
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🗝️hash-projection-and-recovery-fixtures/🦀️.rs:307)

```text
error[E0433]: cannot find `SnapshotRetirementStep` in `store`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🗝️hash-projection-and-recovery-fixtures/🦀️.rs:307:19
    |
307 |         Ok(store::SnapshotRetirementStep::Complete)
    |                   ^^^^^^^^^^^^^^^^^^^^^^ could not find `SnapshotRetirementStep` in `store`
    |
help: a trait with a similar name exists
    |
307 -         Ok(store::SnapshotRetirementStep::Complete)
307 +         Ok(store::SnapshotRetirementFactory::Complete)
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🗝️hash-projection-and-recovery-fixtures/🦀️.rs:330)

```text
error[E0433]: cannot find `SnapshotRetirementStep` in `store`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🗝️hash-projection-and-recovery-fixtures/🦀️.rs:330:30
    |
330 |             return Ok(store::SnapshotRetirementStep::Pending { released_items: 0, released_bytes: 0 });
    |                              ^^^^^^^^^^^^^^^^^^^^^^ could not find `SnapshotRetirementStep` in `store`
    |
help: a trait with a similar name exists
    |
330 -             return Ok(store::SnapshotRetirementStep::Pending { released_items: 0, released_bytes: 0 });
330 +             return Ok(store::SnapshotRetirementFactory::Pending { released_items: 0, released_bytes: 0 });
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🗝️hash-projection-and-recovery-fixtures/🦀️.rs:333)

```text
error[E0433]: cannot find `SnapshotRetirementStep` in `store`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🗝️hash-projection-and-recovery-fixtures/🦀️.rs:333:30
    |
333 |             return Ok(store::SnapshotRetirementStep::Pending { released_items: 1, released_bytes: 0 });
    |                              ^^^^^^^^^^^^^^^^^^^^^^ could not find `SnapshotRetirementStep` in `store`
    |
help: a trait with a similar name exists
    |
333 -             return Ok(store::SnapshotRetirementStep::Pending { released_items: 1, released_bytes: 0 });
333 +             return Ok(store::SnapshotRetirementFactory::Pending { released_items: 1, released_bytes: 0 });
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🗝️hash-projection-and-recovery-fixtures/🦀️.rs:335)

```text
error[E0433]: cannot find `SnapshotRetirementStep` in `store`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🗝️hash-projection-and-recovery-fixtures/🦀️.rs:335:19
    |
335 |         Ok(store::SnapshotRetirementStep::Complete)
    |                   ^^^^^^^^^^^^^^^^^^^^^^ could not find `SnapshotRetirementStep` in `store`
    |
help: a trait with a similar name exists
    |
335 -         Ok(store::SnapshotRetirementStep::Complete)
335 +         Ok(store::SnapshotRetirementFactory::Complete)
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🗝️hash-projection-and-recovery-fixtures/🦀️.rs:300)

```text
error[E0425]: cannot find type `SnapshotRetirementStep` in crate `store`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🗝️hash-projection-and-recovery-fixtures/🦀️.rs:300:92
    |
300 |     fn close_step(&mut self, maximum_items: usize, _maximum_bytes: usize) -> Result<store::SnapshotRetirementStep, semio_framework_...
    |                                                                                            ^^^^^^^^^^^^^^^^^^^^^^
    |
   ::: 🧰️framework/🔨️modules/🌱️value/♻️retirement/🏭️factory/📦️packages/🦀️rust/../../🦀️.rs:305:1
    |
305 | pub trait SnapshotRetirementFactory<P:Send+Sync+'static>:FactoryRetirement+Send+Sync{
    | ------------------------------------------------------------------------------------ similarly named trait `SnapshotRetirementFactory` defined here
    |
help: a trait with a similar name exists
    |
300 -     fn close_step(&mut self, maximum_items: usize, _maximum_bytes: usize) -> Result<store::SnapshotRetirementStep, semio_framework_value::ValueError> {
300 +     fn close_step(&mut self, maximum_items: usize, _maximum_bytes: usize) -> Result<store::SnapshotRetirementFactory, semio_framework_value::ValueError> {
    |
```
