**⚠️ Not without lean-builds (1 January 2027, 06:28). The warning of 05:17 was wrong: `repo cargo` failed there because the private repository had been renamed between birth and build; repeated at an unchanged path it builds before and after the birth. The six files stay live for now.**

# 🌱️ The Rust partition of the hub: the step, and what happens if it breaks off

30 December 2026, 19:35. Continues `rust-partition-plan.md` (section 7). For the main session, which carries the step out.

## State

| Precondition | State |
|---|---|
| A `rust-partition-birth-stage` (6 new files, bases current) | test green: 3 pass, 0 fail, 39 checks, exit 0, 19:29, by hand in its write-protected copy, not the official run. Earlier reds of today were faults of the copy. Types and promotion check: not run. **Must land first**: the step starts its script |
| `partition-use`, `partition-move-guard`, `partition-delete-guard` | live by the comparison of 28 December; whether the running roles have them was not checked |
| C, the mesh leaves a plain `r` alone | NOT live, held in mesh 42 (worker-readiness). Below 24 GiB free the installed clean-up can take `r` whole, before and after the birth. Free now: 42 GiB |
| `r` is free | `partitionUseV1` says so only after 10 minutes without a write. The compile of the fleet programs (up to 42 minutes) comes first; worker-readiness tells when it is through |

## Measured in the scratch trial of the test (real program, 48 GiB)

Birth 14.6 s, moving the contents back 0.3 ms, disk changed by 6 MiB, contents readable after opening again. Not tried: `repo cargo` and a graph read on the born partition; that is step 6 on the hub itself.

## What the 48 GiB are (question of the main session, 30 December, 20:55)

**In one sentence:** the birth takes almost nothing at once (6 MiB of change measured in scratch, two small files and an empty folder by reading), 48 GiB is only an upper limit written into a receipt, and the contents may grow up to it as far as the disk has room.

- Read in `📁️directory/🟦️.ts` (`allocateNativeDirectoryV1`): it makes a folder, writes one small file with the limit and flushes it. No image, nothing reserved, nothing booked. The partition `l` of the hub is of the same kind today: a limit of 64 MiB, two files of 191 and 204 bytes.
- What may grow: the Rust cache, as today. Today it has no written limit at all; the birth adds one.
- When the disk has less than the limit: the birth is not refused, the limit is not lowered, and NO write is refused for it. **Corrected at 21:00:** an earlier text here said that writes are refused under 32 GiB free. That was wrong: the rule exists but only its own test calls it (`rust-partition-floor-2026-12-30.md`). Under 24 GiB free the installed clean-up may take `r` whole, born or not.
- The kernel sets no limit on the folder. A program that writes without asking the admission is not stopped. Whether `repo cargo` asks for every write is NOT checked.
- **What decides instead:** after the birth the Rust side refuses its special store for another reason than today. Expected is one that lets `repo cargo` fall back to the plain store; NOT proven. Any other ends every `repo cargo` build with exit 2. This reason must be seen in a private repository before the birth touches the hub.
- No disk image is attached on the hub by this, by reading: `r` becomes a folder, `l` is one already. The test does attach a small one, for the lease partition of its own private repository.

## Steps (repository root, `SEMIO_REPO_SELF_REINSTALL=off`, no `repo cargo` and no `repo run` meanwhile)

1. Witness before: remote-cache-exec's `live-state-witness.py`, plus the listing of `.cache/b/p` (names, inodes, sizes, times).
2. `mv .cache/b/r/m .cache/r-keep-20261230`
3. The birth script with `birth rust --capacity=48`
4. Move the names back one by one, with the two list comparisons of section 7, step 5.
5. One small `repo cargo check`, then one graph read.
6. Witness after; compare. Only `r` and the lease partition `l` may differ.

## If it breaks off

| Where | What is there | Way back |
|---|---|---|
| after 2 | `r` empty, contents whole in `r-keep-20261230` | `mv .cache/r-keep-20261230 .cache/b/r/m`. If a build made a new `m` meanwhile: set that aside first, never merge |
| 3 refuses | nothing changed; the program refuses before it creates or moves anything | as above |
| in the middle of 3 | the empty shell is gone, `r` is missing or half born; contents untouched in the keep folder | `mv .cache/b/r .cache/r-failed` if it exists, `mkdir .cache/b/r`, then as above. Do not start a graph read before that: it could bear `r` itself with the small default of 8 GiB |
| in the middle of 4 | each name is a rename on the same volume, so it is either here or there | go on with the remaining names, or move the moved ones out again |
| 5 fails | contents whole in `r/m` | move the names out, then as in the middle of 3 |

