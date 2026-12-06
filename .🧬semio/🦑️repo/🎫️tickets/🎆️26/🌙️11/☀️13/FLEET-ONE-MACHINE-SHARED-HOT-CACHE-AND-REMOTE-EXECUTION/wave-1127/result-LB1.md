ready to land: LB1 (15 files, queued last with `after` OV1, precheck prints `LB1 OK`): a mounted image in an overlay is reused or detached through the native image layer and never `rm`-ed, a run that fails for a reason of the machine is a typed `infrastructure` result that cannot kill the batch, and the batch result is checkpointed atomically.

# LB1 (12/05): why B174648 died after 8 h 24 min, and the fix

## 1. Root cause of the EBUSY
- `/Users/ueli/.l-H403/o/3f08/H481a` is the lane overlay of the train. Its `.cache` is not a link: it is a real folder (the policy mirrors `.cache` 3 levels deep) in which the gate runs of runs 2 and 3 boot the repository. That boot creates the cache images in the overlay (`.cache/b/{l,o,t,r}/fixed.dmg`) and mounts them at `.cache/b/{l,o,t,r}/m`, plus one nested mount `.cache/b/r/m/u/l/pee3589`. `mount` still lists all five under the dead overlay.
- `retain` is on, so the overlay stays warm. The next build (run 4, H481d alone) found the marker and went into the warm path of `landBuildOverlayV1`, which removed every top entry that is not a cloned root with a plain `rmSync(…,{recursive:true})`. `.cache` is a link-class name, so it is never "kept", and `rm` of a folder with a mounted image inside is `EBUSY` (reproduced: red-before test below).
- The cold path was already typed (`landRemoveOverlayV1` retries the code, then `overlay.stuck`). Only the warm path used a raw `rmSync`, so the throw was uncaught, and `landBatchPlanV1` and the batch runner had no catch at all: one `throw` in a judged run killed the process, and the JSON is only written at the very end, so 8 h of verdicts went with it.
- The five mounts of H481a are still attached (orphans of the dead batch). I did not touch them (train overlay). The new code detaches them, deepest first, at the next build of that overlay; or detach by hand once the train is idle.

## 2. Fix (stacked on OV1 tree files, `after` OV1)
- New `🪟️overlay/🔌️mounts/🟦️.ts`:
  - `landMountPointsV1` parses `mount` output (macOS and Linux form), `landMountsBelowV1` lists the mounts at or below a folder, deepest first.
  - `landOverlayMountsPortV1` is the port: the detach is the existing owning layer `detachNativeImageWithRetryV1` / `createNativeImageDetachPortV1` (`hdiutil detach`, never forced, bounded back-off, holders named in en and de), `umount` on Linux, nothing on Windows.
  - `landDetachMountsV1`, `landHoldsMountsV1`.
- `landRemoveOverlayV1` (cold path, flow cleanup): detaches the mounts below the overlay first, then removes; a mount that stays busy returns `EBUSY`, which the builder turns into the existing typed refusal `overlay.stuck`.
- `landBuildOverlayV1` (warm path): reads the mount table once. A top entry that is a declared mount (`overlay.mounts`, from OV1: `.cache`, `.🧬semio`) and holds a mounted image is reused as it is (side benefit: the native cache images of the lane survive between members, the 13 min cold boot per fresh overlay of `result-U5.md` is not paid again). Any other entry is detached and then removed through `landRemoveOverlayV1`. There is no raw `rmSync` of a possibly mounted folder left.
- Batch resilience:
  - `landBatchV1` catches every non-cancellation failure of a judged run (`landRunV1`) and turns it into the plan verdict `{passed:false, reason:"infrastructure", cause}`; the run is recorded in `runs[]` with `cause`.
  - `landBatchPlanV1` ends the search on it: the longest prefix that a run judged green is kept (and lands), every later stage is left out as `infrastructure`; earlier verdicts (a stage blamed `red` before) stay. A stage is never blamed for the host.
  - Per member: `results[i].status = "infrastructure"`, `results[i].cause`, `left[].reason = "infrastructure"` with a bilingual `detail` (texts `batch.detail.infrastructure`, `batch.left.infrastructure`, `batch.infrastructure`, `totals.infrastructure`, all en and de).
