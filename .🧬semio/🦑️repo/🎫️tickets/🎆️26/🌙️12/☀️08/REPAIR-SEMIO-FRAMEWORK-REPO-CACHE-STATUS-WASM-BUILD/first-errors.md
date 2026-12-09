# 🩹 First Errors of `semio-framework-repo-cache-status` (wasm)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T13:29:52Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --lib --target wasm32-wasip2 --message-format=json --jobs 1 -p semio-framework-repo-test-file-plan -p semio-framework-repo-typecheck-observations -p semio-framework-repo-graph-producer -p semio-framework-repo-graph-registry -p semio-framework-repo-library-build-graph -p semio-framework-repo-cas-status -p semio-framework-repo-fleet-status-reader-replica -p semio-framework-repo-fleet-status-reader-build-state -p semio-framework-repo-fleet-status-readers -p semio-framework-repo-fleet-status-reader-workers -p semio-framework-repo-limits-inventory -p semio-framework-repo-library-build-unit-exec -p semio-framework-repo-library-build-unit-inventory -p semio-framework-repo-tool-report -p semio-framework-repo-cache-status -p semio-framework-repo-preflight -p semio-framework-repo-semantic-census -p semio-framework-repo-todos -p semio-framework-repo-graphql-fs -p semio-framework-repo-codebase -p semio-framework-repo-launcher-workspaces -p semio-framework-replica-git -p semio-framework-replica-journal -p semio-framework-replica-undo`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/📦️packages/🦀️rust/../../💽️observe/🦀️.rs:103)

```text
error[E0425]: cannot find function `identity` in module `anchor`
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/📦️packages/🦀️rust/../../💽️observe/🦀️.rs:103:27
    |
103 |         let mount=anchor::identity(&directory.join(mount_name())).ok_or(ProbeError::Unavailable)?;
    |                           ^^^^^^^^ not found in `anchor`
    |
note: found an item that was configured out
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/📦️packages/🦀️rust/../../💽️observe/⚓️anchor/🦀️.rs:61:15
    |
 60 | #[cfg(unix)]
    |       ---- the item is gated here
 61 | pub(super) fn identity(path:&Path)->Option<Identity> {
    |               ^^^^^^^^
note: found an item that was configured out
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/📦️packages/🦀️rust/../../💽️observe/⚓️anchor/🦀️.rs:75:15
    |
 74 | #[cfg(windows)]
    |       ------- the item is gated here
 75 | pub(super) fn identity(path:&Path)->Option<Identity> {
    |               ^^^^^^^^
help: consider importing this function
    |
  3 + use std::convert::identity;
    |
help: if you import `identity`, refer to it directly
    |
103 -         let mount=anchor::identity(&directory.join(mount_name())).ok_or(ProbeError::Unavailable)?;
103 +         let mount=identity(&directory.join(mount_name())).ok_or(ProbeError::Unavailable)?;
    |
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/📦️packages/🦀️rust/../../💽️observe/🦀️.rs:104)

```text
error[E0425]: cannot find function `identity` in module `anchor`
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/📦️packages/🦀️rust/../../💽️observe/🦀️.rs:104:28
    |
104 |         let volume=anchor::identity(&directory.join(protocol()["volume"].as_str().unwrap())).ok_or(ProbeError::Unavailable)?;
    |                            ^^^^^^^^ not found in `anchor`
    |
