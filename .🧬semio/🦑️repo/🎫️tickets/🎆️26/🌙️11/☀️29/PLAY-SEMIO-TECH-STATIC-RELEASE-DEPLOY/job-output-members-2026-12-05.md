# Job output members: flow-wasm settle failure

## Cause
- Declared members (`release-jobs/🧬️schema/🔣️.json`): `flow-wasm: ["dist/wasm/release"]`, resolved by `withReleaseJobPhasesV1` against `resolve(job.cwd)` (the flow rust package inside the lane).
- The job never writes there. It publishes into the products store of the machine state: `<repo>/.cache/b/p/m/browser/release/flow` (job log: `artifact-capture:/Users/ueli/Documents/semio/.cache/b/p/m/browser/release/flow`). `dist/wasm/release` does not exist in the live tree or the lane.
- So the member list was stale (pre-store layout), not a snapshot-root bug: live runs fail identically. The lane `.cache` symlink is irrelevant (lstat follows intermediate links; only the final member is checked).
- The other four wasm jobs (surface, editor, graph, puzzle) only verify a source-keyed intermediate (`wasm-packages/<hash>`); they publish no stable artifact, so their entries were equally stale.

## Fix
- Members are now relative to `outputRoot`, a required option of `withReleaseJobPhasesV1`; the driver passes `machinePathV1(repoRoot, ".cache", "b", "p", "m")` (live machine state, same for live and snapshot runs).
- Schema lists only `flow-wasm: ["browser/release/flow"]`; the other four always run. `measureOutputMembersV1` is unchanged (missing, empty, link, other kinds still null).
- Test: `release-jobs/🧪️tests/🟦️.ts` (5 pass) with a lane whose `.cache` is a symlink to the state, a Python oracle (`--measure`) comparing the manifest, and rejection of missing, linked and empty members. node-gate tests pass too.

## Rerun
- The failed `settle()` threw before `writeReceipt`: no flow-wasm receipt exists, so a rerun executes flow-wasm again, then settles (seals) on the existing-path output. The finished store artifact is not reused as a witness, only as a store hit if the script's own idempotent staging accepts it.
- Other completed jobs (canvas-runtime-assets, describe-tool, font-assets, native-transpile, stdio-catalog-definition) are ungated: they rerun via their own caches. The four wasm engines are now ungated too.
- A restart in snapshot mode snapshots the fixed source.
