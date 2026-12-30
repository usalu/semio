# Archive poll continuation

`🧰️framework/🔨️modules/🧾️app-channel/🗃️archive-load-host/🟦️.ts::nextArchivePollTurnV1` now uses the shared `hostContinuations.yieldContinuation()` for a poll after observed progress. A poll without progress still waits through the existing unthrottled 32 ms timer. This is a scheduling correction; no end-to-end speed measurement is claimed.

The language-neutral `🧬️schema/poll-turn.json` and `🧫️fixtures/poll-turn.json` describe both routes. The adjacent `🧪️tests/poll-turn.test.ts` captures actual host scheduler ports without waiting for wall time. It failed before the production change with timer delay 0 rather than the continuation queue, then passed with 1 test and 6 assertions. AJV independently accepted both cases against the schema. Focused command:

```sh
repo tools exec --light bun -- test './🧰️framework/🔨️modules/🧾️app-channel/🗃️archive-load-host/🧪️tests/poll-turn.test.ts'
```

The separate existing `🧾️app-channel/🧪️tests/📦️archive-copy/🟦️.ts` suite returned 2 pass and 3 fail: two expect bigint operation identities where the live host returns numbers, and one expects `DocumentArchiveFaultError` while the existing read path throws `Error`. These do not exercise the changed scheduler and were not altered.

The archive-transfer driver now derives `advanced` from the current status alone. A real-driver fixture admits a numbered load, reports progress, receives a refused cancellation, verifies a 32 ms delayed turn, then polls ready and acknowledges. Before the fix it observed the stale continuation; afterward it passed; the fixture now passes 1 test / 5 assertions and shares the real immediate queue safely with other tests. AJV validates its neutral fixture. Focused command:

```sh
repo tools exec --light bun -- test './🧰️framework/🔨️modules/🧾️app-channel/🧳️archive-transfer/🧪️tests/poll-progress.test.ts'
```

The typed read-fault fix landed concurrently and its filtered test now passes; the two prior bigint expectation mismatches were not changed or rerun. No retained or pinned copies were modified and no browser or native build was run.

## Release preparation

The typed archive-size refusal was restored in the live archive reader and the existing focused contract test passed two assertions. The retained shell overlay now makes its independent progress decision from each current reply and selects the shared continuation on progress. Its three overlay tests passed without modifying the pinned copy. Historical raw-core reopen reports measured 390–847 ms of polling pauses and about 38–51 seconds in replies. The scheduling correction addresses the smaller interval; it has no measured end-to-end speed claim yet. The operation-ID cases are being checked against their separate wire contract.