note: found an item that was configured out
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/📦️packages/🦀️rust/../../💽️observe/⚓️anchor/🦀️.rs:61:15
    |
 60 | #[cfg(unix)]
    |       ---- the item is gated here
 61 | pub(super) fn identity(path:&Path)->Option<Identity> {
    |               ^^^^^^^^
note: found an item that was configured out
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/📦️packages/🦀️rust/../../💽️observe/⚓️anchor/🦀️.rs:75:15
    |
 74 | #[cfg(windows)]
    |       ------- the item is gated here
 75 | pub(super) fn identity(path:&Path)->Option<Identity> {
    |               ^^^^^^^^
help: consider importing this function
    |
  3 + use std::convert::identity;
    |
help: if you import `identity`, refer to it directly
    |
104 -         let volume=anchor::identity(&directory.join(protocol()["volume"].as_str().unwrap())).ok_or(ProbeError::Unavailable)?;
104 +         let volume=identity(&directory.join(protocol()["volume"].as_str().unwrap())).ok_or(ProbeError::Unavailable)?;
    |
```

## Error 3 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/📦️packages/🦀️rust/../../💽️observe/🦀️.rs:122)

```text
error[E0425]: cannot find function `identity` in module `anchor`
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/📦️packages/🦀️rust/../../💽️observe/🦀️.rs:122:24
    |
122 |             || anchor::identity(&directory.join(mount_name())).as_ref()!=Some(&self.mount)
    |                        ^^^^^^^^ not found in `anchor`
    |
note: found an item that was configured out
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/📦️packages/🦀️rust/../../💽️observe/⚓️anchor/🦀️.rs:61:15
    |
 60 | #[cfg(unix)]
    |       ---- the item is gated here
 61 | pub(super) fn identity(path:&Path)->Option<Identity> {
    |               ^^^^^^^^
note: found an item that was configured out
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/📦️packages/🦀️rust/../../💽️observe/⚓️anchor/🦀️.rs:75:15
    |
 74 | #[cfg(windows)]
    |       ------- the item is gated here
 75 | pub(super) fn identity(path:&Path)->Option<Identity> {
    |               ^^^^^^^^
help: consider importing this function
    |
  3 + use std::convert::identity;
    |
help: if you import `identity`, refer to it directly
    |
122 -             || anchor::identity(&directory.join(mount_name())).as_ref()!=Some(&self.mount)
122 +             || identity(&directory.join(mount_name())).as_ref()!=Some(&self.mount)
    |
```

## Error 4 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/📦️packages/🦀️rust/../../💽️observe/🦀️.rs:123)

```text
error[E0425]: cannot find function `identity` in module `anchor`
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/📦️packages/🦀️rust/../../💽️observe/🦀️.rs:123:24
    |
123 |             || anchor::identity(&directory.join(protocol()["volume"].as_str().unwrap())).as_ref()!=Some(&self.volume){
    |                        ^^^^^^^^ not found in `anchor`
    |
note: found an item that was configured out
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/📦️packages/🦀️rust/../../💽️observe/⚓️anchor/🦀️.rs:61:15
    |
 60 | #[cfg(unix)]
    |       ---- the item is gated here
 61 | pub(super) fn identity(path:&Path)->Option<Identity> {
    |               ^^^^^^^^
note: found an item that was configured out
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/📦️packages/🦀️rust/../../💽️observe/⚓️anchor/🦀️.rs:75:15
    |
 74 | #[cfg(windows)]
    |       ------- the item is gated here
 75 | pub(super) fn identity(path:&Path)->Option<Identity> {
    |               ^^^^^^^^
help: consider importing this function
    |
  3 + use std::convert::identity;
    |
help: if you import `identity`, refer to it directly
    |
123 -             || anchor::identity(&directory.join(protocol()["volume"].as_str().unwrap())).as_ref()!=Some(&self.volume){
123 +             || identity(&directory.join(protocol()["volume"].as_str().unwrap())).as_ref()!=Some(&self.volume){
    |
```

## Error 5 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/📦️packages/🦀️rust/../../💽️observe/⚓️anchor/🦀️.rs:45)

```text
error[E0425]: cannot find function `single_file` in this scope
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/📦️packages/🦀️rust/../../💽️observe/⚓️anchor/🦀️.rs:45:16
   |
45 |     let before=single_file(path).filter(|(_,_,len)|*len>0&&*len<=maximum).ok_or(ProbeError::Unavailable)?;
   |                ^^^^^^^^^^^ not found in this scope
```

## Error 6 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/📦️packages/🦀️rust/../../💽️observe/⚓️anchor/🦀️.rs:50)

```text
error[E0425]: cannot find function `single_file` in this scope
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/📦️packages/🦀️rust/../../💽️observe/⚓️anchor/🦀️.rs:50:40
   |
50 |     if bytes.len() as u64!=before.2 || single_file(path)!=Some(before) { return Err(ProbeError::Unavailable); }
   |                                        ^^^^^^^^^^^ not found in this scope
```
