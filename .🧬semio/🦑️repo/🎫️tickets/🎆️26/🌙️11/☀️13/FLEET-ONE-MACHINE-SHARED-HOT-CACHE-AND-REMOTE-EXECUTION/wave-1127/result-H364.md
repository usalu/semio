ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H364/H336 (repaired H336, supersedes MY/H336/stage; gate check pending (train)); land H336 alone, no ordering needs. Second item H332: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H364/H332 (only a stale base, typecheck/🟦️.ts, 3-way merged clean 08:52; the tests red is live-red).

# H364 repair partner of train B

## H336 (08:22 red: typecheck 8 errors)
Cause: stage written against an older live; the hot volume is NOT a leftover (rev 4 keeps the decision module 🤫️hot-volume, only the volume/pin parts are gone), the errors were real type faults of the stage plus one live test that still used the removed pressure flag. Fixes in MY/H364/H336 (copy of the stage, suites json 3-way merged on current live):
- cas/🗃️store: `export {casRootV1} from` re-exported but did not bind the name used at line 62: now imports it and re-exports it.
- run-record test: `row.alive` is `never[]` in the first fixture row: cast to `readonly number[]`.
- hot-volume: literal results widened to string kinds: helper `unknown()` and `Object.freeze<HotVolumeFactsV1>`.
- cas/volume: `silence` option typed as the parameters of the real silence function returning `Promise<unknown>` (live signature has phase and hooks and returns facts).
- workspace-cleanup/driver-writers test (staged now, live file, was not in the stage): two guard calls used `status:"open",pressure:true`; open tickets are never cleared (rev 1 intent), so the sweep actor on a live-writer ticket is exercised as `status:"closed"`.
- Earlier red items in the 08:22 line (suite-law build-route-table capabilities-differ, tests: roster module not found, sidecar ready test) did not recur: source-names now resolves its roster import on live, and the build/suites file passes 12/12 on live alone.
Proof: `repo land check --lane=H364 MY/H364/H336` (applies nothing): final run all gates passed (typecheck 68.9 s, suite-law 14.6 s, tests 360 s, limits, dangling, debug-lines); log W/🗑️generated/H364/check-H336b.txt (check-H336.txt is the run with one typecheck error left). Stage bases hashed against live after: 0 stale.

## H332 (08:21 red: tests gate native-build only)
Verdict: LIVE-RED / local environment, not stage-caused. The failing set of the stage run (9 tests: compiler custody, 3 actual Cargo, deliverables, provenance...) is a subset of the 10 failing on live alone (H359's live-native-build-test.txt). All fail with 'Selected Cargo compiler path exceeds 256 characters' because a run on this machine puts the sandbox below /private/var/folders/.../T/st/... (the incremental object path reaches 256+). The stage touches none of that. One stale base appeared at 08:51 (typecheck/🟦️.ts landed): 3-way merged clean in MY/H364/H332, 0 stale now, typecheck/suite-law/limits passed in H359's run: use MY/H364/H332. Needs a worker with a short TMPDIR or H363's baseline gate; fix candidate for the env red (not done, outside both stages): shorten the scratch parent for native-build tests.
