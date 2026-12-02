# Browser Cancel swallowed by the command-ingress lane (2026-11-30)

## Root cause (TS shell, not Rust)
The native per-turn tests were right: the guest accepts a listed Cancel. The browser Cancel never reached the guest in time because the shell serialised it behind the operation it stops.

- A Restock runs under `serializeCommandIngressForActor(actorId, ...)` (`PluginRuntime/🧵️turn-dispatch`). While the operation drains, the lane holder is the Restock command itself, then its draining `settlePluginTurn` (`🔁️turn-settle`), or a reserved-job drive (`🚚️handle-turn-drive`). Each progress patch leaves acknowledgements owed, and `settleYieldsToQueuedCommandV1(ingressOwed, queued)` only yields the lane when nothing is owed, so the settle never handed the lane back.
- The Cancel (`cancelTypedOperation`, a normal command through `runQueuedTurn`) queued on that same lane. Measured (probe, en, reveal delay 0): Cancel queued at +0 ms with 3 calls ahead, lane holder busy about 1.5 s with a thunk that is not a plain command, the Cancel thunk ran about 1.1 s after Enter, after the publish had committed. It was a benign no-op ("already finished"), hence 12 kinds and no fault.
- Not the cause (ruled out): wrong operation id or generation (the decode and `dispatch_operation_cancellation` were never reached late, the identity matches), the browser-actor mailbox and worker turn lane (that path is not used by this app, it runs through the shard turn scheduler), a stale control.

## Fix
Admit the cancellation beside the lane holder instead of behind it, executed inside the lane the holder already owns, at the holder's own step boundaries:
- `🧵️turn-dispatch/🟦️.ts`: `serializeCommandIngressForActor` counts holders and flushes admitted calls when a holder releases; new `runBesideCommandIngressV1` (admit, `null` when nothing holds the lane) and `drainIngressBoundaryRunsV1` (run admitted calls in arrival order).
- `🔁️turn-settle/🟦️.ts`: `settlePluginTurn` drains at the end of every continuation (the draining settle cannot yield while acknowledgements are owed, so the cancel runs inline instead).
- `🚚️handle-turn-drive/🟦️.ts`: `cancelTypedOperation` commands go through `runCommandIngress` (beside when a holder exists, else the normal lane, typed-operation adoption off for it); drains before each reserved-job step and at each command continuation.
All under `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/`. No assertion was changed, no debug remains.

## Verification (host 6081, hub build 17, TS served from source)
- probe (en): before 1 row, after 1 row (was 12).
- `journey-operations.ts` de: 7/7.
- en: first run 6/7 (cancel step lost the race, 12 kinds), immediate rerun 7/7. Two earlier en attempts were lost to the browser process dying under memory pressure (infrastructure, not the change).
- No wasm rebuild needed, no Rust change, no build 18 for this.

## Open items
- The race is not closed completely: a Cancel is delivered at the next settle/continuation boundary, so a Restock that commits inside the same slice still wins (en 1 of 3 runs). A deterministic guarantee needs the guest-side admission order to be tested natively as a law (cancel before publish) and an "already finished" notice for a late Cancel (still not implemented, see section 6 of restock-command-cancel-2026-11-29.md).
- Speculative changes to the browser-actor worker path (mailbox preemption, worker turn lane) were reverted: that path is not used here and the claim was never measured.
- `probe-browser-cancel.ts` is kept as the instrumentation probe (the `[DEBUG]` hooks live only in the probe).
