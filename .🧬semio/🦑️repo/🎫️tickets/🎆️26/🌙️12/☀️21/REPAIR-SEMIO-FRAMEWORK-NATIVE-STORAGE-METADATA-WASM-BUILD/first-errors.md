# 🩹 First Errors of `semio-framework-native-storage-metadata` (wasm)

Workspace `Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:09:49Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --lib --target wasm32-wasip2 --message-format=json --jobs 4 -p semio-framework-runtime-language -p semio-framework-capacity-ledger -p semio-framework-capacity-estimates -p semio-framework-capacity-sampling -p semio-framework-warden-pause -p semio-framework-repo-run-record -p semio-framework-checkout-snapshot-lease -p semio-framework-repo-compiler-scheduler -p semio-framework-native-storage-mount-directory -p semio-framework-native-storage-platform-contract -p semio-framework-native-image-attach -p semio-framework-native-image-shard-growth -p semio-framework-native-directory-grow -p semio-framework-native-storage-retirement-file -p semio-framework-native-storage-measurement -p semio-framework-native-storage-metadata -p semio-native-build-component-pass -p semio-framework-process-stdio -p semio-framework-physical-lock -p semio-framework-process-lease-transaction -p semio-framework-process-identity -p semio-framework-tool-registry -p semio-framework-process-owned-child -p semio-framework-agent-sessions`

## Error 1 (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧾️metadata/📦️packages/🦀️rust/../../🦀️.rs:24)

```text
error[E0425]: cannot find function `identity` in this scope
  --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧾️metadata/📦️packages/🦀️rust/../../🦀️.rs:24:34
   |
24 |         rows.push((path.clone(), identity(&meta)));
   |                                  ^^^^^^^^ not found in this scope
   |
note: found an item that was configured out
  --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧾️metadata/📦️packages/🦀️rust/../../🦀️.rs:10:4
   |
 9 | #[cfg(unix)]
   |       ---- the item is gated here
10 | fn identity(meta: &Metadata) -> (u64, u64) { use std::os::unix::fs::MetadataExt; (meta.dev(), meta.ino()) }
   |    ^^^^^^^^
note: found an item that was configured out
  --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧾️metadata/📦️packages/🦀️rust/../../🦀️.rs:13:4
   |
12 | #[cfg(windows)]
   |       ------- the item is gated here
13 | fn identity(meta: &Metadata) -> (u64, u64) { use std::os::windows::fs::MetadataExt; (0, meta.creation_time()) }
   |    ^^^^^^^^
help: consider importing this function
   |
 4 + use std::convert::identity;
   |
```

## Error 2 (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧾️metadata/📦️packages/🦀️rust/../../🦀️.rs:37)

```text
error[E0425]: cannot find function `identity` in this scope
  --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧾️metadata/📦️packages/🦀️rust/../../🦀️.rs:37:63
   |
37 | ...   if !meta.is_dir() || meta.file_type().is_symlink() || identity(&meta) != *before { return Err("Native metadata ancestry change...
   |                                                             ^^^^^^^^ not found in this scope
   |
note: found an item that was configured out
  --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧾️metadata/📦️packages/🦀️rust/../../🦀️.rs:10:4
   |
 9 | #[cfg(unix)]
   |       ---- the item is gated here
10 | fn identity(meta: &Metadata) -> (u64, u64) { use std::os::unix::fs::MetadataExt; (meta.dev(), meta.ino()) }
   |    ^^^^^^^^
note: found an item that was configured out
  --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧾️metadata/📦️packages/🦀️rust/../../🦀️.rs:13:4
   |
12 | #[cfg(windows)]
   |       ------- the item is gated here
13 | fn identity(meta: &Metadata) -> (u64, u64) { use std::os::windows::fs::MetadataExt; (0, meta.creation_time()) }
   |    ^^^^^^^^
help: consider importing this function
   |
 4 + use std::convert::identity;
   |
```

## Error 3 (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧾️metadata/📦️packages/🦀️rust/../../🦀️.rs:60)

```text
error[E0425]: cannot find function `identity` in this scope
  --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧾️metadata/📦️packages/🦀️rust/../../🦀️.rs:60:26
   |
60 |     if !meta.is_dir() || identity(&meta) != identity(&before) { return Err("Exact Native metadata descriptor required".to_owned()); }
   |                          ^^^^^^^^ not found in this scope
   |
note: found an item that was configured out
  --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧾️metadata/📦️packages/🦀️rust/../../🦀️.rs:10:4
   |
 9 | #[cfg(unix)]
   |       ---- the item is gated here
10 | fn identity(meta: &Metadata) -> (u64, u64) { use std::os::unix::fs::MetadataExt; (meta.dev(), meta.ino()) }
   |    ^^^^^^^^
note: found an item that was configured out
  --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧾️metadata/📦️packages/🦀️rust/../../🦀️.rs:13:4
   |
12 | #[cfg(windows)]
   |       ------- the item is gated here
13 | fn identity(meta: &Metadata) -> (u64, u64) { use std::os::windows::fs::MetadataExt; (0, meta.creation_time()) }
   |    ^^^^^^^^
help: consider importing this function
   |
 4 + use std::convert::identity;
   |
```

## Error 4 (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧾️metadata/📦️packages/🦀️rust/../../🦀️.rs:60)

```text
error[E0425]: cannot find function `identity` in this scope
  --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧾️metadata/📦️packages/🦀️rust/../../🦀️.rs:60:45
   |
60 |     if !meta.is_dir() || identity(&meta) != identity(&before) { return Err("Exact Native metadata descriptor required".to_owned()); }
   |                                             ^^^^^^^^ not found in this scope
   |
note: found an item that was configured out
  --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧾️metadata/📦️packages/🦀️rust/../../🦀️.rs:10:4
   |
 9 | #[cfg(unix)]
   |       ---- the item is gated here
10 | fn identity(meta: &Metadata) -> (u64, u64) { use std::os::unix::fs::MetadataExt; (meta.dev(), meta.ino()) }
   |    ^^^^^^^^
note: found an item that was configured out
  --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧾️metadata/📦️packages/🦀️rust/../../🦀️.rs:13:4
   |
12 | #[cfg(windows)]
   |       ------- the item is gated here
13 | fn identity(meta: &Metadata) -> (u64, u64) { use std::os::windows::fs::MetadataExt; (0, meta.creation_time()) }
   |    ^^^^^^^^
help: consider importing this function
   |
 4 + use std::convert::identity;
   |
```
