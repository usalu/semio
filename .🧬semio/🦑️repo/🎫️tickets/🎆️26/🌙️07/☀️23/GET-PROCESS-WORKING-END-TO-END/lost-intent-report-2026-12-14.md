# Lost-intent re-port 2026-12-14

Tools in this ticket: `report-lost-intent.py` (idempotent, state `🗑️generated/report-state.json`), `resolve-lost-intent.py`, `keep-theirs-lost-intent.py`, `revert-report-run1.py`.

## Method
- Buckets with ctime >= 17:00, lost copy mtime today, excluding generated outputs and the 71 stale-tool files.
- Base = nearest of HEAD and its last 40 commits for the path (HEAD alone was wrong: ours is often older than HEAD or a rewrite). Equal to a historical blob means stale, no intent.
- Guards that hold a clean merge back: drops more than 40 fleet lines (unless the fleet file equals the base), duplicate top-level declarations or export names, CRLF fleet files are merged LF and written back CRLF.
- The first two runs used HEAD as base and wrote 73 files with duplicated or reverted fleet code (cargo-grant, session.rs, sealed.ts); they were restored from backup before the final run.

## Outcome counts
- contained: 3
- lock-adds: 7
- lock-theirs: 4
- merged: 46
- no-intent: 4
- reexpressed: 1
- resolved: 3
- theirs-kept: 28
- token-merged: 9

## Re-expressed in the fleet structure
- process3d editor `editor/🦀️.rs`: the fleet file equals HEAD (app_commands structure); added the `unit` and `unitCount` args to both `setContributions` declarations (the command module `commands/contribution` already has them). Our manifest-stitch rewrite was not applied.
- kernel `contributions-json/🟦️.ts` (`appCommandTakesUnitRun`) and ShellHost `contributions-refresh` merged cleanly; kernel test `contributions-delivery` passes (11 pass).
- process3d: sqlite snapshot semantic, prefix-memo test, create-machine and replace-machine schemas, workpiece window, inspection/catalogue/workshop/contributions/viewer tests merged (fleet file equalled the base, so ours wins); world and artifact unit tests resolved by hand.

## Fleet kept (ours superseded or duplicate), see state `theirs-kept`
- cargo-grant (ts, rs, tests), selection/learning, tools run, host-capacity, disk-watermark (ts, fixtures, oracle, tests, json), cache-gc runner/command/tests, unit-cache gc temporaries, authorizers, replica Cargo.toml, packages/typescript (duplicate `sceneOverlayLaneText` export), plugin EphemeralWrite lane (ingress, emit, bounded-proof, doc-archive, driver-stages, maintenance-ladder): the fleet implements the same intent.

## Lock files
- Take theirs. Ours adds packages theirs lacks (process3d snapshot-sql, document-records, examples, records, snapshot-converters; hub: p3d-slot-boundaries, process3d-* and others) in: extensions metal/robotic/concrete/wood, bridge, fixture-sweep, hub Cargo.lock. They regenerate with the repo lock command.

## Verification
- TS: kernel contributions-delivery passes.
- Rust: `check -p semio-s-artifact-process-process3d-editor` stops in `semio-framework-3d-brep-queries` (`face_volume_reference` etc. undefined in mass-properties/solid-mass-properties). We did not write there: the lost copy of `mass-properties/🦀️.rs` is dated Dec 13 and outside scope; fleet skew while the backlog drains.

## Cycle 1 (about 10 min after the first run)
- 2 new buckets, no outcomes in process paths; lost-file count steady at 2928; replica queue 245k incoming and draining. Stopped re-running here: no new lost buckets in process paths. Rerun `python3 -I report-lost-intent.py` after the queue drains.
- Open: Rust check of the process3d editor crate is blocked by `semio-framework-3d-brep-queries` (outside scope, fleet skew); rerun once the queue has drained.

## Coordinator run (about 19:20) and standing loop
- 5 conflicts resolved by hand, fleet kept (ours stale or the fleet is newer): unit-cache lane pool ts and placement/real ts, doctor storage journal probe rs and its test, document-archive-load rs.
- Token-merged `playground-request`: verified needed (adds `signedLayoutFixtureChildArgumentsV1`, imported by `layout-browser/launch.ts`; fleet version lacks it). Test files overlay-child and cold-retained-route fail with the fleet version too, so the failure is not ours. `sealed/🟦️.ts` adds `sealedUnresolvedPackagePathsV1` only; kept.
- Loop: `lost-intent-loop.sh` runs `lost-intent-cycle.sh` every 10 min (report script, `repo leases status`, newest run output `not found`, d14-dev.txt missing-export signal, replica queue); log `🗑️generated/loop.log`.
- Cycle 0 (19:3x): 0 new buckets, leases rc 0, no `not found`, no missing export, queue 235740 incoming.

## Loop cycle 1 (about 19:50)
- 131 new buckets: 27 merged, 2 contained. Conflicts kept as fleet: ShellHost contributions-refresh (fleet store only has `windowUiBodiesV1`; ours used `publishWindowBodiesV1`/`windowUiHeadsV1`, which do not exist), process3d inferences rs (fleet memoises replay), process3d command-surface tests. Token-merged verified by diff: plugin-app-impl (balanced format args, `shared_command_source_pending_reason` exists), unit-cache fleet schema json (adds `uploaderStop`).
- leases status rc 0, no `not found`, no missing exports in d14-dev.txt; queue 215621 incoming.
