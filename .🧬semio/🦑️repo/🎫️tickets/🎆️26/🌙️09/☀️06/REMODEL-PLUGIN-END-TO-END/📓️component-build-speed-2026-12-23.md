# Component build speed, 2026-12-23

## Why nothing was reused

Two separate stores could have served the units. Both failed, for different reasons.

1. **Every changed tree starts with an empty lane.** A build lane is taken again only when its `origin` matches (`sameOrigin` in `🧵️lane/🏊️pool`). The origin is the SHA-256 of the snapshot path, and that path contains the content digest (`~/.l/34f9/c/<digest>`). One changed file gives a new path, so a new lane. The finished lanes of the builds that ended 07:29, 11:25 and 14:12 (`p84cfd9`, `p21aff6`, `p0fdf69`) are all still on disk, about 3.1 GB each by `du`.
2. **The shared unit store is squeezed to 1 GiB.** Its cap depends on free disk. With about 8 GB free against a reserve of 24 GiB it falls to the 1 GiB minimum. The collector freed 1.7 GB in the 10:00 hour, 2.2 GB in the 11:00 hour and 3.4 GB in the 13:00 hour. Of the 952 units published by the 10:43 run, 11 still have an entry now; of the 13:29 run, 110.

It was not a changed toolchain, profile or base crate for most units. Unit keys of the 10:43 run against the 13:29 run (`u/x/g.jsonl`):

| Units of the 13:29 run | Count | Time in the compiler wrapper |
|---|---|---|
| same key as at 10:43, compiled again | 645 | 1,435 s |
| changed key | 307 | 2,696 s |
| of these, own source changed | 15 | 160 s |

The other 292 changed units follow from those 15 through their dependencies. The first is `semio_framework_tool_run`, a base crate. The times are per unit and include waiting inside the wrapper; two units can run at once, so they do not add up to wall time.

## Where the time went (build 13:03 to 14:12, 69 minutes)

| Step | Time |
|---|---|
| Prepare and capture the snapshot | 2.5 min |
| Descriptor emitter, a native program (`descriptor-emitter-prerequisite`) | 22.5 min |
| Compile the 952 units of the component | 37.6 min |
| Descriptor, optimize and transpile stages after the last unit | 5.6 min |

The rest is start-up. The 44 minutes are the last two steps plus their start.

The emitter also began in an empty lane (`q1f487e`, "0 compiled units read"). It uses product lanes, whose key contains the source digest and the snapshot path. At 10:35, with an unchanged snapshot, it read 568 finished units and took about 7.5 minutes.

### One compiler at a time

- Exactly one compiler ran for 2,004 of the 2,257 s of the compile step, two for 144 s, none for 110 s. The script allows two (`CARGO_BUILD_JOBS=2`).
- In 873 of 1,316 samples a unit was waiting while at most one ran. In 769 of those the host had more than 6,000 MB available. In 256 the admission was frozen, which the log explains with swapping.
- The limit in the way is the memory grant of the build, not the machine. Example 14:04:39: the grant was 2,575 MB, the compilers' share of it 912 MB, so the driver's own processes took about 1,660 MB. A unit of 356 MB waited 40 s.
- The grant grows for one unit that is too big for it. I saw no growth so that a second unit can run.

### Declared and measured memory per compiler

Median peak 245 MB, 90th percentile 531 MB, 99th 1,311 MB, largest 3,051 MB. The prediction is 1.15 times the peak in the median and 1.98 times at the 90th percentile. The predictions are reasonable; they are not the problem.

### Critical path

The report names 2,233 s, but it marks all its dependency edges as inferred, and one entry is a wait of 2,099 s. With one compiler running, that is mostly the queue, not a real chain. Without dependencies, 2,292 s of compiling would need at least 1,146 s with two compilers, 764 s with three.

## Correction: lanes cannot be shared between snapshots

My first proposal was to reuse a component lane for the next snapshot. It would not have worked. The three finished lanes have 968 Cargo unit ids each, and only 71 are common to two of them. The sources are read through a mirror folder whose id differs per snapshot (`.cache/w/129fa6f831`, `8962a49be2`, `e3cd554097`), and Cargo puts the path of every crate outside the Hub folder into its identity. The rules that keep lanes of different sources apart stay unchanged. They came from a real failure on 9 December (stale macro crate, `cad-cut-cargo-fingerprints.md` in the CAD ticket).

The shared unit store has keys without paths and can serve both steps:

| Step | Same key as in the build before | Time in the compiler wrapper for those |
|---|---|---|
| Component, 10:43 to 13:29 | 645 of 952 | 1,435 s |
| Descriptor program, 10:12 to 13:06 | 596 of 618 | 1,398 s |

