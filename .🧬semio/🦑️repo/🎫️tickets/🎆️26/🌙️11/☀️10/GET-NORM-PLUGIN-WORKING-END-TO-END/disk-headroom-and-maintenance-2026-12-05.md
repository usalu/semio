# Disk headroom and maintenance admission, 2026-12-05

Live problem: the prototype cohort build (`prototype-live-build.log`, pid 64917, `components describe ... --minimum-lane-free 27917287424`) waited more than 1.5 h on "compiler image headroom: expected to write 26.0 GiB".

## 1. What was freed

Host volume went from 22 GiB to 26 GiB free (other writers move it too). Inside the compiler image `.cache/b/r/m` (55 GiB, 14 GiB used before) the available space went from 23.9 to 28.3 GiB.

| What | Where | Freed | Why it was safe |
| --- | --- | --- | --- |
| Preparation witnesses and sync records older than 1 day | `.cache/b/r/m/b/p/preparation` | 2.2 GiB | content-addressed, recomputed on demand; `lsof +D` showed no open file; longest live command is 6 h old |
| Cargo unit provenance ledgers older than 1 day | `.cache/b/r/m/b/p/semio-cargo-provenance` | 1.1 GiB | per-run reports, no live reader (`lsof`), nothing newer than 1 day touched |
| Stale node compile cache files | `.cache/b/r/m/nx/tmp/node-compile-cache` | 0.1 GiB | regenerable cache, files older than 1 day only |
| Snapshot lane `repo-2` (+ sidecar files) and dead lock `repo-5754.lock` | `~/.l/3f08/s` | 0.05 GiB | no lock directory, no process, no open file, `.used` untouched since 08:27 |

Findings that matter for the next cleanup:

- Snapshot lanes under `~/.l/3f08/s` are APFS clones: `du` says 3.7 GiB each, deleting `repo-2` returned 55 MB. Lanes `repo`, `repo-3`, `repo-4`, `repo-5`, `repo-6`, `repo-7` hold lock directories whose owner pids are alive; `main` and `rust-mirrors` are the base lanes. None of those were touched. There is no lane collector in the repo (`snapshot/` has freeze, adopt and judge only).
- Native lane images under `.cache/b/n/m/<hash>/native/m` are four tiny images (76 to 80 MB each), all mounted; nothing worth reclaiming.
- Freed bytes inside a sparse image stay allocated on the host (`r/fixed.dmg` is 59 GB logical, 31 GB allocated, 13 GB used). Deleting files inside an image therefore never frees host space; it only frees the image's own space, which is what the build needs.
- Not touched on purpose: `u/sealed` (85 sealed implementation snapshots with pointers and their own retention), `u/l` (4 live lanes), `components/runs` (13 h old, may be referenced by the ticket), `published`.
- The waiting command already ran the repo's own collector in a loop ("freeing 14.8 GiB of idle lanes, incremental sessions and cold units"); it found nothing more because three running commands hold the rest.

## 2. Root causes

### (a) `repo cache gc` waited in the memory queue

`cache gc|dedupe|cas|clear` and `remote-cache gc` were admitted as operation `command` (2048 MB, batch, ordinary queue). A command that frees resources therefore queued behind the commands that wait for its space.

Fix, data only, using the existing `prerequisite` mechanism of the capacity decision (admitted with its minimum whatever the free memory, the queue order and the session share say; held only by a hard stop: critical pressure or active swap):

- New operation `maintenance` in `🏗️build/🔣️policy.json`: fixed 256 MB, minimum 128 MB (reserves the 512 MB estimate floor), interactive, `prerequisite: true`.
- `🛂️admission/🔣️.json` maps `cache gc|dedupe|cas|clear` and `remote-cache gc` to `maintenance`. `cache verify` and `remote-cache rotate` stay `command` (they read or swap, they do not free).
- The `prerequisite` description in the host-capacity schema names maintenance.

### (b) The headroom check measured the wrong volume

`createHonestMeasureV1` capped the image's free bytes by the host's free bytes unconditionally. That is only true for growth of a sparse backing file; a write into blocks the file already holds (or into a fixed, preallocated image) takes no host byte.

Fix: new pure `headroomWritableBytesV1` = `min(imageFree, hostFree + max(0, hostAllocated - imageUsed))`. A fixed image (allocation covers its use plus its free space) keeps its whole free space; a sparse one is capped by the host only for what it must still grow; an unknown allocation falls back to the old host cap. `createHonestMeasureV1` reads the backing file's real allocation (`st_blocks * 512`).

### (c) The 26 GiB estimate was not learned, and the learning was contaminated

- 26.0 GiB is exactly the operator's `--minimum-lane-free 27917287424`; `admitImageHeadroomV1` raises the reservation to that minimum above the 15 % share ceiling (about 10.6 GiB for this 71 GiB image). It is a hard override, not a learned value.
- The learned class (`component/e78a3e8b8cab`, cold) still said 25 to 27 GiB per command in `u/h/history.json`. Impossible: the lane quota is 16 to 19 GiB and the image used 15 GiB in total. Cause: the recorded sample was `max(lane growth, image used delta)` of a command that ran 3 to 5 hours; "uncontended" only means no other cargo command was in the headroom ledger, so cache restores, collectors and other tools filled the delta.
- Fix: new pure `headroomSampleBytesV1` (policy `estimate.trustedImageDeltaMilliseconds` = 1 h). The image delta counts only for an exclusive command that ran at most one hour; longer commands record their lane growth alone. `commandWriteBytesV1` in the Cargo launcher delegates to it and receives the command's wall time.
- Data repair (one-off, not kept): 128 history samples with a wall time over 1 h were removed from `u/h/history.json` (1031 kept, backup in the scratchpad). The learned cold component estimate is now 6.3 GiB (16 samples) instead of more than 26 GiB; warm falls back to the 3 GiB prior.

