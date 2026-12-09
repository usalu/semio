# TC3 result (12/07)

## Problem A: typecheck gate (TC3a, stage /Users/ueli/semio-wave-sp/1207/TC3/a)
Verdict: a REPORTING bug, not a gate bug. In land-B124736.json the typecheck rows (verdict "caused") hold the stage-caused errors, e.g. results[1]: land/gates (179,21) TS2339 'rustBaselineV1' missing, rust-change/fanout 'fanout' missing, readyStageCommandV1 not exported. judgeTypecheck (land/gates/tsx, ts file) only sent split.warnings (the live-red lines) to notice(); the refused/unverified lines were only stored in the gate detail. So the console showed only "not caused by this stage" lines followed by "typecheck: FAILED".
Fix: judgeTypecheck now notices every line of split.lines (stage-caused first, then the live-red warnings). Red: new assertion in baseline/tests/typecheck (mixed case: notes contain the caused row) 1 fail; green 18 pass plus unverified test 7 pass. Precheck OK, queued at line 8.
The RX3a refusal itself was right: the stage causes real errors (gates uses rustBaselineV1/baseline option that the rust-change module of that cumulative run lacks, i.e. a dependency order issue of RX3a on the rust-change stages), re-run it after those.

## Problem B: live type-error debt (TC3b, stage /Users/ueli/semio-wave-sp/1207/TC3/b, 16 test files)
Exact errors (27) got with repo typecheck --local --no-importers on the five test dirs. Fixes, no casts to any:
- fetch mocks lack Bun's preconnect (fleet client test, sealed test): Object.assign(fn,{preconnect:()=>{}}), dropped the cast.
- scopes: tuple map; store-writer: latestText helper (string, was a sqlite union); stage-completion: baseline narrowed with !; stage-plan: typed sqlite query; backoff-inodes: abort listener wraps resolve.
- host-capacity: HostWaiterV1/HostGrantV1 now require startMs (memory-fit, shrink, unsatisfiable, tests/index); withBuildCapacityV1 returns T|Joined (sealed-read, light-cargo narrow with "kind" in, phases checks typeof number); retry-position typed read and compare direction; fanout world() takes the JSON optional counts.
Proof: repo stage typecheck: passed, 16 files, 0 errors. repo stage test of the 16 files: 11 files green; memory-fit (2), shrink (4), unsatisfiable (7), host-capacity index (1), stage-completion (1) still have BEHAVIOUR reds, identical test names and counts on a control run of the unchanged live copies (stage TC3z), so they are live reds (host-capacity floor/policy numbers, 5782 vs 4554 MB; readiness completion), not caused by this stage. Those need their policy owners; the land baseline treats them as live reds. Precheck OK, queued at line 9.
Open: the 11 "errors elsewhere" of the stage typecheck are outside these dirs and not analysed.