A hit takes 65 ms in the median.

## What is implemented (live, and as a patch for `~/.rb/pg`)

1. **Units are stored compressed when store and lane are on different volumes** (replaces fixes 1 and 2). Here every stored unit is a real copy, because the store is on the system volume and the lanes are on SemioBuild. Both unit sets are 4,179 MB raw and about 875 MB compressed (estimated from a sample). The cap is 1,074 MB and collection starts at 966 MB. No cap, reserve or disk protection was changed. On one volume the existing free clone stays.
2. **The memory grant widens for a waiting second or third compiler** (fix 3). The request goes through the shared memory queue with its floor of 3,276 MB, which I did not lower. It is only made while the memory guard is calm, waits at most 2 s, and is not repeated for 15 s after a refusal. The room goes back after 5 s without a waiting unit, and under pressure as soon as one compiler is left. Running compilers are not stopped.

Patch: `🩹️component-build-speed-2026-12-23.patch` (second version, 15:25, SHA-256 starts with `66b1a3dd99f4321f`), 23 files, from the root of `~/.rb/pg`: `patch -p1 < <patch>`. It contains the newer store files of the live tree, because pg's store did not know the compressed format.

## Not changed

- **Final step:** 278 of 336 s are `optimize` (wasm-opt). A cache by input digest exists already. It misses because the module changes with every source change. Only a cheaper optimization level would help.
- **Descriptor program:** stays a release build. With the store working, 22 units would have been compiled at 13:06 instead of 538.

## Tests

| Suite | Result |
|---|---|
| new: store on another volume, damaged and foreign files, refused writes, four processes at once | 10 pass live; 9 of 10 pass in pg staging, the four-process test cannot run there |
| new: a unit with compressed objects is found, restored, uploaded | 1 pass, live and pg |
| new: compiler wrapper with real rustc and a sound, damaged, missing or unwritable store | 4 pass live |
| new: grant width | 11 pass, live and pg |
| existing store and collector suite (`cas`) | 78 pass, live and pg |
| existing unit store, lanes, product lanes, admission | same failures as before the change, none new (live and pg) |
| real compiler outputs over both real volumes, 120 files | 409 MB to 37 MB, all identical, 9 ms to store, 3 ms to read |

Not run: type check, any test with real Cargo, a real component build. Those wait for the running build.

## Failure cases

| Case | Result |
|---|---|
| damaged compressed file | recognised by its SHA-256, removed, the unit is compiled again |
| missing file | the unit is compiled again |
| store cannot be written | the compile still ends with status 0 |
| disk full while storing (real 24 MB volume) | 8 writes failed with ENOSPC, no half-written or temporary files, the 32 stored files were intact |
| four processes store, read and delete the same files | right content or a miss, never wrong content |
| request for more memory fails or is never answered | units run one after the other as before |
| build ends while a request is open | the memory goes straight back |
| two builds compete for the same memory | both finish, never more borrowed than available |

The review found one real gap in the first version of the patch: only the length of a compressed file was checked. In a trial 177 of 300 files with one flipped bit gave wrong content without an error. The second version checks the SHA-256 on every read. Uncompressed files in the store are not checked when they are restored; that was so before and is unchanged.

## Measuring

- **Two builds are needed.** The store holds hardly any usable units now, so the first build with the patch still compiles almost everything and fills the store. Only the second one shows the reuse.
- With `CARGO_BUILD_JOBS=2` at most two compilers run. Three need `CARGO_BUILD_JOBS=3` in `🐍️playground-component.sh`.
- Older sealed copies of the repo tools do not know compressed files. They treat them as missing or may delete them. That costs reuse, never correctness. After the first build, count the `*.z` files in `~/.cache/semio/cas/v1/o`.
- The three old lanes are no longer needed for the test. Each frees about 2.8 GB.

Estimates for the second build, not measured: remodel-only 15 to 20 minutes, a base-crate change 25 to 35 minutes.

## First real use, 17:18 to 17:50: no reuse possible yet

The space build stored 909 units compressed without a fault. At its end 22 of them were still usable; the entries of the other 887 were gone.

- **Cause:** every five minutes during a build, the cleanup of the unit cache calls the installed `repo` binary. Its Rust pruning (`🧽️prune`) takes an entry for lost when the uncompressed file is absent. It removed 308, 187, 130, 97, 64 and 101 entries (`u/y/evictions.jsonl`, records without a reason, 17:22 to 17:47). I missed this reader when I listed them.
- **Effect:** no reuse. No wrong result: a missing entry only means compiling again.
- **Source fix (live):** `lost` now asks `store.forms`, which knows both file forms; new test case in `prune.json`, the Python oracle agrees. **The Rust side is not compiled and its test has not run**, that needs Cargo.
- **Still needed:** builds must call a `repo` binary with this fix. `SEMIO_REPO_BINARY` selects the binary the cleanup calls.
- The build itself failed for another reason: `semio-os-infinite-board-dag-model` in `~/.rb/pg` uses names that `ui_styling::metrics` and `node_style_colors_and_lod` do not have there (first error: E0432 `dag_label_compact_paint_px`).

