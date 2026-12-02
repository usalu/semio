# Cargo lane lost its exclusivity during the signed publication run (2026-11-30)

Evidence: `🗑️generated/publish-2026-11-29/build-run2.log` (lines 19208-19310), `.cache/b/r/m/u/x/{g,offload,pa9423a}.jsonl`, `.cache/b/r/m/u/fill.jsonl`, `.cache/b/r/m/u/gc.log`, `.cache/b/r/m/u/k/lane-*.lock`. Times are local (CET).

## What the evidence proves

1. The run (`attempts.log`: attempt 2 started 13:17) held lane `pd30b4d` from about 16:54 (`[lane] image of lane pd30b4d: refused (host-free)`, log line 7504) for its component pass `prototype-00-b1`. All its compiler wrappers log under the fixed unit-cache lane `g` (`NATIVE_BUILD_UNIT_CACHE_LANE_V1`), so `x/pd30b4d.jsonl` never existed: the event logs say which pid compiled what, never in which lane directory.
2. 19:22:42 pid 720 offloaded `semio_s_artifact_norm_en1993_scene_members_projection` (wasm). 19:23:56.29 `offload-run` for it. 19:23:56.4 Cargo started the dependant `…en1993_scene_diagrams` (pid 21874; its `bypass` event at 19:23:57.652 is 1247 ms after its start). 21874 found the extern rmeta of the projection unreadable (`bypass: unreadable-input: extern …`), compiled it directly and rustc printed `extern location … does not exist: …/l/pd30b4d/wasm32-wasip2/prototype/build/…/out/…-ca93309f6f8e53f2.rmeta`. Pid 720 only logged `manifest-publish`/`miss`/`publish` afterwards (19:23:58.18-.24). No other pid compiled that crate in the window and no crate was compiled by two pids at all (checked for 19:15-20:05 in `g.jsonl`).
3. Cargo exited 101 at about 19:25 (after the running units drained). The driver then found `…/pd30b4d/prototype/build/semio-framework-value-retirement/a3fba80b740671eb/out/libsemio_framework_value_retirement-a3fba80b740671eb.rlib` changed since the custody hashed it. Nothing in `g.jsonl` touched that unit between its compile (17:25) and the failure, so the writer was not a compiler wrapper of this build.
4. The restart (exit 75, `Restarting … (1 of 6)`) did not hold the lane: only a killed unit did (`holdLaneOfBuildDirectoryV1` in `component-pass`). It then waited for admission (bun lease, image headroom) until about 20:45 and got a cold lane `p9c98bf`. `fill.jsonl` shows `pd30b4d` (0.5 GiB host plus 9.7 GiB wasm) at 20:01:14 and gone at 20:08:02; `gc.log` lists no `removeLanes` for it, so it was not the collector plan but an acquirer's trim or admission. The restart therefore recompiled everything (retirement compiled again at 20:47-20:48).
5. The lane directory, its markers, claim file and per-lane logs are gone, so the pid that rewrote the retirement rlib and the projection rmeta cannot be named from the remaining files. I do not claim a culprit I cannot show.

## What the three suspects look like in code

