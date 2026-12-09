# 🩹 First Errors of `semio-os-kernel-db-io-driver` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T17:10:36Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-kernel-db-snapshot -p semio-os-kernel-db-projection -p semio-os-kernel-db-sync -p semio-os-kernel-db-sync-laws -p semio-os-kernel-db-query -p semio-os-kernel-db-security -p semio-os-kernel-db-state -p semio-os-kernel-db-index -p semio-os-kernel-db-preview -p semio-os-kernel-db-storage-neo4j -p semio-os-kernel-db-storage-postgres -p semio-os-kernel-db-storage-fs -p semio-os-kernel-db-io-registry -p semio-os-kernel-db-storage-log -p semio-os-kernel-db-storage -p semio-os-kernel-db-storage-memory -p semio-os-kernel-db-io-driver -p semio-os-kernel-db-io-core -p semio-os-kernel-db-io-core-laws -p semio-os-kernel-db-storage-driver-runtime -p semio-os-kernel-db-storage-sqlite -p semio-os-kernel-db-compact -p semio-os-kernel-db-artifact-engine -p semio-os-kernel-db-artifact-history`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🚦️io-driver/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🧪️law-executors-and-fault-fixtures/🦀️.rs:77)

```text
error[E0433]: cannot find module or crate `serde` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🚦️io-driver/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🧪️law-executors-and-fault-fixtures/🦀️.rs:77:10
   |
77 | #[derive(serde::Deserialize)]
   |          ^^^^^ use of unresolved module or unlinked crate `serde`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🚦️io-driver/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🧪️law-executors-and-fault-fixtures/🦀️.rs:86)

```text
error[E0433]: cannot find module or crate `serde` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🚦️io-driver/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🧪️law-executors-and-fault-fixtures/🦀️.rs:86:23
   |
86 | #[derive(Clone, Copy, serde::Deserialize)]
   |                       ^^^^^ use of unresolved module or unlinked crate `serde`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🚦️io-driver/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🧪️law-executors-and-fault-fixtures/🦀️.rs:87)

```text
error: cannot find attribute `serde` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🚦️io-driver/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🧪️law-executors-and-fault-fixtures/🦀️.rs:87:3
   |
87 | #[serde(tag = "category", rename_all = "snake_case")]
   |   ^^^^^
   |
help: `serde` is an attribute that can be used by the derive macros `Deserialize` and `Serialize`, you might be missing a `derive` attribute
   |
88 + #[derive(Deserialize, Serialize)]
89 | enum FaultCategoryFixture {
   |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🚦️io-driver/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🧪️law-executors-and-fault-fixtures/🦀️.rs:207)

```text
error[E0277]: the trait bound `PageLifecycleFixture: serde::Deserialize<'de>` is not satisfied
    --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🚦️io-driver/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🧪️law-executors-and-fault-fixtures/🦀️.rs:207:41
     |
 207 | ...ure = serde_json::from_str(fixture_text!("../../../🧪️tests/🧫️fixtures/🧬️page-lifecycle/🔣️.json")).unwrap();
     |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
     |
help: the trait `Deserialize<'_>` is not implemented for `PageLifecycleFixture`
    --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🚦️io-driver/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🧪️law-executors-and-fault-fixtures/🦀️.rs:78:1
     |
  78 | struct PageLifecycleFixture {
     | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `PageLifecycleFixture` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `Deserialize<'de>`:
               &'a Path
               &'a RawValue
               &'a [u8]
               &'a str
               ()
               (T,)
               (T0, T1)
               (T0, T1, T2)
             and 254 others
note: required by a bound in `serde_json::from_str`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.154/src/de.rs:2711:8
     |
2709 | pub fn from_str<'a, T>(s: &'a str) -> Result<T>
     |        -------- required by a bound in this function
2710 | where
2711 |     T: de::Deserialize<'a>,
     |        ^^^^^^^^^^^^^^^^^^^ required by this bound in `from_str`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/p12b60/debug/build/semio-os-kernel-db-io-driver/d7ebb7fdaf99f63e/out/db_io_driver-d7ebb7fdaf99f63e.long-type-13681267722174752506.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🚦️io-driver/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/📏️fixed-page-output-and-lease-laws/🦀️.rs:35)

```text
error[E0277]: the trait bound `PageLifecycleFixture: serde::Deserialize<'de>` is not satisfied
    --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🚦️io-driver/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/📏️fixed-page-output-and-lease-laws/🦀️.rs:35:41
     |
  35 | ...ure = serde_json::from_str(fixture_text!("../../../🧪️tests/🧫️fixtures/🧬️page-lifecycle/🔣️.json")).unwrap();
     |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
     |
help: the trait `Deserialize<'_>` is not implemented for `PageLifecycleFixture`
    --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🚦️io-driver/📦️packages/🦀️rust/../../🧪️tests/🔬️db-io-retained-fixtures/🧪️law-executors-and-fault-fixtures/🦀️.rs:78:1
     |
  78 | struct PageLifecycleFixture {
     | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `PageLifecycleFixture` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `Deserialize<'de>`:
               &'a Path
               &'a RawValue
               &'a [u8]
               &'a str
               ()
               (T,)
               (T0, T1)
               (T0, T1, T2)
             and 254 others
note: required by a bound in `serde_json::from_str`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.154/src/de.rs:2711:8
     |
2709 | pub fn from_str<'a, T>(s: &'a str) -> Result<T>
     |        -------- required by a bound in this function
2710 | where
2711 |     T: de::Deserialize<'a>,
     |        ^^^^^^^^^^^^^^^^^^^ required by this bound in `from_str`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/p12b60/debug/build/semio-os-kernel-db-io-driver/d7ebb7fdaf99f63e/out/db_io_driver-d7ebb7fdaf99f63e.long-type-13681267722174752506.txt'
     = note: consider using `--verbose` to print the full type name to the console
```
