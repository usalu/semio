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
