# Two `tools` stage faults on workers, 23 December 2026

## m15 and m11: `port.withJournal is not a function`
- Real error on live, not a half-arrived change and not a sealed snapshot. m15's copies of the four files involved are byte-identical to live; m15's and m11's compiler folders match live.
- Commit 782 switched the four journal observations in `native-build/💾️storage/🟦️.ts` to `port.withJournal`. The type `NativeStorageObservationPortV1` does not pick `withJournal`, and `fixedObservationPortV1` (three call sites) and `💾️state/🤝️handoff/📥️source` build ports without it.
- The workers will not catch up by themselves. They will once the fix is on live.
- Stage: `~/.local/share/semio/journal-port-stage` (port type, fixed image ports, handoff source, new test). The 2 tests pass on the stage and fail on live. No type check; no run against a real disk image.

## m13: `rebirthUndersizedDarwinCompilerChildV1 is not a function`
- Live is right. m13's tree has diverged.
- m13 holds an older, different `🛠️setup.ts` (written 22 Dec 01:54; live's is from 02:19) next to the current importer. It matches none of the last 40 committed versions.
- In the same compiler folder m13 also keeps files that live does not have (`lane-size`, `lane-evidence`, `outgrown` tests, written 21 Dec about 20:04 to 20:35) and an older `capacity/recovery/🟦️.ts` and `layout/active.ts`. So m13 missed writes and deletes, not one file.
- m15 and m11 match live in that folder.
- m13 will not catch up by itself: the divergence is about 35 hours old. It needs its replica rebaselined against the hub (`repo fleet mesh call g1-m13 rebaseline`), after checking that nothing wanted is only on m13 (the `lane-size` work). That is the coordinator's or the replica owner's decision; not done.
- m13's `lost` list has no entry for the compiler birth folder.
- A wider comparison of m13 (caching and artifact modules, about 3000 folders) did not finish and was stopped, so how far the divergence goes beyond the compiler folder is unknown.

## Search for more gaps of the same kind
- The m13 fault is not a gap on live: live's `🛠️setup.ts` exports the function (it arrived with commit 781, not 782).
- `fleet-native-missing-exports.ts` (parse only) checked 64469 imported names in 9417 sources of the repo library and the process modules.
- Production gaps on live, 5 imports:
  - `build/⌨️command/📦️dependencies` imports `capacityBuildEnvironmentInstallerV1`, which `build/🚀️bootstrap` does not export. Bootstrap area, reported, not edited.
  - `dev/playground/successor/joined` imports 2 names that `vite-plugins/serve-receipt` does not export, and `dev/birth/matrix-renderer/transport` 1 name that `playground/successor` does not export. Dev server code, no worker stage.
- Test-only gaps: 89 imports of names that do not exist (lane pool, CAS partition, hosts summary and others).
- Not covered by parsing: port methods such as `withJournal`. That needs the type check; a slot is requested.

## g1-m21, promotion failing since about 15:40 (read at 16:00)
- Of 600 tracked `📡️replication` files, one differs from live: `🚪️io/💾️binary/🟦️.ts`. m21 holds the committed (HEAD) content, written 15:37:47; live's is from 15:32.
- m21's `lost` store has the live content, set aside at 15:35 (origin g1-m04). No local change to save.
- The sealed `held.json` names the same file. The run log is protected on the mesh, so the run's error text was not read; the cause of the failure is inferred.
- Not changed, not restarted. Remedy: the replica owner gets live's content onto m21 again (rebaseline).
