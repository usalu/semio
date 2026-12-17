# m07 and m18 native stage (2026-12-17)

## g1-m18: `Native storage backing belongs to another backend: directory-partition (selected mounted-image)`

Root cause: a selection scope that leaked to foreign partitions. The only production code that selects a backend explicitly is the whole-capsule retirement (`🧹️whole/🟦️.ts`, `withRetirementBackendV1`: `backend` = the backend recorded in the retirement record, `require: []`). It ran everything it awaits (lease acquisition on the lease partition `l`, journal and space probes, mapping checks) under that selection, and `nativeStorageBackendOfDirectoryV1` applied it to every directory. A resumed retirement of a mounted-image capsule therefore judged the unrelated directory-partition anchor (`fixed.dir`) of another partition as "another backend" and refused, on every attempt, forever. The stack of the worker is not readable over the closed mesh verbs (the fault store with reference 981a45af is local to the worker), so the path is established from the code; the explicit-selection law itself (`explicit-conflict`, `required-conflict` fixtures) is correct and unchanged: an explicit choice must refuse a conflicting backing of its own partition.

Fix (the selection honours the backing it did not choose, only the retiring partition is bound):
- `🔌️backends/📋️contract/🟦️.ts`: the scope now carries optional `directories`. New `withNativeStorageSelectionAtV1(directories, selection, body)` binds the selection to those directories and below. `nativeStorageSelectionV1(env, platform, directory?)` applies a directory-bound scope only to a query without directory or inside the bound directories; `nativeStorageBackendOfDirectoryV1` passes its directory.
- `🧹️whole/🟦️.ts`: `withRetirementBackendV1(directory, backend, body)` binds to the capsule directory and its quarantine (`.retired`); both call sites (capture/retire and resume) pass the directory.
- Test `🔌️backends/🧪️tests/🧭️selection/scoped.test.ts`: a `fixed.dmg` directory under a mounted-image scope, a `fixed.dir` directory next to it resolves to directory-partition inside the scope, a child of the bound directory stays bound, the unbound global scope still refuses (law kept). Selection suite 3 pass, whole suite 2 pass.
- Not touched: 3 failing tests in `🍎️mounted-image/🧪️tests` (recovered-child owner), in-flight work of another lane.

Verification: `repo fleet why-not-ready` now lists g1-m18 as `ready` (stage 0/5, attempt 32) after the live tree replicated; before it showed the refusal 22 times in 12 h.

## g1-m07: `Tooling publication exceeded its memory reservation`

Findings:
- The reservation is learned, not computed wrongly: `taughtPublicationMegabytesV1` = max(flat `publicationMegabytes` 5120, largest stored peak + 25 % margin), bounded by the 8192 MB ceiling; the guard stops a run at reservation + max(512 MB, 25 %) = 6400 MB.
- No leak: the stored peaks of the coordinator class `command:tooling-publication` plateau at 3.9 to 4.0 GB for runs of 170 s to 710 s (ratio 7700 bp of 5120) and grow slowly with the tree (3754, 3942, 3962, 4031 MB), so the footprint is proportional to the walked tree, not to time. Fresh checks that promote nothing sit at 77 to 81 MB. The profile of a no-op promotion (RSS sampled every 3 s) rises linearly for about 50 s to 1.1 GB and stays flat.
- m07 failed because the stop teaches only a lower bound: when the guard stops a run, the stored peak is the footprint at the stop (about reservation + 25 %), so each failed attempt raises the next reservation by 1.56x only until the 8192 MB ceiling; with the older sealed code that flat value was still 2048 MB. The new code reached m07 through the live tree and the stage now passes the promotion: `g1-m07` reports the next, different stage fault (`The native compile fallback failed: repo:install failed (101)`, same text as m03 and formerly m15/m20).
- Side effect seen on the coordinator: every foreground promotion or tooling check reserves 5120 MB (queue showed 4 waiters of 5120 MB, up to 590 s, `overReservedMegabytes` 5585 MB) although fresh checks hold under 100 MB. Not changed here: a two phase reservation (small for the freshness check, upgrade only when a promotion is due, via `declareHostCapacityNeedV1`/`upgradeBuildCapacityV1`) is the clean follow-up.

## Delivery

Sealed snapshot 38df2c6a89509989be9b4bd551e560070085440e5c3256fb8324b0e839c5cdd5 (contains the contract, whole and capacity code). adopt on g1-m18 and g1-m07 via the CLI (`repo fleet mesh call <origin> adopt <digest>`), results below.

Results (CLI, `repo fleet mesh call`): adopt ok on g1-m18 and g1-m07 (3875 files each, target `entry/code/38df2c6a...`), restart-replica ok on both. After it `repo fleet why-not-ready` shows g1-m18 `ready` (record 7 s old, attempt 33; the "first error" text in its record is the historic refusal) and g1-m07 past the promotion in stage native 1/5 with the next fault `The native compile fallback failed: repo:install failed (101)` (shared with m03; see `m14-m15-blockers.md`: the cargo build of the frozen tree; not part of this task).

Caveats: the m18 path was established from code, not from the worker's stack (closed verb set); the m18 `ready` was observed twice and appeared after the live tree replicated, before adopt. `repo typecheck` of the three changed files was started but the run was cancelled by a bun crash in the runner (exit 130), so only the bun tests above ran. No test covers a real resumed retirement end to end.