## Everything that reads or deletes in the unit store (searched again, 17:55)

| Who | Code it runs | Compressed files |
|---|---|---|
| compiler wrapper, build-script wrapper, uploader, seed (TypeScript in pg) | pg, patched | known |
| cleanup during a build, TypeScript part | pg, patched | known |
| **cleanup during a build, native part** (`repo cache gc --area=cargo-unit-hashes`) | **installed `repo`** | **unknown: removes the entries.** Proven on a test store: 0 of 40 compressed entries kept, 40 of 40 raw ones |
| **resident service host, pid 23604, since 09:27** (collects the shared store at intervals of 10 minutes) | **old code in memory** | **unknown once the store is over its cap.** Test with the code of before 13:41: 23 of 40 files deleted although entries refer to them; the current code deleted none |
| `repo cargo` hooks, lanes, `retire` (Rust) | installed `repo` | go through the same entry pruning or by age, not by file form |
| remote-execution worker, revision and graph capture (TypeScript) | live | look for the raw file and fall back |
| other machines | none | have their own store; the fleet cache is off for these builds |

The build starts its cleanup with a fixed list of variables. `SEMIO_REPO_BINARY` and `SEMIO_CAS_ROOT` were not on it, so setting them in a script alone has no effect.

## The switch

1. `🩹️collector-environment-2026-12-23.patch` for pg: both variables reach the cleanup. Live is changed, with a test.
2. `🐍️build-cache-cleanup.sh`: builds only the cleanup command as a small `repo` program (`🦀️cache-cleanup`), checks it with `🧪️cleanup-check.sh`, then writes `🗑️generated/repo-binary.path`. Every other command goes to the installed `repo`. The full program has 97 MB and was not needed.
3. `🐍️build-store.sh`, sourced by `🐍️playground-component.sh`, `🐍️hub-acceptance-run.sh` and `🐍️build-os-hub.sh`: an own store in `~/.cache/semio/cas-components`, so the old service never touches it. It has the usual cap and reserve rules, at least 1 GiB, so up to about 1 GB more disk while the disk is short. Works only when 1 and 2 are in place, otherwise builds run as before and say so.

Open: remodel, `space` and `os-hub` share this 1 GiB. The estimate of 875 MB was for remodel alone.

## If the program cannot be built

I found no setting that pauses the cleanup or excludes a store below its cap. Possible without Cargo: a shell script as `SEMIO_REPO_BINARY` that answers this one command with `bytes=0` and passes everything else on. Then compiler temporaries are not cleaned during our builds. It also needs patch 1.

## Cleanup program ready (19:09)

- Built from the live tree in 30 s; check: raw 40/40 kept, packed 40/40 kept. Published in `🗑️generated/repo-binary.path` at 19:09:46.
- The first attempt (19:07) failed offline because `~/.cargo` holds no crates; `🐍️build-cache-cleanup.sh` now uses the crate home of the component builds (`/Volumes/SemioBuild/state/b/r/m/cargo/home`), as long as `CARGO_HOME` is not set.
- The collector patch is in `~/.rb/pg`. The Hub run started at 19:09 and logs the new store and the new cleanup program.
- Not run: the Rust unit test of the prune change. Not yet shown: reuse in a real build. The store starts empty, so the first build only fills it.

## Hub run 19:09–19:42: no test of the store

- The run never compiled a unit. First attempt: 0 units, ended by SIGTERM after 87 s (sender not recorded; 37 MB could still be granted, 3072 MB were wanted). It then waited 20 minutes for 5 GB of free memory and stopped at 19:42:58 because free disk was below 6 GB.
- `~/.cache/semio/cas-components` does not exist yet, so nothing was stored or reused there.
- **Side effect of the switch.** The entry index (`/Volumes/SemioBuild/state/b/r/m/u`) is shared by both stores. The first cleanup with the new, empty store (19:21:02) therefore dropped 678 records whose objects were in the old store. At 19:27 the host's disk guard then removed the remaining 521 MB from the old store. Builds that use the new store would have started cold anyway; a build with the old store now starts cold too.
- **Rule from this:** every build on `/Volumes/SemioBuild/state` has to use the same store. One build or cleanup there without `🐍️build-store.sh` drops the records of the new store in the same way. Clean solution: one index per store.