## 3. Files changed

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json` (operation `maintenance`)
- `.../🏗️build/🌡️host-capacity/🛂️admission/🔣️.json` and `🧪️tests/🧫️fixtures/🔣️.json` (table and corpus)
- `.../🏗️build/🌡️host-capacity/🛂️admission/🧪️tests/🟦️.ts` (maintenance grant test: admitted with memory short, held by critical pressure and by swap, ordinary command still waits)
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json` (description)
- `.../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🏦️headroom/🟦️.ts` (`headroomWritableBytesV1`, `headroomSampleBytesV1`, `createHonestMeasureV1`)
- `.../🏦️headroom/🧬️schema/🔣️.json` (policy `trustedImageDeltaMilliseconds`, `WritableCases`, `SampleCases`)
- `.../🏦️headroom/🧪️tests/🟦️.ts`, `🐍️.py`, `🧫️fixtures/💾️writable.json`, `🧫️fixtures/📝️sample-bytes.json` (fixture tables, Python oracle kinds `writable` and `sample`)
- `.../📚️library/🏃️process/🦀️cargo/🚪️launcher/🟦️.ts` (`commandWriteBytesV1` delegates, wall time passed)

## 4. Verdicts

- Admission and headroom tests, run as plain pinned bun with the pinned Python binding: `bun test` on the admission tests 8 pass, 0 fail; on the headroom tests 25 pass, 0 fail (includes the three new tests, each judged against the Python oracle). The Cargo launcher test file has 4 failures that need `SEMIO_TEST_ARTIFACT_DIR` and native caller capabilities; they do not touch the changed code, and its `commandWriteBytesV1` test passes.
- `repo --help` works.
- Not covered: a mounted-image integration test of the allocation probe (the probe is injected in the unit test); `repo typecheck` was not run because it queues for capacity.

## 5. Did the prototype build proceed?

No, not yet. Process 64917 loaded its code before these fixes and keeps its hard 26.0 GiB reservation: it needs 26.0 + 2.1 GiB floor + what the running commands still hold (3.9 GiB and falling over a 30 minute ramp) free in the image, and the image has 27 GiB free. It will admit when the held bytes decay and about 3 GiB more is free in the image, or sooner if something else frees space.

Fastest unblock, for the owner of that build: restart `components describe ...` without `--minimum-lane-free 27917287424` (or with about 8 GiB). With the repaired history it would reserve about 6.3 GiB, and 6.3 + 2.1 + 3.9 GiB fits the 27 GiB free now. I did not kill or edit the running process or other agents' ledger rows.

## 6. Follow-up: `repo cache gc` failing with "Native persistent receiver operation is not ready" (reference 8f39f84f)

- Stack (from `SEMIO_FAULT_DETAIL=1`): `recoverBuildGraphOptionalScopesHeadroomV1` called through `recoverRepositoryCachePartitionOptionalHeadroomV1` from the graph reclaim of `repo cache gc`. It runs after the rust and unit-cache work (hence the 270 to 410 s) and fails the whole command; the failed partition scope is rethrown at invocation settle, so it cannot be caught around the call. It fails on a fresh partition even without the preceding selected recovery and after reopening the partition (tested), so the retained image is not usable for the maintenance this recovery needs. The exact receiver transition that closes it was not found.
- Fix: `reclaimGraphOptionalV1` no longer requires an `optional` port; `repo cache gc` does not run the scoped optional recovery and reports the skip in both languages (`gc.graph.optional.unready`). The other graph phases (publications, journals, least-recently-used groups, closures, supersede, closure stores, index) still run. The Nx graph preparation path that calls the same recovery was not changed. Test: `cache-gc/🧪️tests/♻️unready`.
- The earlier SIGKILLs were a separate cause: the maintenance grant was admitted with 351 of 512 MB while the collection peaks at 468 MB, so the memory warden killed it. The `maintenance` operation is now 768 MB fixed, 640 MB minimum, still `prerequisite`.
- A concurrent edit had removed `prerequisite` from the `maintenance` operation in `policy.json`; it is restored.
- Result: `repo cache gc --reclaim=8G` now completes with exit 0. The host volume did not gain 8 GiB: the `rust` (59 GB) and `dependencies` (38 GB) images exceed the 32 GiB limit up to which macOS returns freed blocks to the host, so everything freed inside them stays allocated on the host (the gc says so itself). Lasting host relief needs those images split into images of at most 32 GiB.
- Automatic reclaim already exists: the disk-watermark controller in the warden runs `cache gc` in enforce mode at the soft and hard watermarks (state in `~/Library/Caches/semio/host-capacity/warden/disk-watermark.json`). Its runs were failing for the two causes above, which is why heavy admissions only waited. No further trigger logic was added.
