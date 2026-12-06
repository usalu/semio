ready to land: SI1d (17 files, after JH1b) and LT2b (16 files, after SI1d), both queued, HOLD-RS43 removed; precheck OK for JH1b, SI1d, LC1c, BS1, LT2b, FX7.

# RS43 (12/05): SI1c -> SI1d, LT2a -> LT2b

## SI1d (restage onto live)
- Live moved `executeCapturedBuildSourceV1` from `🚪️command/🟦️.ts` to `🚪️command/🏃️execute/🟦️.ts`. The two phase wraps (`command.child`, `source.snapshot.materialize`) now live there (base = live bytes); `🚪️command/🟦️.ts` is dropped from the stage.
- Tests that read or evaluate the moved function: command test (structure test reads the execute file; the old live test of the same file was already red on live because it looked up the function in the old file; now reads the execute file and gets a `profilePhaseV1` port), `⌨️command/🧪️tests` (two evaluated-function tests, `profilePhaseV1` port; red without), `⏱️profile/📊️cpu/🧪️tests` (port).
- Door json: base moved from live to JH1b's tree (JH1b adds `job`; LT2 builds on it), SI1's ended/idle texts merged on top.
- Liveness test fix: the old liveness test did not inject `state`, so the default `profilePhaseStateV1` read the process-global profile; once an earlier test in the file had run a phase it answered "ended" and the idle text replaced the plain text. The test now passes `state: () => ({ended:false})`.
- Heartbeat truth, bounded collector walk, rust gate door containment: unchanged (hunks apply on live).

## LT2b
- Same-path files rebased onto SI1d trees (door ts, json, schema, door test): base = SI1d tree, tree = SI1d + LT2 (git merge-file, clean).
- Coordinator blocker: `📸️snapshot/🚪️door/🟦️.ts` read the removed `doorPolicy.light`. New export `buildDoorTakesLightV1(operation)` in the door (catalogue class `light` + bound `entry`), used by the door's own route planning and by `snapshotAdmitsFirstV1`. The snapshot door file is based on live; SC1s1b changes in that file are disjoint hunks (merge applies either order), so LT2b is not chained after SC1s1b/SC3s3b. SC3s3 (old SC3/s3 tree) still holds the older text of the whole file including the `light` read: RS44 must rebase SC3s3b onto this file (LT2b's tree) and put LT2b in its `after`.
- `after` rewrites: LC1c, BS1 -> SI1d; FX7 -> LT2b; LC1/FX7 stage.json updated too.

## Proof (overlay boot-RS43 = live + JH1b + SI1d + LT2b, nice 15, transpiler cache off, direct bun --timeout 120000, pinned python 3.14.4; deleted)
- door 15 pass (0 fail) with the full chain, needs 5, snapshot 41, profile 16, cpu 5, disk-recovery 34, rust-change 24, command 3, `⌨️command` 11, admission 7, land 76/83: all 0 fail.
- Not mine: sealed trampoline "kernel table" (graph-pinned, FX7 fixes), startup law first row (FX7).
- Stage-restricted tsc over the 23 TS files of both stages: 0 errors in them (3 elsewhere in the overlay: manifest app-definition, cut, graph discovery; none touched).
- Before: tsc flagged `light` in the snapshot door (TS2339). No live file touched.