The keep folder must be back the same day: an undeclared name below `.cache` is collected after 7 days.

## `p` stays untouched

- Read: the program accepts only the word `rust`; it opens the partition `l` for its lease and `r`. It names no other partition, starts no graph and no build.
- Not proven on the hub. The proof is the comparison of the two listings of `p` in steps 1 and 6. The cache server goes on writing in `p`, so its own new files will show; nothing may be missing, and the inode of `p` and of its existing folders must be the same.
- Step 5 reads the graph for the first time since the image was missing. I have not checked whether that opens `p` and wants to repair it (`p` has an empty `fixed.dir` and no receipt). **This must be answered by reading before step 5**; until then the step ends with 4 and a `repo cargo check`.

## Brought up to date, 1 January 2027, 05:02

**Why now:** since the import cure (04:54:13) this is what stops `repo run` on the hub: "Cache partition .cache/b/r: its content stays, because retire.stamp was written 0 minutes ago" (04:59:22). The hub's graph queries (`show project`) are refused for the same missing receipt.

| | 30 December | now |
|---|---|---|
| Content of `.cache/b/r/m` | 19 GB, ten lanes | 45 MB: `u` 32, `cargo` 13, two small ones (built anew since 31 December, 12:47:48) |
| If the content were lost | days of building | made anew by the next builds (read from its kind, not tried) |
| Free disk | 42 GiB | 42 GiB |
| Who writes there | builds, uploader, cache service | seen today: only the cache service, `m/u`, last at 04:58:32 |
| Stage A `rust-partition-birth-stage` | not landed | not landed; sum ccd01387…, 6 new files, reach clean, tests queued 05:01, types not run |

**The steps stay as written above** (2 to 6). What is different:
- **Waiting for 10 quiet minutes is not possible**, the cache service writes about every ten minutes. Not needed either: once `m` is moved aside, the birth only finds an empty shell. Begin right after a pass (time of `retire.stamp`), so that the next one is some minutes away.
- **If a pass falls into the gap after all:** the birth removes the shell with `rmdir`, which refuses as soon as something lies in it; the program then ends with "content" and has changed nothing. Move what arrived aside, and start again after the next pass.
- **Limit for the gap: two minutes.** Measured in scratch: birth 14.6 s, moving back 0.3 ms.
- No `repo cargo`, `repo run` or stage test with Cargo on the hub from step 2 to step 5. Landings rest for these minutes.
- Use today's date for the keep folder: `.cache/r-keep-20270101`.

**Proof afterwards:** the same `repo run … --dry-run` as at 04:54, then `repo show project semio-hub-stdio-media`.

**Not proven, as before:** which reason the Rust side gives for its own store after the birth. If `repo cargo check` ends with exit 2, go back at once (table above). On the hub only its own tools build there, no work for other Macs.
**Still to be answered by reading before step 5:** whether the first graph read opens `p` and wants to repair it.

Carried out only on the coordinating session's word.

## Tried in a private repository, 05:09 to 05:16: THE STEP MUST NOT BE DONE
`birth-trial/cargo-after-birth.test.ts`: a repository of its own with a clone of `🧰️framework`, a tiny crate, the birth program of the stage.

| | `repo cargo … check` |
|---|---|
| before the birth | exit 0, 14.6 s, plain store, lane `pf5ffa` |
| after the birth | **exit 2 after 120.2 s: "Compiler partition custody refused: Unavailable(LeaseTransaction)"** |
| once more | the same, 120.4 s |

`LeaseTransaction` is not among the five reasons after which `repo cargo` takes the plain store (`🛟️native-fallback/🧬️schema/🔣️.json`). So with a receipt in `r` and a folder partition in `l` every `repo cargo` ends. Earlier runs of this trial at 05:04 and 05:05 proved nothing: the command had used the hub's own store there (lane `pdcd4e`).
Limit: the repository was renamed between birth and build, so a path kept in the lease store could play a part. Not separated; for the hub the result is enough to leave it.

**By day instead:** an ordinary command takes a plain store with content as it is and marks it, without `image.json` (`plain.dir`, which one check already accepts), and never moves it. To be tried in the same way: `repo cargo` AND `repo run`.