- Crash-safe result:
  - `🧺️batch/💾️checkpoint/🟦️.ts`: `landWriteAtomicV1` (temp file, fsync, rename) and `landBatchCheckpointV1`.
  - The batch calls `request.checkpoint` after setup, after every judged run (also an infrastructure one), after the plan, and after every applied member (landed members are listed). The command wires it to the file named by the policy variable `cadence.batch.checkpointVariable` = `SEMIO_LAND_RESULT` (no new CLI option, so the operations catalogue, help and MCP fixtures stay untouched), and writes the final result to the same file.
  - The checkpoint has batch `status: "interrupted"` and dense `results` (members not judged yet are `queued` with reason "not judged yet").
  - Exit code 3 (retry later) when nothing landed and some member is `infrastructure`.
- Schema (closed, first): `Result.status += infrastructure`, `Result.cause`, `BatchResult.status += interrupted`, `left.reason += infrastructure`, `runs[].cause`, policy `cadence.batch.checkpointVariable`. Flow type `LandResultV1` follows.

## 3. For the train (not applied: ticket scripts, patched copies are staged)
`/Users/ueli/semio-wave-sp/1204/LB1/train/land-batch.sh` and `/Users/ueli/semio-wave-sp/1204/LB1/train/batch-end.py` (diffs against the current `T/🧰️scripts/H403/` copies):
- `land-batch.sh`: `SEMIO_LAND_RESULT=$LOG/land-$bid.json` in the environment, stdout goes to `land-$bid.out` (it must not share the file with the atomic writer).
- **Requeue values for `batch-end.py`**:
  - `left[].reason == "infrastructure"`: requeue, counted like capacity and crash (`REQUEUE id infra n/3`), then `DONE rc=1`. `results[].status == "infrastructure"` is the same member.
  - batch `status == "interrupted"` (the checkpoint of a crashed batch): members with a `left` row keep their verdict (`red` etc. are earned), members without one (and not `landed`) are requeued as `crash`.
  - `landed` in an interrupted checkpoint is a real landing (listed after each apply).
- Until the train script is patched the old behaviour of the script stays valid: a stdout JSON is still printed at the end; only the crash-safety needs the variable.

## 4. Proof (one overlay `boot-LB1` built with the live builder from the OV1 stage, nice 15, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, direct bun; deleted at the end; every copy checked by `realpath` under `~/.l`)
- Red before: the same tests against the old builder and the old batch:
  - warm rebuild with a mounted image under a stray folder: `EBUSY: resource busy or locked, rm '…/junk'` at `landBuildOverlayV1` (the incident), cold rebuild: `RepoError land.overlay.stuck code EBUSY` (3 pass, 4 fail of 7);
  - old `landBatchV1` with the third overlay clone failing with EBUSY: the whole call rejects (`CRASH (old batch) EBUSY: resource busy or locked, rm '/o/3f08/H481a/.cache'`), no result.
- After: new tests 14/14 (mounts 7/7 incl. real `hdiutil create/attach`, batch infrastructure 7/7), land main 74/74, overlay-update, rust-root 4/4, closure 5/5, stage-run 11/11.
  - Real mounts: a plain `rm` of the overlay `.cache` with an attached APFS image throws EBUSY, `landRemoveOverlayV1` detaches and removes it; a warm rebuild keeps a declared mount (content of the mounted image still there) and detaches and removes a stray one; a cold rebuild detaches before it removes.
  - Independent oracles: Python `🐍️mounts-oracle.py` reads the `mount` table (macOS and Linux lines, a path with a space) and gives the same points and the same deepest-first list as the TS parser; Python `🐍️checkpoint-oracle.py` reads the result file after a real crash of a child process (an unhandled `TypeError` at the first apply) and finds a whole JSON with the red verdict, the two green runs and no `.tmp` left; Ajv and the in-repo validator both accept it.
  - Scenario "bisection with infrastructure": [A,B,C,D], D bad, third overlay build fails with EBUSY: A and B land (rollback points, files changed), C and D are `infrastructure` with the EBUSY cause, D and C untouched, result valid.
  - Scenario via the command: `SEMIO_LAND_RESULT` file seen as `interrupted` during the run and equal to the stdout JSON at the end, exit 3, the red verdict of C kept.
