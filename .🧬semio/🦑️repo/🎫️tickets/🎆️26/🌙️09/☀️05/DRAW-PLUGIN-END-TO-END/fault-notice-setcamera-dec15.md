# Declared-fault notice tests and the wedged setCamera tick (Dec 15)

## 1. 14 failing "declared fault ... notice origin" tests

Root cause: the tests were stale, not the implementation or the fixture. `faultRefusalDetailV1` (`ShellHost/🎯️input-ledger`) deliberately keeps the fault message next to its code (`code: message`, covered by `🧪️tests/🧾️fault-refusal-detail`), and both dispatch routes attribute it that way for a declared fault (`appFaultNoticeV1` match). The seven origins of the neutral fixture (`user`, `tutorial`, `replay` notify; `gesture`, `guest`, `tick`, `agent` stay silent) already behaved correctly: only the refusal `detail` assertion expected the bare code `sample.frame.invalid`. The 7 "declared" and 7 "direct guest" tests now expect `sample.frame.invalid: invalid frame`. The notice counts per origin are unchanged and still validated by the independent Ajv oracle.

## 2. setCamera tick wedged for 30 s as `completion-unconfirmed`

Findings in the shell settle path (`awaitOperationSettle`, `OPERATION_SETTLE_WATCHDOG_MS = 30 s`):

1. Late registration (lost completion). `dispatchProgramAction` registered its waiter only AFTER `await applyHostEffects(...)`. Until then a completion that arrived was parked in a 64-entry FIFO ring shared by every instance. Under load (snapshot read / ui-refresh lane pressure make `applyHostEffects` slow) a camera tick flood publishes more than 64 completions, evicts the parked one, and the late waiter then waits the full 30 s watchdog and is refused as `completion-unconfirmed`. Fix: the waiter is registered the moment the admitting reply names the operation, before host effects, so the completion resolves the registered waiter and never touches the ring.
2. No latest-wins for passive ticks. A tick that settled `interactive-job.stale` was rerun (up to 8 times, serialized behind the per-instance stale lane) even when a newer tick already carried a newer absolute camera: it waited behind, and could overwrite, the newer view, and each wait could burn its own 30 s. Fix: a `tick`-origin `setCamera` is latest-wins per program instance and verb. Beginning a tick aborts the previous tick's wait; the older input ends in the ledger as `superseded` (by the newer input sequence) and is neither rerun nor refused. The aborted wait frees its waiter slot and watchdog timer immediately, so a superseded tick cannot exhaust the 32 waiter slots. User and gesture `setCamera` inputs are never superseded.
3. The settle logic lived inline in a React hook and was untestable; it is now `createOperationSettleV1` and `createOperationTickLanesV1` in `ShellHost/🏁️operation-settle`.

Not changed: the undo/redo stale fix in program-dispatch is kept (history verbs never rerun). The guest-side (Rust) latest-wins publication and the contributor-instance completion subscription (settles only for a current receiver) were read but not changed; no live browser stress run (`backspace-undo-stress-dec15.sh`) was done, so the 30 s wedge is proven by unit reproduction of the ring eviction, not by a served-build reproduction.

## Files
- `🧱️elements/🏛️ShellHost/🏁️operation-settle/🟦️.ts` (settle unit, tick lanes)
- `🧱️elements/🏛️ShellHost/🧩️shell-core-state/🟦️.ts` (uses the unit; `awaitOperationSettle` takes an abort signal)
- `🧱️elements/🏛️ShellHost/🖱️shell-actions/🟦️.ts` and `🧭️input-funnel/🟦️.ts` (`superseded` outcome plumbing)
- `🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts` (early registration, supersession)
- `🧪️tests/🏁️operation-fault-settle/🟦️.ts` (detail fix, registration order, tick laws)
- `🧪️tests/🏁️operation-settle-waiters/🟦️.ts` and `🔣️.json` (new: ring flood, abort, watchdog, slots, lanes; Ajv-validated fixture)

## Results
- `repo test-file` operation-fault-settle: 35 pass, 0 fail (was 15 pass, 14 fail before this change, 29 tests).
- `repo test-file` operation-settle-waiters: 9 pass, 0 fail.
- The vitest `🧭️command-funnel` suite could not be loaded by `repo test-file` (unrelated Vitest config load failure in the snapshot); it asserts `awaitOperationSettle` is called once, which still holds.
