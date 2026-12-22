# 🩹 First Errors of `semio-framework-process-identity` (wasm)

Workspace `Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:09:49Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --lib --target wasm32-wasip2 --message-format=json --jobs 4 -p semio-framework-runtime-language -p semio-framework-capacity-ledger -p semio-framework-capacity-estimates -p semio-framework-capacity-sampling -p semio-framework-warden-pause -p semio-framework-repo-run-record -p semio-framework-checkout-snapshot-lease -p semio-framework-repo-compiler-scheduler -p semio-framework-native-storage-mount-directory -p semio-framework-native-storage-platform-contract -p semio-framework-native-image-attach -p semio-framework-native-image-shard-growth -p semio-framework-native-directory-grow -p semio-framework-native-storage-retirement-file -p semio-framework-native-storage-measurement -p semio-framework-native-storage-metadata -p semio-native-build-component-pass -p semio-framework-process-stdio -p semio-framework-physical-lock -p semio-framework-process-lease-transaction -p semio-framework-process-identity -p semio-framework-tool-registry -p semio-framework-process-owned-child -p semio-framework-agent-sessions`

## Error 1 (🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🌿️lineage/🦀️.rs:3)

```text
error[E0432]: unresolved import `super::process_birth`
   --> 🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🌿️lineage/🦀️.rs:3:38
    |
  3 | use super::{Birth, OwnerObservation, process_birth};
    |                                      ^^^^^^^^^^^^^ no `process_birth` in the root
    |
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:162:4
    |
161 | #[cfg(target_os="linux")]
    |       ----------------- the item is gated behind the `linux` feature
162 | fn process_birth(pid:u64,_ancestry:bool)->Option<Birth>{
    |    ^^^^^^^^^^^^^
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:190:4
    |
189 | #[cfg(target_os="macos")]
    |       ----------------- the item is gated behind the `macos` feature
190 | fn process_birth(pid:u64,_ancestry:bool)->Option<Birth>{
    |    ^^^^^^^^^^^^^
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:223:4
    |
222 | #[cfg(windows)]
    |       ------- the item is gated here
223 | fn process_birth(pid: u64, ancestry: bool) -> Option<Birth> {
    |    ^^^^^^^^^^^^^
help: a similar name exists in the module
    |
  3 - use super::{Birth, OwnerObservation, process_birth};
  3 + use super::{Birth, OwnerObservation, process_start};
    |
```

## Error 2 (🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:51)

```text
error[E0425]: cannot find function `read_boot_epoch` in this scope
  --> 🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:51:17
   |
51 |     let sampled=read_boot_epoch().filter(|ms| *ms>0)?;
   |                 ^^^^^^^^^^^^^^^ not found in this scope
   |
note: found an item that was configured out
  --> 🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:21:4
   |
20 | #[cfg(target_os="linux")]
   |       ----------------- the item is gated behind the `linux` feature
21 | fn read_boot_epoch() -> Option<u64> {
   |    ^^^^^^^^^^^^^^^
note: found an item that was configured out
  --> 🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:27:4
   |
26 | #[cfg(target_os="macos")]
   |       ----------------- the item is gated behind the `macos` feature
27 | fn read_boot_epoch() -> Option<u64> {
   |    ^^^^^^^^^^^^^^^
note: found an item that was configured out
  --> 🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:42:4
   |
41 | #[cfg(windows)]
   |       ------- the item is gated here
42 | fn read_boot_epoch() -> Option<u64> {
   |    ^^^^^^^^^^^^^^^
```

## Error 3 (🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:86)

```text
error[E0425]: cannot find function `process_birth` in this scope
   --> 🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:86:5
    |
 86 |     process_birth(pid, true).filter(|link| link.start_ms > 0)
    |     ^^^^^^^^^^^^^
...
148 | pub fn process_start(pid: u64) -> Option<u64> { process_birth(pid, false).map(|process| process.start_ms) }
    | --------------------------------------------- similarly named function `process_start` defined here
    |
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:162:4
    |
161 | #[cfg(target_os="linux")]
    |       ----------------- the item is gated behind the `linux` feature
162 | fn process_birth(pid:u64,_ancestry:bool)->Option<Birth>{
    |    ^^^^^^^^^^^^^
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:190:4
    |
189 | #[cfg(target_os="macos")]
    |       ----------------- the item is gated behind the `macos` feature
190 | fn process_birth(pid:u64,_ancestry:bool)->Option<Birth>{
    |    ^^^^^^^^^^^^^
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:223:4
    |
222 | #[cfg(windows)]
    |       ------- the item is gated here
223 | fn process_birth(pid: u64, ancestry: bool) -> Option<Birth> {
    |    ^^^^^^^^^^^^^
help: a function with a similar name exists
    |
 86 -     process_birth(pid, true).filter(|link| link.start_ms > 0)
 86 +     process_start(pid, true).filter(|link| link.start_ms > 0)
    |
```

## Error 4 (🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:93)

```text
error[E0425]: cannot find function `process_birth` in this scope
   --> 🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:93:31
    |
 93 |     ancestry(own, pid, &|pid| process_birth(pid, true), boot_epoch()?, wall_ms()?)
    |                               ^^^^^^^^^^^^^
...
148 | pub fn process_start(pid: u64) -> Option<u64> { process_birth(pid, false).map(|process| process.start_ms) }
    | --------------------------------------------- similarly named function `process_start` defined here
    |
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:162:4
    |
161 | #[cfg(target_os="linux")]
    |       ----------------- the item is gated behind the `linux` feature
162 | fn process_birth(pid:u64,_ancestry:bool)->Option<Birth>{
    |    ^^^^^^^^^^^^^
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:190:4
    |
189 | #[cfg(target_os="macos")]
    |       ----------------- the item is gated behind the `macos` feature
190 | fn process_birth(pid:u64,_ancestry:bool)->Option<Birth>{
    |    ^^^^^^^^^^^^^
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:223:4
    |
222 | #[cfg(windows)]
    |       ------- the item is gated here
223 | fn process_birth(pid: u64, ancestry: bool) -> Option<Birth> {
    |    ^^^^^^^^^^^^^
help: a function with a similar name exists
    |
 93 -     ancestry(own, pid, &|pid| process_birth(pid, true), boot_epoch()?, wall_ms()?)
 93 +     ancestry(own, pid, &|pid| process_start(pid, true), boot_epoch()?, wall_ms()?)
    |
```

## Error 5 (🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:148)

```text
error[E0425]: cannot find function `process_birth` in this scope
   --> 🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:148:49
    |
148 | pub fn process_start(pid: u64) -> Option<u64> { process_birth(pid, false).map(|process| process.start_ms) }
    |                                                 ^^^^^^^^^^^^^ not found in this scope
    |
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:162:4
    |
161 | #[cfg(target_os="linux")]
    |       ----------------- the item is gated behind the `linux` feature
162 | fn process_birth(pid:u64,_ancestry:bool)->Option<Birth>{
    |    ^^^^^^^^^^^^^
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:190:4
    |
189 | #[cfg(target_os="macos")]
    |       ----------------- the item is gated behind the `macos` feature
190 | fn process_birth(pid:u64,_ancestry:bool)->Option<Birth>{
    |    ^^^^^^^^^^^^^
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🔖️identity/📦️packages/🦀️rust/../../🦀️.rs:223:4
    |
222 | #[cfg(windows)]
    |       ------- the item is gated here
223 | fn process_birth(pid: u64, ancestry: bool) -> Option<Birth> {
    |    ^^^^^^^^^^^^^
```
