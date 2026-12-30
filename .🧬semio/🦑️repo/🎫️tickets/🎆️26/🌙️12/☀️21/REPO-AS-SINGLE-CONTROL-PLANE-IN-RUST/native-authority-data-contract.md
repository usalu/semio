# Native status authority: from source-file comparison to data contract

## Why the old check existed
The native handlers were introduced as a Rust twin of the TypeScript build runtime, which *loads its behaviour from the live source tree*. `scheduler::supports` (scheduler schema, host-capacity protocol, build policy) and `leases::authority` (status, order, standing schemas, order policy) compared the tree's JSON byte-for-byte or value-for-value with the copies compiled into the binary. Safety property: **the native answer never differs from what the live tree would answer** (policy/class/freshness edits not yet in the sealed binary must not be silently ignored). The cost: every schema edit in the shared worktree made the sealed binary refuse and fall through to bun (1.1–2 s, 18 s under load).

## New rule
The sealed binary is the authority for its own schemas. What must agree is the data contract of the records it reads, each validated against the compiled schema:

* leases: registry rows (`version`, `standing.version`), yield requests, violation lines carry `version`; compiled `Protocol.recordVersion` = 1. A fresh record of a live writer with another version is no longer silently dropped (that would show a holder as absent = misread); it is counted per (kind, writer version) in `report.incompatible` and printed as `INCOMPATIBLE`/`INKOMPATIBEL` (EN+DE). Stale or dead-writer records stay ignored.
* scheduler: `StoreProtocol.recordVersion` = 1 for the checkpoint `state.version`; journal event kinds must be declared by the compiled `Event` schema. A newer checkpoint (`checkpointWriterVersion`) or an unknown event kind (`journalWriterEvent`) makes `scheduler status` exit 1 with `incompatibleWriter` (EN+DE) naming `version N` / `event <kind>`; never interpreted, never delegated.

Writers keep the source comparison (`scheduler::supports`): a mutation must apply the tree's policy. Only the read-only status verbs migrate.

## Files
Scheduler: `🗓️scheduler/⌨️command/🦀️.rs` (`serves_status`, `supports` kept for writes, seam), `💾️store/🦀️.rs`, `🧬️schema/🔣️.json`, tests `🧪️tests/💾️store/{🦀️.rs,incompatible.json}`.
Leases: `🔒️leases/⌨️command/🦀️.rs` (authority removed), `🧰️framework/🔨️modules/🏃️process/🔒️leases/📋️status/{🦀️.rs,📥️snapshot/🦀️.rs,🖨️text/🦀️.rs,🧬️schema/🔣️.json,🧪️tests/🦀️.rs,🧪️tests/🧫️fixtures/incompatible-writer.json}`.

## Remaining users of the source-file authority pattern (migrate next)
* `scheduler::supports` writers: `🦀️test-rust/⌨️command/merged.rs:277`, `⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs:777`, scheduler cancel/prioritize/run in `try_run`.
* `🧭️invocation/🗓️schedule/🔑️identity/🦀️.rs::supports` (scheduler + queue-view schema).
* `🌐️remote-execution/📊️status/🚚️loopback::{supports,authored}`, `🛑️cancellation::{supports,supports_bridge}`, `execution-status` (`LoopbackStatus::supports`).
* `🗄️cas/📋️status::supports_workspace` (cas status refuses: policy differs in this checkout).
* `⌨️command/🦀️cargo/📥️request/retained_test.rs::supports`, `⌨️cli/.../🧰️tools/🚀️exec/capture.rs::supports`.
* capacity: warden schema compare in `🌡️host-capacity/⌨️command` and `scheduler::try_run` control path (`warden != host_capacity::WARDEN`); `leases status` still calls `capacity_command::admission`, which falls back to a worker child when that compare refuses — owned by the other agent.
