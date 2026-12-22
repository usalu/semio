# 🩹 First Errors of `semio-framework-process-lease-transaction` (wasm)

Workspace `Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:09:49Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --lib --target wasm32-wasip2 --message-format=json --jobs 4 -p semio-framework-runtime-language -p semio-framework-capacity-ledger -p semio-framework-capacity-estimates -p semio-framework-capacity-sampling -p semio-framework-warden-pause -p semio-framework-repo-run-record -p semio-framework-checkout-snapshot-lease -p semio-framework-repo-compiler-scheduler -p semio-framework-native-storage-mount-directory -p semio-framework-native-storage-platform-contract -p semio-framework-native-image-attach -p semio-framework-native-image-shard-growth -p semio-framework-native-directory-grow -p semio-framework-native-storage-retirement-file -p semio-framework-native-storage-measurement -p semio-framework-native-storage-metadata -p semio-native-build-component-pass -p semio-framework-process-stdio -p semio-framework-physical-lock -p semio-framework-process-lease-transaction -p semio-framework-process-identity -p semio-framework-tool-registry -p semio-framework-process-owned-child -p semio-framework-agent-sessions`

## Error 1 (🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🔐️byte-range-lock/🦀️.rs:112)

```text
error: SQLite byte-range locking is defined for 64-bit macOS, 64-bit Linux and Windows
   --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🔐️byte-range-lock/🦀️.rs:112:1
    |
112 | compile_error!("SQLite byte-range locking is defined for 64-bit macOS, 64-bit Linux and Windows");
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 2 (🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🔐️byte-range-lock/🦀️.rs:3)

```text
error[E0432]: unresolved import `crate::named_identity`
  --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🔐️byte-range-lock/🦀️.rs:3:13
   |
 3 | use crate::{named_identity, LeaseTransactionError as Refusal};
   |             ^^^^^^^^^^^^^^ no `named_identity` in the root
   |
note: found an item that was configured out
  --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🦀️.rs:74:4
   |
73 | #[cfg(unix)]
   |       ---- the item is gated here
74 | fn named_identity(path: &Path) -> Result<(u64, u64), LeaseTransactionError> {
   |    ^^^^^^^^^^^^^^
note: found an item that was configured out
  --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🦀️.rs:82:4
   |
81 | #[cfg(windows)]
   |       ------- the item is gated here
82 | fn named_identity(path: &Path) -> Result<(u64, u64), LeaseTransactionError> {
   |    ^^^^^^^^^^^^^^
```

## Error 3 (🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../📣️registration/🦀️.rs:3)

```text
error[E0432]: unresolved import `super::named_identity`
  --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../📣️registration/🦀️.rs:3:40
   |
 3 | use super::{database_path, lease_file, named_identity, LeaseReadTransaction, LeaseTransactionError as Refusal, QueueTicket, RangeLoc...
   |                                        ^^^^^^^^^^^^^^ no `named_identity` in the root
   |
note: found an item that was configured out
  --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🦀️.rs:74:4
   |
73 | #[cfg(unix)]
   |       ---- the item is gated here
74 | fn named_identity(path: &Path) -> Result<(u64, u64), LeaseTransactionError> {
   |    ^^^^^^^^^^^^^^
note: found an item that was configured out
  --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🦀️.rs:82:4
   |
81 | #[cfg(windows)]
   |       ------- the item is gated here
82 | fn named_identity(path: &Path) -> Result<(u64, u64), LeaseTransactionError> {
   |    ^^^^^^^^^^^^^^
```

## Error 4 (🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../writer.rs:3)

```text
error[E0432]: unresolved import `super::named_identity`
  --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../writer.rs:3:40
   |
 3 | use super::{database_path, lease_file, named_identity, LeaseReadTransaction, RangeLock, POLICY, SCHEMA};
   |                                        ^^^^^^^^^^^^^^ no `named_identity` in the root
   |
note: found an item that was configured out
  --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🦀️.rs:74:4
   |
73 | #[cfg(unix)]
   |       ---- the item is gated here
74 | fn named_identity(path: &Path) -> Result<(u64, u64), LeaseTransactionError> {
   |    ^^^^^^^^^^^^^^
note: found an item that was configured out
  --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🦀️.rs:82:4
   |
81 | #[cfg(windows)]
   |       ------- the item is gated here
82 | fn named_identity(path: &Path) -> Result<(u64, u64), LeaseTransactionError> {
   |    ^^^^^^^^^^^^^^
```

## Error 5 (🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🦀️.rs:101)

```text
error[E0425]: cannot find function `named_identity` in this scope
   --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🦀️.rs:101:72
    |
101 |     pub(crate) fn original(&self) -> bool { self.lock.len().is_ok() && named_identity(&self.path)==Ok(self.identity) }
    |                                                                        ^^^^^^^^^^^^^^ not found in this scope
    |
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🦀️.rs:74:4
    |
 73 | #[cfg(unix)]
    |       ---- the item is gated here
 74 | fn named_identity(path: &Path) -> Result<(u64, u64), LeaseTransactionError> {
    |    ^^^^^^^^^^^^^^
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🦀️.rs:82:4
    |
 81 | #[cfg(windows)]
    |       ------- the item is gated here
 82 | fn named_identity(path: &Path) -> Result<(u64, u64), LeaseTransactionError> {
    |    ^^^^^^^^^^^^^^
```

## Error 6 (🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🦀️.rs:119)

```text
error[E0425]: cannot find function `named_identity` in this scope
   --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🦀️.rs:119:24
    |
119 |         let identity = named_identity(&path)?;
    |                        ^^^^^^^^^^^^^^ not found in this scope
    |
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🦀️.rs:74:4
    |
 73 | #[cfg(unix)]
    |       ---- the item is gated here
 74 | fn named_identity(path: &Path) -> Result<(u64, u64), LeaseTransactionError> {
    |    ^^^^^^^^^^^^^^
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🦀️.rs:82:4
    |
 81 | #[cfg(windows)]
    |       ------- the item is gated here
 82 | fn named_identity(path: &Path) -> Result<(u64, u64), LeaseTransactionError> {
    |    ^^^^^^^^^^^^^^
```

## Error 7 (🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🦀️.rs:125)

```text
error[E0425]: cannot find function `named_identity` in this scope
   --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🦀️.rs:125:48
    |
125 |         if version != 1 || name != resource || named_identity(&path)? != identity { return Err(LeaseTransactionError::Invalid); }
    |                                                ^^^^^^^^^^^^^^ not found in this scope
    |
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🦀️.rs:74:4
    |
 73 | #[cfg(unix)]
    |       ---- the item is gated here
 74 | fn named_identity(path: &Path) -> Result<(u64, u64), LeaseTransactionError> {
    |    ^^^^^^^^^^^^^^
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction/📦️packages/🦀️rust/../../🦀️.rs:82:4
    |
 81 | #[cfg(windows)]
    |       ------- the item is gated here
 82 | fn named_identity(path: &Path) -> Result<(u64, u64), LeaseTransactionError> {
    |    ^^^^^^^^^^^^^^
```
