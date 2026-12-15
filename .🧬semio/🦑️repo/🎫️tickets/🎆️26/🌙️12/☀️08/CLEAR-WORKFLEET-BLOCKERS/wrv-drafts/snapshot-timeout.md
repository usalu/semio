# Snapshot "never settles" test: cause and draft patch (WRV, draft only, nothing applied)

Root: `🧱️module-cut` `settleModuleCutV1` waits `maximumWaitMilliseconds` 120000 with `pauseMilliseconds` 2000 on the REAL clock.
`snapshotRunV1` (📸️snapshot/🟦️.ts line ~680) calls it without `now`/`sleep`, so the injected `ports.sleep` (a no-op in the test `ports()`) and any virtual clock never reach it.
The test keeps the cut torn (`beforeRound` rewrites x.ts each round), so settle spins/waits the full 120 s wall time = the observed 120 s timeout.

## Patch 1 (product, 📸️snapshot/🟦️.ts line 680): forward the ports
Add `...ports.now===undefined?{}:{now:ports.now},...ports.sleep===undefined?{}:{sleep:ports.sleep},` after `say:line=>notice(line),` in the `settleModuleCutV1({...})` call.

## Patch 2 (test, 📸️snapshot/🧪️tests/🟦️.ts line 189-196): virtual clock
In that test: `let at=Date.now();` and pass `{now:()=>at,sleep:async()=>{at+=60000;},notice:...,beforeRound:...}` in `ports(directory,{...})`.
Keep the assertions. If after Patch 1 the settle refusal (code BUILD_SNAPSHOT_MODULE_UNSETTLED, reason "torn") surfaces instead of `consistent-fresh-source-snapshot-required`, then the runner must map it: in the `catch` around settle, when `required`, `throw refuseBuildV1("invalid","snapshot.consistent-fresh-source-snapshot-required")` for `code===BUILD_SNAPSHOT_MODULE_UNSETTLED` and torn-only rows, so both notices ("did not start" en/de) are emitted; decide on first run after VIEW READY.

## Verify
`repo test-file 📸️snapshot/🧪️tests/🟦️.ts` expect 50/0 in seconds; `🧱️module-cut/🧪️tests/🟦️.ts` unchanged.
Not reproduced by running (freeze): cause established by reading (120000 == the observed 120 s).
