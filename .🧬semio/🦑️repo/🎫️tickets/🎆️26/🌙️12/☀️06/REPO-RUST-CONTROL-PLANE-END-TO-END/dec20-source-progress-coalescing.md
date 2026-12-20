# Cargo source progress presentation

Read-only review of `20261220T063653774Z-58842-9p4rtd`; no workload or code changed.

Each paired `[script] {json}` and `[script] repository:command · Reading sources...` line comes from one source-admission activity. For example, the `read` event at unit 1 of 583 and eight reads is immediately followed by the localized sentence with the same counters. They are two presentations of the same event, not two independent source traversals.

The producer `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts:77-79` publishes typed `cargo:source-admission:<json>` checkpoints at cfg, bounded read intervals and completion. Each publish includes cancellation checks and a cooperative event-loop yield. Those are execution control points and should remain intact.

The presentation owner `🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts:88-104` forms both raw machine JSON and the localized result of `formatScriptProcessActivityV1`; `emit` writes machine rows by default for a pipe and also writes the sentence. The source event validates and formats at lines 193–199. The writer has bounded coalescing for several other activity families at 116–133, but source-admission is not one of them: it falls through the `count===null` branch to immediate emission. `withScriptProcessEnvelope:329-333` calls `noteProgressV1` and `noteLeaseProgressV1` on every producer callback before presentation and flushes pending presentation on success or failure.

The narrow improvement is a source-admission presentation family in that writer: validate the typed payload first; coalesce by owning invocation and command, preserve the first row, periodic time-based heartbeat and latest counters, detect a reset or change of run, and flush the latest observation on phase exit, cancellation, failure and terminal completion. The selected machine row must carry the same counters as the localized observation; preserve machine mode and human-only mode. Avoid storing one item per unit or treating malformed/non-monotone rows as a valid continuation. This affects outward presentation only; leave producer publish, lease heartbeat, cancellation, yields, and failure warnings unchanged.

A neutral timing fixture should cover a rapid 583-unit stream, quiet heartbeat, cfg/read/complete transitions, reset/new owner, backward clock, malformed input, terminal and error flush, machine/human modes and unchanged original callback count. Check output size and ordering with an independent oracle. The observed log volume does not by itself quantify CPU, filesystem or end-to-end wall-time savings.

## Presentation correction

The existing script progress writer now paces validated Cargo source-admission output at the same 250 ms cadence used by other compact progress families. It publishes the opening activity, paced updates and terminal source count, and flushes the latest pending observation on settlement or a change of identity. An earlier clock causes the pending output to flush before the new observation. Machine rows and their localized sentences share the same selection. The producer's publication, lease-progress recording and cancellation checkpoints remain in the original path.

The fixture compares clock-driven machine and human output with an independent SQLite event selection. Its three coalescing cases failed on the old writer. All four passed with the correction. All 26 existing progress adapter scenarios passed, including original cancellation, bilingual output and machine-row selection. Scoped whitespace checks passed.

The active release sealed its source before this presentation change. The 1.87 MB measurement describes the earlier presentation. The fixture verifies row selection. Installed latency requires a fresh signed generation.

## Managed comparison

At the same first Cargo artifact-plan boundary, the previous cut logged 1,029,287 bytes, including 2,070 machine and 2,059 rendered source rows. The new cut with the paced writer logged 58,035 bytes, including 46 machine and 35 rendered source rows. The source gate completed in both runs. It observed 583 workspace units previously and 587 now, with roughly 69.6 MB of source input in each. The new cut retained the explicit 587/587 terminal source count. The comparison covers preparation output volume. Installed startup and total release time have separate measurements.
