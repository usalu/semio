# Thesis open fails with plugin.command-ingress-stalled (r77, suite document)

## Cause

The budget lives in the renderer, `PluginRuntime/🚚️handle-turn-drive/🟦️.ts` (command drain in `createTurnPump`). The loop was
`continuations < ceiling || elapsed < 300 000 ms`, `ceiling = pages * 2 * 8` (1550 pages -> 24 800). The 1550-page thesis open was still answering
`more-work` when the 300 s wall ran out and failed at 314 s with `continuations=28450/24800` (r77 `suite-document.log`). It is (a): a total-work cap
(turn count or wall) is not a stall detector. (b), the open's cost, is a separate matter (below).

## Zero-progress detection already exists, in the guest

`⚛️reactor/📨️pending/⏱️command-stall/🦀️.rs`: every turn of a retained command is costed (`CommandTurnLedger`: silent AND fuel + four retained counters all
zero = quiet); `COMMAND_IDLE_TURN_LIMIT` (16 384) consecutive quiet turns fault the command as `plugin.command-stalled` (the shell localises it,
`isCommandStalledFaultV1`). That is the progress-based stall window, owned by the side that can see the work. The renderer's wall cap duplicated it badly
and killed healthy work. So the clean fix needs NO new wire field for (a): the host defers to the guest's own zero-progress fault, and keeps the ceiling
and wall only for guests that do not claim work.

Decision on a new wire counter: not added. `turn-result.fuel-used` (WIT `reactor.wit` record `turn-result`) is already the guest's per-turn work counter on
the schema; the renderer simply dropped it. A done/total counter from the reserved import job (`👷️job/🏛️reserved`, `applied_progress` cursors) would
cross the kernel receipt/return-content framing, WIT, bridge, shard frames and mock guests (~15 files, hash-pinned fixtures) and cannot be verified
without the wasm build; it is listed as the follow-up, with a known total, to turn the work bar determinate.

## Fix (TS only; no Rust change; no wasm rebuild needed)

- `🔁️turn-settle/🟦️.ts`: `commandIngressDrainContinuesV1` + `COMMAND_INGRESS_IDLE_WALL_MS`. `more-work` is never cut by a clock; other statuses pay ceiling
  AND wall; `command-complete` ends it. Unowned, fault and `importSignal` cancellation unchanged.
- `🚚️handle-turn-drive/🟦️.ts`: loop uses the helper; shared wall constant; the drain tracks `progress` (pages offered of total, then cumulative
  `fuelUsed`) and hands it to the stall watch.
- `🪝️wire-codec/🟦️.ts`: `WireTurnResult.fuelUsed` decoded from the wire's `fuel-used`.
- `⏱️command-stall/🟦️.ts` + `🔣️.json`: `CommandStallLabelV1.progress`, `CommandStallProgressV1`, `commandStallProgressTextV1`, labels en and de.
- `🏛️ShellHost/🟦️.tsx`: the stall band row (already carrying the cancel control) renders a `<progress>` (determinate for pages, indeterminate with the
  work counter in its accessible name for work). Cancellation stays the existing row button plus `importSignal`.
- `🟦️.tsx` (PluginRuntime): export + test-dependency wiring.
- Laws: `🧪️tests/📯️typed-operation-completion/🟦️.tsx` (drain predicate, thesis case) and `🧪️tests/⏱️command-stall/🟦️.ts` (progress text en/de, live read of a
  reported stall's progress).

## Evidence

- `repo test-file` on `🧪️tests/⏱️command-stall/🟦️.ts`: 11 passed.
- `repo test-file` on `🧪️tests/🔌️plugin-runtime-suite/🟦️.tsx`: 159 passed, 2 failed. The new law passes. The 2 failures are in surface-refresh and
  local-interaction tests ("hands unfinished actor work to the drain after projecting a retained refresh", "publishes an asynchronous dispatch picked up
  by a local-interaction query"), in files this change does not touch (`module-loader` is modified in the tree by another change); not investigated.
- Live: own dev host on 6283 (stopped afterwards), `sweep-document.ts large-en` (log `🗑️generated/r78-large3.log`, r77-staged wasm). Two earlier
  attempts lost the Chromium driver after 4 and 14 s (`browser disconnected`, unrelated). Third attempt: "open the bachelor thesis" PASSED after 510 s
  (r77: failed at 314 s), notice `file-opened`, and `progressHistory` now holds bars: `Working: 103,384,810 work units done` ... rising each second
  (r77: `bars: []`). So `fuel-used` reaches the renderer and the cap no longer fires.

## Open issues found

- The open still takes ~510 s on this loaded host (r77-staged wasm): the performance question (b) is real and unaddressed here.
- The first bar sample is at 375 s; `bars` was empty for the first 375 s. Either the main thread did not repaint during page offering or the band
  appears late; the 1 s sampler produced no samples in between, which points at a long main-thread block (CLAUDE: must not freeze). Needs a trace.
- The next verdict "thesis publishes its Page canvas and first thumbnail" FAILED (lists 65 pages, frame `544x942`); separate from the open.
- Determinate work bar needs the guest-side done/total counter (wire + wasm rebuild), see above.

## Follow-up: the 2 plugin-runtime-suite failures were not caused by the drain change

Reproduced: `repo test-file` on `🧪️tests/🔌️plugin-runtime-suite/🟦️.tsx` gave 159 pass / 2 fail. Neither test (`🧪️tests/🔂️settle-continuations`,
`🧪️tests/📯️typed-operation-completion`) touches `commandIngressDrainContinuesV1`, and the module-loader is unmodified against HEAD. Both are
HEAD-vs-HEAD drift: tests landed in commit 766 against product behaviour that commit 767 did not (fully) carry.

1. "hands unfinished actor work to the drain after projecting a retained refresh": the test passes a 5th argument (`drainTypedOperations`) to
   `createRefreshUi` and expects `project` then `drain` when the last refresh settle answers `more-work` (fixture `operationHandoff`). The product
   `createRefreshUi` had 4 parameters and never drained. Product was wrong (a refresh that left the actor in `more-work` waited for an unrelated
   later invocation). Fix: `🧩️module-loader/🟦️.ts` `createRefreshUi(..., drainTypedOperations)` records `unfinished` from the last settle's status and,
   after projecting the response, schedules `void drainTypedOperations(instanceId)` (same fire-and-forget convention as the other `more-work` handoffs);
   `loadPluginModule` passes `turns.drainTypedOperations`.
2. "publishes an asynchronous dispatch picked up by a local-interaction query": after commit 767 split reply and unsolicited effects, the command
   path did `pendingTurnEffects.set(instanceId, [...partition.reply])`, leaving an empty array parked for every command whose effects were all
   unsolicited. The law requires nothing parked (`undefined`). Product was wrong. Fix: `🚚️handle-turn-drive/🟦️.ts` sets only a non-empty reply and
   deletes the entry otherwise.

No test was changed. Results: plugin-runtime-suite 161 passed (includes the typed-operation-completion laws incl. the new drain-predicate law; that
file is registered into the suite and has no standalone entry, `test-file` reports 0 run for it alone); `🧪️tests/⏱️command-stall/🟦️.ts` 11 passed.