- Stage-restricted typecheck of the 10 staged `.ts` files: passed, 46 files (36 importers), 1 error elsewhere not counted, 277 s.
- Note: in two runs of four test files in one process the closure test "the land overlay builder gives the hub as a real folder" hit the 120 s timeout while my precheck was running in parallel; it passes in 0.5 s alone and in three later multi-file runs (21/21). I could not reproduce it without the parallel precheck.
- Precheck (`conflicts.py queue.txt 200 train.log`): `LB1 OK`.

## 5. Why the batch took 8 h 24 min (17:46:48 to 02:10:48; from `land-B174648.txt`)
Four judged runs. Gate seconds from the log (gates run one after the other):

| run | stages | typecheck | rust | suite-law | tests | sum |
|---|---|---|---|---|---|---|
| 1 | 6 | 208 | 3742 | 355 | 6596 | 10901 s (3 h 02) |
| 2 | 4 | 361 | 1699 | 606 | 1929 | 4595 s (1 h 17) |
| 3 | 2 | 200 | 3419 | 570 | 7565 | 11754 s (3 h 16) |
| 4 | 1 | overlay build died, no gate ran | | | | 0 |

Gate time 27 250 s = 7 h 34 min = 90 % of the wall time; the remaining ~50 min are checks, overlay builds and the bisection overhead. Capacity waits are not a sink: 8 grant waits of at most 91 s each in 3 runs (about 5 min in total) and 4 `Blocking waiting for file lock on package cache` lines.

Top 3 time sinks:
1. **Tests gate, run locally and file by file: 16 090 s (59 % of gate time).** 93, 30 and 73 test files ran one after the other on this machine, because every gate printed `no fleet worker verified it (infrastructure: cache endpoint unreachable); running here`. Queued stage that addresses part of it: FO1 (`probeCacheEndpointV1` with retries, in flight in batch B214845), which removes the false "unreachable". Not addressed: the serial local execution itself, and the bisection re-running all test files of the cumulative overlay in every run (run 3 re-ran 73 files of 2 stages already run in run 1).
2. **Rust gate: 8 860 s (33 %), red every time without a verdict.** Run 1: `group 1 on local ended with exit 1 after 3548 s and named no failing crate: still working after 3214 s; last phase started: source.inventory.imports … 190740 files`; the gate ran `repo cargo` from the live door over the overlay, which still held the hub with its generated output. Addressed: OV1 (queued, hub is a real folder without `🗑️generated`: ~424k build files out of the overlay), LC1 (rust gate no longer depends on the live tree, in flight in B214845) and U5 (landed: bounded local start, reworded fault).
3. **Bisection re-judging: runs 2 and 3 = 16 349 s (60 % of gate time)**, the three-stage search (6 stages, 4, 2, 1) paid all four gates again each time, including typecheck and suite-law that were already green for the same stages (run 3: typecheck and suite-law passed again, 770 s). Not addressed by any queued stage; LB1 only makes the search survive failures. Follow-up: keep a verdict per gate per prefix, or give a green gate of a prefix to the longer lists that contain it. Not staged (it changes the gate contract).

## Files (15)
`🚉️land/`: `🔣️.json`, `🧬️schema/🔣️.json`, `📖️texts/🔣️.json`, `🟦️`-files `🪟️overlay/🟦️.ts`, `🧭️flow/🟦️.ts`, `⌨️command/🟦️.ts`, `🧺️batch/🟦️.ts`; new: `🪟️overlay/🔌️mounts/🟦️.ts` and its tests (`🟦️.ts`, `🐍️mounts-oracle.py`), `🧺️batch/💾️checkpoint/🟦️.ts`, `🧺️batch/🧪️tests/🛟️infrastructure/` (`🟦️.ts`, `🧰️harness.ts`, `🏃️crash.ts`, `🐍️checkpoint-oracle.py`).
Bases: the OV1 tree files for policy, schema, texts and overlay (chain bases, `after` OV1); live for batch, flow and command.

## Risks
- The mount table is read once per warm build (one `mount` spawn). A host whose `mount` cannot be read is treated as holding no known mount, and a removal that then hits EBUSY is the typed `overlay.stuck`, no longer an uncaught throw.
- A reused declared mount keeps the lane's cache images across members; if one of them is corrupt the fix is an explicit detach and removal of the overlay (what the cold path does), not a rebuild loop.
