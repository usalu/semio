# Archive cancellation wakes a stalled poll

The app-channel host drove a pending/running archive status through a fixed unthrottled 32 ms pause before rechecking the cancellation signal. A newly requested cancel therefore waited out that pause; if it happened while a poll reply was outstanding, the driver added a fresh 32 ms pause after the reply before sending Cancel. The existing guest command and acknowledgement state machine remains authoritative.

`🧾️app-channel/🗃️archive-load-host/🟦️.ts::nextArchivePollTurnV1` now accepts the signal and whether this loop iteration already observed cancellation. A new abort wakes the current stalled pause, removes its listener and cancels its scheduled callback. An already observed abort preserves normal pacing, preventing a running or refused cancel from becoming an unbounded poll loop. Actual progress still yields through the shared continuation scheduler. `🧾️app-channel/🧳️archive-transfer/🟦️.ts::drive` snapshots whether it has requested Cancel before sending the current command and passes that state to the existing pause. No native maintenance, mounted catalog, live store or sealed release source was touched.

The existing neutral schema/fixture `🗃️archive-load-host/🧬️schema/poll-wakeup.json` and `🧫️fixtures/poll-wakeup.json` cover normal pacing, a newly aborted pause, abort during a reply, and an already observed abort. The deterministic timer test `🧪️tests/poll-cancel.test.ts` was red before the change: a simulated abort at 7 ms resolved at 32 ms. It now passes 1 test / 12 assertions, with SQLite independently computing each expected wake time and AJV validating the schema. `🧳️archive-transfer/🧪️tests/cancel-wakeup.test.ts` passes 2 real numbered-host driver tests / 11 assertions: a cancellation during a pause sends exactly one Cancel and continues paced polling through cancelled terminal and ACK; a cancellation during the outstanding reply sends Cancel after that reply without a new pause. The prior focused poll-turn (1/6), poll-progress (1/5) and typed read-fault (1/2, four filtered) checks also pass.

Commands:

```sh
repo tools exec --light bun -- test './🧰️framework/🔨️modules/🧾️app-channel/🗃️archive-load-host/🧪️tests/poll-cancel.test.ts'
repo tools exec --light bun -- test './🧰️framework/🔨️modules/🧾️app-channel/🧳️archive-transfer/🧪️tests/cancel-wakeup.test.ts'
```

This change wakes the host between calls. It does not interrupt a guest command that is already outstanding, prove the native work has retired, eliminate the unbounded synchronous head scan, or establish an end-to-end browser latency improvement. Those require the separate native ownership and scheduling work.

The four focused scheduler and transfer files also pass together in one Bun process (5 tests, 34 assertions). The progress fixture now yields via the real immediate queue rather than replacing the process-wide scheduler port, avoiding cross-test interference; timing decisions still use controlled fake timers.

## Pinned Pages renderer

The actual pinned browser renderer had the same fixed-pause behavior. Its deterministic tests imported the two renderer modules directly and initially recorded three failures. The 7 ms wake happened at 32 ms, an active pause did not send Cancel, and an abort received during a reply timed out rather than sending Cancel immediately after that reply. The existing release locks guarded a two-file narrow update to the renderer. It carries the same wakeup helper and cancellation observation, while preserving the renderer's loop diagnostics and numbered command protocol. The same three tests then passed with 23 assertions, including the SQLite timing oracle. Reapplying the helper was a no-op on the two exact expected outputs. [Before](🗑️generated/release-1226/pinned-cancel-tests/red.log) and [after](🗑️generated/release-1226/pinned-cancel-tests/green.log).
