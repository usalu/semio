ready to land: PY1a2, FX4b, FV2a3, FS2c (holds lifted, precheck OK incl. successors, chain proofs run); not ready: RB1a2 (still held: its repo-native test imports a module only RB1b creates). FX1b and FX11 dropped (already on live).

# RS57 (12/05): restage FX4a, PY1a (+RB1a), FV2a2, FX1b (+FX11), FS2b

Stages live in `/Users/ueli/semio-wave-sp/1205/RS57/<id>`. The precheck (limit 400, 14:3x) prints OK for FV2a3, FV2b2, FX4b, PY1a2, RB1a2, RB1b, FS2c and SP1a.

## Per stage
- **PY1a -> PY1a2** (`PY1b` was already queued as another stage, so the digit suffix). Live had split `verifyToolV1` into `observeToolV1`/`finishToolProbeV1`. The link finding now runs in `finishToolProbeV1`, which takes the context as a new third argument (`verifyToolV1` and `runToolsVerifyV1` pass it). Toolchains files and the command merged clean. No `after`; it lands first.
- **FX4a -> FX4b**, after `PY1a2,H445A0n,FV1b,FV2a3`. Same files as PY1a2, so it is chained on PY1a2 and its tool-setup `🟦️.ts`/command bases are PY1a2's tree files. The stale-copy lookup goes into `observeToolV1`; the `addressed` probe answer goes into `finishToolProbeV1`. Its tool-setup json, tests and schema trees include PY1a2's additions, so RB1a2 can base on them.
- **RB1a -> RB1a2** (`RB1b` is a queued successor stage, now `after RB1a2`), after `FX4b,PY1a2`. Rebased onto FX4b's trees; the three shared files (tool-setup json, tests, schema) were hand-merged: RB1's inserts kept, PY1a2/FX4b's kept.
- **FV2a2 -> FV2a3**, after `FV1a2`. Live replaced the receipt check in the remote-operation command with `verifyFleetTestReceiptV1`. Kept that, then ran `remoteTruthV1` on its rows after it, so zero executed cases stay unverified with the typed en/de line. The command test merged clean. FV2b2 (RS52) names FV2a3 now; its FV2a trees are unchanged.
- **FX1b and FX11: dropped.** Live already holds every change of both (decline reason `infrastructure`, ship result fields, typed platform, `fleetWorkers` port in the command test). Their queue lines are removed; nothing names them.
- **FS2b -> FS2c**, after `FS2a,FS1,GVF1b` (the queue now says GVF1b, set by FX18). Live's content client reads refusals through `refusalPreview`; `settle` now passes that preview text to `onWriteRefused(instance, reason)`, and the error keeps live's `refusal` field. Other four stale files merged clean.

## Proof
- `repo stage chain RB1a2` (boot overlay of ST1, `--keep-going`, through `proof-slot.sh`): 18 stages. Forced files belong to other lanes (N4b2 launcher and test-file run, H445A0 capacity and host d.mts). The chain refresh shows no RB1a2 conflict after my rebase.
- `repo stage typecheck RB1a2` found real faults, now fixed: `ToolContextV1` fixtures lacked the new required `links` (PY1a2: steps test; FX4b: repo-watch test) and `repoNative` (RB1a2 now patches the links, step-progress, steps and repo-watch fixtures, based on PY1a2's and FX4b's trees). Last run: 4 errors, none new: 3 `void | Promise<void>` in the step-progress test (an unchanged line, from the issued-resource-control API of live or another chain member) and the dangling import below.
- Tests in that overlay: links 6, step-progress 15, repo-watch 6, steps 8, tool-setup 26, remote-operation command 4, remote-truth 5, aggregate 3: all pass.
- **RB1a2 is held again (`HOLD-RS57`), RB1b with it.** RB1a's own `repo-native` test imports `../📝️recording/🟦️.ts`, a module only RB1b creates, so RB1a fails its own test and typecheck when it lands before RB1b (this defect is in the original RB1a stage, not from the restage). RB1 must move that test (or the recording module) into one stage, or land both in one batch.
- FS2c rebased onto GVF1b's tree for the 3 shared land files (gates, texts json, land tests; clean merges, base = GVF1b tree). Chain FS2a > GVF1b > FS2c > SP1a > CB1: `repo stage chain` on CB1 (23 stages; forced only SR2i and LR2a files of other lanes) plus `stage typecheck` over the 27 TS files of FS2c, SP1a and CB1: 0 errors in them; 5 errors in 4 files no one of the three stages holds (refusal-reason test, cas status test, semio tests, fleet-fetch install test): not caused by a file of these stages. FS2c's 5 test files pass in an earlier clone (sweep-telemetry 7, full-cause 4, store-refusal 3, capacity-cause 1, content-retry 10); the land texts test was not run.
- Holds: lifted on PY1a2, FX4b, FV2a3 and FS2c; kept on RB1a2.

## SP1a question (coordinator)
`host disk recovery reclaims quiet same-volume snapshots` passes on live, and also passes (alone and with the whole file, 31/31) after applying FS1, FS2a, FS2c and SP1a in order on a live clone, testing after each step; no merge was forced. So the red comes from neither FS2c, SP1a, FS2a nor FS1. SP1's overlay held the old forced FS2b content file and other chain members (snapshot stages through the flight); the cause is another member. SP1a gets no hold.

## Notes
- Overlay `st-RB1-183986` and `boot-RS57` are deleted at the end; the clone was deleted already.
