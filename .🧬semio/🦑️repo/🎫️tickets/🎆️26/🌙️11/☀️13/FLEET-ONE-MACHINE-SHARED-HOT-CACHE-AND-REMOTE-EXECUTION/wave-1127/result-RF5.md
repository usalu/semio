ready to land: TG5 (head), FS1b, SR2k queued right after AP1c2 AP1d2 RP1e CH1b (precheck OK for all three, TG6 OK)

# Lane RF5 (12/07): FS1b, SR2k, TG5 requeued after refusals-B211439

Per-stage proofs below ran with `repo stage typecheck|test <stage>` (warm overlay, own stage only) through `proof-slot.sh RF5`.

## FS1b (/Users/ueli/semio-wave-sp/1203/FS1/stage)
- Cause 1, typecheck TS2769 in `land/overlay/volume/tests`: the python oracle rows were typed `next:string`, `landOverlayVolumeNextV1` returns `LandOverlayVolumeStepV1` and `expect(...).toBe(row.next)` wants the same type. Fix: row type is `next:LandOverlayVolumeStepV1` (type import added).
- Cause 2 (the real one for the cumulative typecheck, 14 more errors in `land/flow`): the staged `land/🟦️.ts` and `land/overlay/🟦️.ts` were older than live and dropped live's `landPresentV1` export; rebased both (3-way merge, clean) and refreshed bases.
- Suite-law (platforms): not FS1b. FS1b alone: platforms test 8 pass. The failure came from SR2k (below). `build/suites` test red (`🪶️bounded/tests` unrouted) is red on live too.
- Proof: stage typecheck passed, stage test (volume tests + platforms law) passed.
- Queue: head+5 (`... CH1b TG5 FS1b SR2k`), no deps.

## SR2k (/Users/ueli/semio-wave-sp/1206/RS75/SR2k, 77 files)
Not collateral for suite-law and tests; its own stale bases were the cause. 8 of its files were older than live (suites json, store, closures, ingress configuration, observation, graph authority, door tests, README).
- Rebased all 8 (3-way); the Store file conflicted with live's `caller` signature rework: took live's signatures minus `requireCurrentRepositoryCacheStoreV1` (that removal is the stage's purpose). Bases refreshed.
- Suite-law cause: the stale `build/suites` json declared `build-scheduler` (win32, no cause), `build-nx-tool`, `build-sealed` with old causes; the merge with live's json fixes it. Platforms test now passes on the stage.
- "tests caused by this stage" were tests the stage rewrote while the same test was already red on live under a different title (gate compares by test title), root cause live's graph and cargo refactors (graph authority now reads `📋️sources/🔣️.json`, host `implementationRows` became `readGraphImplementationRowsV1`, revision module split, `Cargo reader` message wrapper). Fixed the stage tests instead of renaming them back:
  - `selection/configuration/tests`: expected message now `Bounded physical Cargo reader Source required` (was red on live 13/18, stage 17 pass 0 fail).
  - `inputs/storage/tests/closure`: graph paths from the sources json, host rows from `readGraphImplementationRowsV1` (2 pass).
  - `inputs/data/tests`: roster from sources json, revision pieces from the `revision` and `source-analyses` components (9 pass; was 7 red on live).
- Left alone: `headroom/closures/tests` ("fixture:isolated-test remains active"): the host memory warden SIGKILLed the test under load (also 750 s over budget on live). Environmental, red on live too.
- `typecheck` of all stage files: passed. Platforms law: passed. `build/suites` law: only the live-red unrouted `🪶️bounded` file.
- Queue: after FS1b, no deps. Open: LR2b (`dep SR2k`) now precheck-conflicts on `🗂️suites`; its owner must restage on SR2k's json.

## TG5 (/Users/ueli/semio-wave-sp/1206/TG5) and TG6
- Cause of the rollback: only `land/gates/🟦️.ts` had drifted on live. The "chain-conflict with TY1i" is the wrong direction: TY1i's base for `🛂️capacity/🟦️.ts` and its test is exactly TG5's result (`d50dce36`, `cbd1a17d`), so TY1i is built on TG5.
- Fix: gates rebased on live (3-way, clean), base refreshed; TG6 gates re-derived on the new TG5 result (its base now the new TG5 gates digest) so the chain stays consistent. TY1i got dep `TG5` (queue line edited in place; its own other drifts, typecheck/tests/command/catalog, are TY1i's owner's).
- Proof TG5 alone: typecheck passed, tests 3+7+78+4 pass; only failures are the live reds `declaration scanner` and `DECLARATION DRIFT LAW` (same two on live) and the AMBIENT LAW test, which flips between runs under load (red on TG5 alone once, green on TG5+TG6 once, then reversed).
- Proof TG5+TG6 chain (scratch combined stage): typecheck passed; same live reds only.
- Queue: TG5 first of my three, TG6 stays at its place with dep TG5 (precheck OK).

## Queue state after my write
`AP1c2 AP1d2 RP1e CH1b TG5 FS1b SR2k SF1b ...` (AP1a2 is the running solo, not in the queue). Precheck: TG5 OK, FS1b OK, SR2k OK, TG6 OK, TY1i OK, N7h OK, RT1h OK; LR2b conflict:suites (above), AW1b chain-conflict:tests@H445A0q (not mine).

## Risks
- If a landing batch again mixes SR2k with stages that edit the same files (N7h, AW1b), land --rebase merges them; N7h was stale on live before.
- Gate infrastructure: the live-verdict baseline is keyed by test title, so a rewritten but still red test is judged "caused by this stage". Not changed here.

## Follow-up (after B005618 refused TG5 as stale)
- Cause: live's `🛂️capacity/🟦️.ts` and its test changed again (live now sizes the typecheck gate from the learned host estimate store: `sizeGateRequestV1`, `learn`), and `land/gates` moved once more.
- Fix, TG5: 3-way merge; the one real conflict (the request in `withTypecheckCompilerCapacityV1`) resolved by keeping live's learned sizing and adding TG5's point: `priority:hostEnvironmentPriorityV1(environment)??"batch"` plus its import. Bases refreshed on live.
- TG6: gates re-derived on the new TG5 gates, clean.
- Proof (foreground, one file at a time): stage typecheck passed; capacity test, typecheck-progress test and land tests all rc 0.
- Queue: `TG5` is first (AP1d2 has already left the queue); precheck TG5 OK, TG6 OK, FS1b OK. SR2k is in the running batch B005939-era START, not in the queue.
- TY1i NOT re-derived: its capacity file conflicts with live (it sizes with `fixedMegabytes:megabytes`, live learns sizes) and its help fixture conflicts with live's `--strict`/`--root` texts. Left unchanged in its stage; precheck says `chain-conflict:capacity@TG5`, `help@A1n`. The TY1i owner must restage its sizing on live's `sizeGateRequestV1` path on top of TG5.