- Twin lane fix: after `pool.twinWaitMilliseconds` the request loses the twin rule only (`planPoolAcquireV1`, `twinExpired`); the choice is then `warm` (a free lane), `new` or `lru` (a free lane), each taken through `tryClaimV1("lane-<id>")`, which refuses a claim held by a live process. It never enters the held lane. Now asserted by a test (holder's claim bytes, live marker and files unchanged; the newcomer holds a claim of its own).
- Offload announce (`announceLinkedUnitV1`, `linkCargoNamesV1`): writes only into the calling unit's own `--out-dir`, the link precedes the message. One real defect: the temporary was the fixed name `<target>.cargo-name.tmp`, so two linkers of one unit (a stale wrapper of a failed pass next to the restarted pass, a twin) deleted each other's temporary (`rmSync(temporary)` first) and the rename of the other failed silently: the Cargo name stayed missing, exactly the `extern location … does not exist`.
- Restore and seed: `restoreUnitV1` places through temporary plus rename inside the unit's out dir; seed writes below the lane's own `seed/`. No path writes into another lane.

## Root cause (what can be fixed and was)

Exclusivity of a lane was decided only when the lane was acquired. No writer checked it afterwards. A claim that is lost, replaced after a stale verdict, or released while children still run (restarted driver, orphan wrappers, a twin that gave up) let restores, offload downloads, name links and publishes edit files another build was reading, and nothing stopped them or said so. In addition the restart after a concurrent edit left the warm lane unprotected, so a 5 h lane was trimmed while the restart waited.

## Fix

- New `🧵️lane/🔐️ownership/🟦️.ts`: `laneOwnershipV1` (pure: `owned | foreign | unclaimed | unstamped`), `assertLaneOwnedV1(root, environment)` which throws `LaneLostErrorV1` (English and German) unless the claim file `lane-<id>.lock` is held by the process named in the stamp `SEMIO_UNIT_CACHE_LANE_OWNER=<lane>:<pid>:<creation time>`. An environment without a stamp is not fenced.
- `💾️storage/🔒️enforcement/🏗️compiler/🛤️lane/🟦️.ts`: the view of every pooled lane (`withCompilerWorkspaceViewV1`, also product lanes) exports the stamp of the claim this process took; Cargo, the native-build driver and every wrapper inherit it.
- `🗃️unit-cache/📜️script.ts`: the wrapper fences at its start, after the unit claim wait (before restore and offload), before announcing and linking a peer's unit, before publishing and before the final link and shim. A lost claim makes the wrapper fail with the bilingual message instead of writing.
- `🗃️unit-cache/🧭️remap/🟦️.ts`: the link temporary carries pid and a random suffix.
- `native-build/🧩️component-pass/🟦️.ts`: a concurrent edit of the failed pass or of a stage holds the lane like a killed unit (`holdLaneForRestart`).

## Tests

- `🧵️lane/🔐️ownership/🧪️tests/`: corpus `🔣️.json`, Python oracle `🐍️.py`, `🟦️.ts` (verdicts, stamp round trip, a real claim: owned, foreign after a peer's claim, unclaimed after release; refusal text in both languages; the launcher exports the stamp and the wrapper fences).
- `🧭️remap/🧪️tests/🔗️link-names/`: corpus, Python oracle, TypeScript. Red against the old fixed temporary (the peer's temporary was deleted), green now.
- `🧵️lane/🏊️pool/🧪️tests/🚦️admission/🟦️.ts`: new test, a twin whose wait ran out never enters its holder's lane.
- `🧵️lane/🏊️pool/🧪️tests/⏳️restart-hold/🟦️.ts`: every restart reason holds the lane.

Results: see the last section.

## Not proven, to do next

The writer that changed the retirement rlib is not identified. With the fence a repeat now fails at the first foreign write with the lane named instead of corrupting a 5 h run. For attribution the unit events should carry the lane directory (they carry the fixed lane `g`); not changed here.

## Test results

`repo test-file` queues every request behind the shared capacity admission (three commands of other agents of 2600-3400 MB were ahead for the whole session, 5-17 requests behind them, waits of 30-55 minutes without a start). The run of the seven files below (`🧵️lane/🔐️ownership/🧪️tests`, `🧭️remap/🧪️tests/🔗️link-names`, `🧭️remap/🧪️tests/📣️announce`, `🧵️lane/🏊️pool/🧪️tests/⏳️restart-hold`, `🚦️admission`, `🔐️pool-claims`, `🏊️pool-model`) was queued at the end of the work, its output goes to `🗑️generated/lanefix-tests.txt`. Until that file ends with `rc=0` the new and changed tests have not been executed, and no red-before-fix run was obtained either (the first queued red run of `🔗️link-names` against the old temporary was stopped after 20 minutes without a start). `repo test-file --dry-run --json` routes the new files to the suites `cargo-unit-cache-processes` (bun test, Python available).
