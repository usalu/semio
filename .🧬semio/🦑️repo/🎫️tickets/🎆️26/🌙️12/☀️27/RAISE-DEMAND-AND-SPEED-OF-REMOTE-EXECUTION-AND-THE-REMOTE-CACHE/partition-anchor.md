# ⚓️ Who emptied the anchor of `.cache/b/p`, and how to repair it (27 December)

## Cause: a test wrote into the live partition

- `fixed.dir` is still the file of 17 December; it was emptied in place on 26 December at 00:02:22.
- In the same second `m/entry/file` with the content `x` appeared in the live partition.
- `🚢️fleet-status/🧪️tests/🟦️.ts` (line 272 and the test after it) writes exactly these two: `entry/file` with `x`, and an empty anchor.
- `repo test-file` for this file ran from 00:00:50 to 00:02:39 on the hub.

The test asks for a temporary folder and gets the live one. `machineSharedRootV1` (`🏠️machine-state/🟦️.ts:26`) sends every path below `.cache/b/{l,c,r,t,d,p}` to the live tree when `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT` is set, as in a run from a source snapshot. It does not check whether the folder it is asked about is that snapshot. Reproduced read-only: a fresh temporary folder resolves to the live partition as soon as the variable is set.

**Still open today.** Any test that builds a cache partition below a temporary folder can hit the live one in such a run. The runs of this test in stage overlays today at 10:47 and 11:26 did not change the anchor.

## Repair

Tried on a scratch partition with the product's own functions (`partition-repair-trial.ts`): the anchor can be written again from what is there (the empty placeholder `v` and the budget) and equals the original byte for byte; the state is then "attached", the content is untouched. The receipt follows the form of the other partitions; the product's own reading of a receipt was not tried.

**Correction:** "equals the original" holds only for the scratch partition. The live anchor had other byte limits: 25,768,755,200 and 25,769,803,776 (old content found by fast-landings in an overlay copy of 25 December). Today's budget for the partition is about 8.1 GB and moves with the free disk. Which one has to be written is part of the trial that is running. The inode in the old anchor is that of today's `v`. The receipt was already missing on 24 December, so the test did not remove it.

| Question | Answer |
|---|---|
| Must the server stop? | By reading no: it looks at the anchor only when it starts, and only whether the file is there. Not tried with a running server |
| How long | two small files, each written beside and renamed |
| Way back | remove the receipt, put the empty anchor back |

**Not yet, for two reasons:**
1. The next run of that test would empty the anchor again.
2. With both files valid the reclaim no longer stops at the check and goes into the maintenance of the whole partition. The cache server takes no lease on it. Whether the maintenance would detach the partition under the running server is not checked.

## Order

1. Close the hole: redirect only when the folder asked about is the snapshot itself; a test for a foreign temporary folder.
2. Let the cache server register as a user of the partition, or show that the maintenance leaves it alone.
3. Repair anchor and receipt.

Until then `reclaim-target-stage` removes most of the hourly failures: the reclaim then starts only below 27.8 GiB free.

## Stage `foreign-root-stage` (fourth version, 13:18)

Rule: a process shares the state of another tree only for a root that is exactly one it names (`SEMIO_WORKSPACE_ROOT`, `REPO_ROOT`, or the snapshot beside its receipt), by spelling or by real place. Every other folder keeps its own `.cache` and `.nx`. If the live root is set and nothing names a root, a path of the shared partitions is refused in English and German. All three copies of the path function are changed: `🟦️.ts`, the bootstrap `🟨️.mjs` and `🦀️.rs` (found by fast-landings). 7 files, no `after`. The Rust change is not compiled and not tested yet; installed native programs keep the old rule until the next native build.

| Version | Fault |
|---|---|
| 1 | missed the state directory, which a snapshot run also sets (found by fast-landings) |
| 2 | missed the temporary folder inside the snapshot, the case of the incident itself (found by fast-landings) |
| 3 | strict rule, wanted by the main session. `repo run` and `run-many` name only the receipt; they would have used the snapshot's own leases (asked by fast-landings) |
| 4 | the receipt counts as a name; no name at all is refused. fast-landings' proof passed at 14:15 for exactly this version, with an invented live tree and the real test start, also with the old unprotected tests. It does not cover the Rust copy, the `.mjs` copy and a start that only the receipt names |

