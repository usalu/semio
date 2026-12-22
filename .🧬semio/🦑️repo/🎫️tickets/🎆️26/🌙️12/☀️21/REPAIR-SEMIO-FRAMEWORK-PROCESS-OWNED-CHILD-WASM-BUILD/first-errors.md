# 🩹 First Errors of `semio-framework-process-owned-child` (wasm)

Workspace `Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:09:49Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --lib --target wasm32-wasip2 --message-format=json --jobs 4 -p semio-framework-runtime-language -p semio-framework-capacity-ledger -p semio-framework-capacity-estimates -p semio-framework-capacity-sampling -p semio-framework-warden-pause -p semio-framework-repo-run-record -p semio-framework-checkout-snapshot-lease -p semio-framework-repo-compiler-scheduler -p semio-framework-native-storage-mount-directory -p semio-framework-native-storage-platform-contract -p semio-framework-native-image-attach -p semio-framework-native-image-shard-growth -p semio-framework-native-directory-grow -p semio-framework-native-storage-retirement-file -p semio-framework-native-storage-measurement -p semio-framework-native-storage-metadata -p semio-native-build-component-pass -p semio-framework-process-stdio -p semio-framework-physical-lock -p semio-framework-process-lease-transaction -p semio-framework-process-identity -p semio-framework-tool-registry -p semio-framework-process-owned-child -p semio-framework-agent-sessions`

## Error 1 (🧰️framework/🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust/../../capture-text.rs:3)

```text
error[E0432]: unresolved import `crate::drive_tool`
   --> 🧰️framework/🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust/../../capture-text.rs:3:13
    |
  3 | use crate::{drive_tool, tool_streams};
    |             ^^^^^^^^^^ no `drive_tool` in the root
    |
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust/../../🦀️.rs:96:8
    |
 95 | #[cfg(unix)]
    |       ---- the item is gated here
 96 | pub fn drive_tool(command: &mut Command, timeout: Option<Instant>, cancelled:Option<&(dyn Fn()->bool+Sync)>, mut progress: impl FnM...
    |        ^^^^^^^^^^
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust/../../🦀️.rs:176:8
    |
175 | #[cfg(windows)]
    |       ------- the item is gated here
176 | pub fn drive_tool(command: &mut Command, timeout: Option<Instant>, cancelled:Option<&(dyn Fn()->bool+Sync)>, mut progress: impl FnM...
    |        ^^^^^^^^^^
```

## Error 2 (🧰️framework/🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust/../../../🏗️build/📜️run-record/🧵️tee/🦀️.rs:19)

```text
error[E0405]: cannot find trait `Pipe` in this scope
  --> 🧰️framework/🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust/../../../🏗️build/📜️run-record/🧵️tee/🦀️.rs:19:25
   |
19 | pub fn relay(pipe: impl Pipe + Read, sink: impl Write, exited: &AtomicBool, record: impl FnMut(&[u8])) -> io::Result<()> {
   |                         ^^^^ not found in this scope
```

## Error 3 (🧰️framework/🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust/../../../🏗️build/📜️run-record/🧵️tee/🦀️.rs:27)

```text
error[E0405]: cannot find trait `Pipe` in this scope
  --> 🧰️framework/🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust/../../../🏗️build/📜️run-record/🧵️tee/🦀️.rs:27:33
   |
27 | pub fn relay_end(mut pipe: impl Pipe + Read, mut sink: impl Write, exited: &AtomicBool, mut record: impl FnMut(&[u8])) -> io::Result...
   |                                 ^^^^ not found in this scope
```

## Error 4 (🧰️framework/🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust/../../../🏗️build/📜️run-record/🧵️tee/🦀️.rs:37)

```text
error[E0425]: cannot find function `ready` in this scope
  --> 🧰️framework/🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust/../../../🏗️build/📜️run-record/🧵️tee/🦀️.rs:37:21
   |
37 |             None if ready(&pipe)? => buffer.len(),
   |                     ^^^^^ not found in this scope
   |
help: consider importing this function
   |
 3 + use std::future::ready;
   |
```

## Error 5 (🧰️framework/🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust/../../../🏗️build/📜️run-record/🧵️tee/🦀️.rs:32)

```text
error[E0425]: cannot find function `available` in this scope
  --> 🧰️framework/🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust/../../../🏗️build/📜️run-record/🧵️tee/🦀️.rs:32:32
   |
32 |             final_bytes = Some(available(&pipe)?);
   |                                ^^^^^^^^^ not found in this scope
```

## Error 6 (🧰️framework/🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust/../../🧾️kill-record/🦀️.rs:58)

```text
error[E0425]: cannot find function `ids` in this scope
  --> 🧰️framework/🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust/../../🧾️kill-record/🦀️.rs:58:24
   |
58 |     let (_, ppid, _) = ids();
   |                        ^^^ not found in this scope
```

## Error 7 (🧰️framework/🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust/../../🦀️.rs:71)

```text
error[E0425]: cannot find function `drive_tool` in this scope
   --> 🧰️framework/🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust/../../🦀️.rs:71:5
    |
 71 |     drive_tool(&mut command, None, Some(cancelled), || {}, |mut child, release| {
    |     ^^^^^^^^^^ not found in this scope
    |
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust/../../🦀️.rs:96:8
    |
 95 | #[cfg(unix)]
    |       ---- the item is gated here
 96 | pub fn drive_tool(command: &mut Command, timeout: Option<Instant>, cancelled:Option<&(dyn Fn()->bool+Sync)>, mut progress: impl FnM...
    |        ^^^^^^^^^^
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust/../../🦀️.rs:176:8
    |
175 | #[cfg(windows)]
    |       ------- the item is gated here
176 | pub fn drive_tool(command: &mut Command, timeout: Option<Instant>, cancelled:Option<&(dyn Fn()->bool+Sync)>, mut progress: impl FnM...
    |        ^^^^^^^^^^
```
