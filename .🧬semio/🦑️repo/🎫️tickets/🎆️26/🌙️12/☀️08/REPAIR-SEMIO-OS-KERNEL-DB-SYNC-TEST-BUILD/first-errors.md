# 🩹 First Errors of `semio-os-kernel-db-sync` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T17:10:36Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-kernel-db-snapshot -p semio-os-kernel-db-projection -p semio-os-kernel-db-sync -p semio-os-kernel-db-sync-laws -p semio-os-kernel-db-query -p semio-os-kernel-db-security -p semio-os-kernel-db-state -p semio-os-kernel-db-index -p semio-os-kernel-db-preview -p semio-os-kernel-db-storage-neo4j -p semio-os-kernel-db-storage-postgres -p semio-os-kernel-db-storage-fs -p semio-os-kernel-db-io-registry -p semio-os-kernel-db-storage-log -p semio-os-kernel-db-storage -p semio-os-kernel-db-storage-memory -p semio-os-kernel-db-io-driver -p semio-os-kernel-db-io-core -p semio-os-kernel-db-io-core-laws -p semio-os-kernel-db-storage-driver-runtime -p semio-os-kernel-db-storage-sqlite -p semio-os-kernel-db-compact -p semio-os-kernel-db-artifact-engine -p semio-os-kernel-db-artifact-history`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/📦️packages/🦀️rust/../../../../../../../🔨️modules/⏱️trace/🧮️memory/🧪️testing/📥️requests/🦀️.rs:6)

```text
error[E0432]: unresolved import `semio_framework_trace`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/📦️packages/🦀️rust/../../../../../../../🔨️modules/⏱️trace/🧮️memory/🧪️testing/📥️requests/🦀️.rs:6:5
  |
6 | use semio_framework_trace::HeapWitness;
  |     ^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_trace`
  |
help: there is a crate or module with a similar name
  |
6 - use semio_framework_trace::HeapWitness;
6 + use semio_framework_hash::HeapWitness;
  |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/📦️packages/🦀️rust/../../../../../../../🔨️modules/⏱️trace/🧮️memory/🧪️testing/📥️requests/🧪️tests/🦀️.rs:4)

```text
error[E0432]: unresolved import `semio_framework_trace`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/📦️packages/🦀️rust/../../../../../../../🔨️modules/⏱️trace/🧮️memory/🧪️testing/📥️requests/🧪️tests/🦀️.rs:4:5
  |
4 | use semio_framework_trace::retained_heap_bytes_on_this_thread;
  |     ^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_trace`
  |
help: there is a crate or module with a similar name
  |
4 - use semio_framework_trace::retained_heap_bytes_on_this_thread;
4 + use semio_framework_hash::retained_heap_bytes_on_this_thread;
  |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/📦️packages/🦀️rust/../../../../../../../🔨️modules/⏱️trace/🧮️memory/🧪️testing/📥️requests/🧪️tests/🦀️.rs:11)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/📦️packages/🦀️rust/../../../../../../../🔨️modules/⏱️trace/🧮️memory/🧪️testing/📥️requests/🧪️tests/🦀️.rs:11:16
   |
11 | fn run(scope: &serde_json::Value, backend: Backend) -> usize {
   |                ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
   |
   = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing one of these crates
   |
 2 + use protocol::serde_json;
   |
 2 + use semio_framework_value::serde_json;
   |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/📦️packages/🦀️rust/../../../../../../../🔨️modules/⏱️trace/🧮️memory/🧪️testing/📥️requests/🧪️tests/🦀️.rs:54)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/📦️packages/🦀️rust/../../../../../../../🔨️modules/⏱️trace/🧮️memory/🧪️testing/📥️requests/🧪️tests/🦀️.rs:54:20
   |
54 | fn measure(scope: &serde_json::Value, backend: Backend) -> usize {
   |                    ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
   |
   = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing one of these crates
   |
 2 + use protocol::serde_json;
   |
 2 + use semio_framework_value::serde_json;
   |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/📦️packages/🦀️rust/../../../../../../../🔨️modules/⏱️trace/🧮️memory/🧪️testing/📥️requests/🧪️tests/🦀️.rs:67)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/📦️packages/🦀️rust/../../../../../../../🔨️modules/⏱️trace/🧮️memory/🧪️testing/📥️requests/🧪️tests/🦀️.rs:67:18
   |
67 |     let fixture: serde_json::Value = serde_json::from_str(source).unwrap();
   |                  ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
   |
   = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing one of these crates
   |
 2 + use protocol::serde_json;
   |
 2 + use semio_framework_value::serde_json;
   |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/📦️packages/🦀️rust/../../../../../../../🔨️modules/⏱️trace/🧮️memory/🧪️testing/📥️requests/🧪️tests/🦀️.rs:67)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/📦️packages/🦀️rust/../../../../../../../🔨️modules/⏱️trace/🧮️memory/🧪️testing/📥️requests/🧪️tests/🦀️.rs:67:38
   |
67 |     let fixture: serde_json::Value = serde_json::from_str(source).unwrap();
   |                                      ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
   |
   = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing one of these crates
   |
 2 + use protocol::serde_json;
   |
 2 + use semio_framework_value::serde_json;
   |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/📦️packages/🦀️rust/../../../../../../../🔨️modules/⏱️trace/🧮️memory/🧪️testing/📥️requests/🧪️tests/🦀️.rs:79)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/📦️packages/🦀️rust/../../../../../../../🔨️modules/⏱️trace/🧮️memory/🧪️testing/📥️requests/🧪️tests/🦀️.rs:79:30
   |
79 |     let totals: Vec<usize> = serde_json::from_slice(&output.stdout).unwrap();
   |                              ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
   |
   = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing one of these crates
   |
 2 + use protocol::serde_json;
   |
 2 + use semio_framework_value::serde_json;
   |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/📦️packages/🦀️rust/../../../../../../../🔨️modules/⏱️trace/🧮️memory/🧪️testing/📥️requests/🧪️tests/🦀️.rs:85)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🔄️sync/📦️packages/🦀️rust/../../../../../../../🔨️modules/⏱️trace/🧮️memory/🧪️testing/📥️requests/🧪️tests/🦀️.rs:85:18
   |
85 |     let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
   |                  ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
   |
   = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing one of these crates
   |
 2 + use protocol::serde_json;
   |
 2 + use semio_framework_value::serde_json;
   |
```