Test: an invented live tree with a filled anchor, four kinds of runs (snapshot, without state directory, without marker, overlay), three kinds of links. Green with version 3; live's code is red at the path form of the incident; the version before is red at a nested folder. In all 102 TypeScript tests green in a scratch copy with version 4.

Open:
- A run that names no root but sets the state directory: the directory wins as before.
- With a state directory outside the checkout, a process that names an overlay and asks for live's root gets live's own `.cache`. A test fixes this.
- `repositoryShortRootV1` (`📦️budget/📂️paths/🏠️short-root.ts`) also takes the live root for any workspace, so a temporary repository gets live's `~/.l/<hash>`; its Rust twin is `🧹️cache-gc/📋️status/🚚️funded/🦀️.rs:30`. A stage of its own.
- A real run from a snapshot with this version has not been tried; that is only possible once it is live.
- Three places set the live root, and each also names a root or the receipt (searched in the repo product, the framework modules and the MCP module). Only a run that sets it by hand is refused.
- Right after landing: one harmless test each through `repo test-file`, `repo run` and `repo fleet run … test-file`. Before landing a worker does not see the stage.

## Own runs

Of all test files run by this session four name cache paths. Two work with fakes, two write to temporary folders below `.cache/f`, which is not redirected by the snapshot rule. In the test processes looked at neither variable was set. In `.cache/b/p` outside the cache server nothing is newer than 10:39. A test that reaches the cache through other code would not have been found this way.

## Workers

The same test reached a worker on 25 December, 06:38 (run 20261225T053840371Z-87876-4nh72q, `repo fleet run --on=any … test-file`). It ran in the snapshot `~/.l/3f08/s/repo-4`; its second storage test failed because `/Users/ueli/Documents/semio/.cache/b/p/fixed.dmg` existed, and the first one writes an empty string there. On workers this file is the image with the whole partition. The worker was probably g1-m21 (it announced the snapshot); not proven, nor whether the image was really emptied.

`repo stage test` on a worker builds an overlay and passes `SEMIO_MACHINE_STATE_DIRECTORY` of the live checkout (`🔬️checkout-test/👷️worker/🟦️.ts:140`).

**Confirmed for g1-m21** (worker-readiness, from records in the store): from about 06:39 on 25 December, one minute after the run began on the hub, `p` was mounted but its products were gone, and `diskutil verifyVolume` reported a zeroed space-manager block. A session there set the image aside as `.cache/b/p-damaged-2026-12-25` (6.6 GB) and a new volume was created, which is in use. Content fell from 5,686 MB (24 December) to 418 MB (25 December); today 382 MB. That the test caused it follows from time, path and kind of damage; nobody watched the write itself.

No sign of a hit on m01, m02, m07 and m16.

## Rust side, first real run (27 December, about 15:10)

- `semio-framework-process-machine-state`: 6 passed, 1 failed. The failing test answered every variable with the state folder, so the new rule took that folder for a named root. The test now answers only `SEMIO_MACHINE_STATE_DIRECTORY`.
- The dashboard daemon did the same in product code (`🎛️dashboard/🌀️daemon/📊️fleet/🦀️.rs:44`) and would have lost the declared state. Fixed in `foreign-root-stage` with a test of its own; not compiled yet.
- 60 calls in 308 files of the dependent crates were searched by script; no third place. Not covered: `semio-framework-repo-cli-resident-client`, its sources were not found.
- The declaration file `🟨️.d.mts` lacked the new export; added at 14:59.

## After the landing of 16:01:58

- Promoted on the hub: all 9 commands, the first at 16:05:33, the last at 16:11:37 (`promoted-versions.py`).
- `repo test-file` on the hub: 16 pass, exit 0; the live cache is unchanged from 16:22:13 to 16:25:01 (`live-state-witness.py`).
- A worker: g1-m02, 16:44:47, 16 pass, exit 0 (run 20261227T154302903Z-98179-eqruyu), after several refusals by other workers. The hub's live cache is unchanged from 16:02:41 to 16:45:18. The cache of g1-m02 itself was not compared.
- `repo run` on the hub: not started on purpose, see `partition-move-guard.md`.
- The 25 dependent crates compile without an error from the stage; `semio-framework-repo-cli` could not be checked (run 20261227T151110856Z-20415-y4mg2v).
