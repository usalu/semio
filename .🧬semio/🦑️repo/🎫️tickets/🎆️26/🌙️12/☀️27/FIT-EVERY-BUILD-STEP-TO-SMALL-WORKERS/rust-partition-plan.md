# 🧱️ A home for the hub's Rust partition (plan, 2026-12-27)

Nothing was changed. "Read" means from source, receipts or listings; **(G)** marks a guess. `L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`.

## Recommendation

1. **Declare `.cache/b/r` as a directory partition**, the kind `.cache/b/l`, `d` and `o` already are on the hub (`fixed.dir` + `image.json`). No image now. Keep the funded lane `p-16c1dec9` for the TypeScript compiler.
2. **Keep the 19 GB**: rename `m` out, birth, rename the entries back to the same paths.
3. **Code comes first** (build orders A, B, C at the end; not built, not decided), then a **scratch trial** (section 6), then the steps. `partition-delete-guard-stage` must be live and promoted before the birth.
4. This ends the moving of `m` and the `partition image rust is missing` refusals. It does **not** give `repo cargo` a case-sensitive store.

## 1. Which home

| Kind | Created by | Picked up without code changes |
| --- | --- | --- |
| Image at `r` | `openRepositoryCachePartitionV1(…,"rust")` when the host can spare it | TypeScript yes. Rust custody **no** (below) |
| Directory partition at `r` | same function, automatically when it cannot | TypeScript readers yes; its compiler refuses a case-folding store and takes the funded lane. Rust as today (plain `m`) |
| Funded lane `p-16c1dec9` | `provisionDarwinCompilerSubstrateV1` (`tools setup all`, `dependencies`, first `run`/`cargo`) | TypeScript compiler and collector yes. Rust never |

- **Rust custody cannot succeed on this hub, whatever `r` is.** It opens the lease namespace `l` with the *mounted* backend (`🔒️custody/request.rs`, `compiler_partition`), and `l` is a directory partition. It would answer `store-Unavailable:identity`, which is a listed reason, so it falls back. Read, not run. If it answered anything else, `repo cargo` would refuse outright: step 6 tests this.
- **Case sensitivity** is required by the TypeScript compile paths (no fold guard for compiler output names); the funded lane serves them. `repo cargo` builds on the case-insensitive volume, as on Windows.
- **One lane for both sides:** no. Rust does not know it, its filesystem is 11.5 GiB (content 19 GB), and it cannot grow.

## 2. Size

- Policy: rust 96 GiB, host floor 32 GiB (10 % of 926, capped). Free now: 32 GiB (`df`; 37 an hour earlier).
- **No image can be born today.** It needs 40 % of (free − 32 GiB) ≥ 8 GiB, so ≥ 52 GiB free; about 80 GiB to hold 19 GB; 272 GiB for 96 GiB. Below that the code declares a directory partition with an **8 GiB** envelope.
- An image is sparse (`fixed.dmg`: 12.3 GB long, about 2.2 allocated) and does not take its size at once. Its capacity is pinned by the receipt; a new one applies at the next birth. A directory partition reserves nothing.
- The birth should pin **48 GiB (G)**: lanes are 29.7 GiB by file size, unit-cache budget 24. The 8 GiB default is below the content, and what a collector or an admission then does is unverified.

## 3. The 19 GB

A rename on one volume, back to the same path, keeps inodes, hard links, clones and every absolute path. No copy, no extra space. Giving them up frees about 19 GB, but rebuilds ten lanes cold and refetches `cargo/home`; the rebuild cost is unmeasured. Copying into an image would break sharing **(G)** and there is no room.

Do not let the birth move it: the quarantine to `r-stranded-<ms>` only takes a tree of plain files and folders. With a link inside, the whole `r` can instead be retained as `.cache/b/birth-<digest>` (read, not tried), which the `leaked-births` sweep removes.

## 4. What moves `m` today, and interim steps

- `readAuthoredNxCacheDirectoryV1` (`L/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/🟦️.ts:82`) asks for `.cache/b/r/m/nx/artifacts`, and `imagelessMountSettledV1` renames `m`. **So everything that starts Nx is banned on the hub until step 8**: `repo run`, `run-many`, `affected`, `repo graph --graph-policy=fresh` (not followed one by one; paths built at run time could be missed). Rust-side `repo cargo` and `repo stage cargo` have no such mover.
- **Fixing only the Nx question is not enough.** The folder's existence changes nothing. Comparing without `machinePathV1` removes that rename, but a few lines on the Nx path opens the rust partition in create mode, and the birth moves the content anyway.
- **A hand-written `fixed.dir` or receipt:** not advised. It is a backing no code wrote; readers would refuse or rebirth it.
- `partition-move-guard-stage` only protects for 10 minutes after the last write.
- So the only interim step is the ban.

## 5. Before step 2: who is paused

`partitionUseV1({paths:["<repo>/.cache/b/r"]})` (`partition-use-stage`) must answer `free`: no open file, working directory, lock, lease, or write for 10 minutes; `unknown` counts as busy. Waiting is not enough: the cache role writes below `r/m/u` itself (unit retirement, about every ten minutes; `retire.stamp` is not on the check's bookkeeping list), as long as the quiet time. **The pause is the main session's order.** In this order:

| Who | Pause | Resume | Meanwhile the hub lacks |
| --- | --- | --- | --- |
| Builds: every session's `repo cargo`, `repo stage cargo`, compiling stage tests, `repo cache gc` | announce the stop | lift it | Cargo |
| Offload (inside builds; `offload-workers.json` changed after 16:10, written by builds **(G)**) | stops with the builds; switch `SEMIO_OFFLOAD=never` | unset | offloaded compiles |
| Uploader (detached `… unit-cache/📜️script.ts fleet-upload`, runs from `r/m/u/sealed`, heartbeat writes) | **while the cache role still runs**: let it drain; it exits after 15 min idle. With the role down it would wait for ever. Ending its process also works, the spool stays on disk **(G)** | the next build starts it | uploads of hub-built units |
| Cache role (`sidecar/🟦️.ts cache`, topology child `build-cache`, server only) | **no `repo` command pauses one role (none found).** Either `SEMIO_FLEET_SIDECARS=build-agent,build-scheduler,compile-health,fleet-power,fleet-host,fleet-mesh` in the daemon's environment and restart the daemon, or `"enabled": false` for `build-cache` in `🗺️topology/🔣️.json` (a landed change; whether a running daemon rereads it is unverified). Killing it does not help, the daemon restarts it | remove the variable and restart, or revert | **the remote cache of the whole fleet** (40 000 requests a minute in its log at 16:24), fleet facts, unit retirement, store re-measure and collection pickup |
| Whatever else the check names (mesh emergency tier, other build-agent roles) | as named | | |

The hub is without Cargo and the fleet without the hub's cache from here to step 6: at least the quiet time; the birth's duration is unmeasured.

## 6. Scratch trial (the main session runs it, before anything on `r`)

It needs A (or a throwaway script making the same calls); best as A's own test, through `repo stage test <A stage>` in a sandbox checkout under `.cache/test-sandbox`, on the same volume.

1. Record `df -k /System/Volumes/Data`. Free space must be the real 32–40 GiB, not pinned by the test.
2. In the sandbox make `.cache/b/r/m/u/l/pdemo` with a file, a hard link to it, a clone (`cp -c`) and a symbolic link. Record `find <sandbox>/.cache/b/r/m -exec stat -f '%i %l %z %N' {} +`.
3. `mv <sandbox>/.cache/b/r/m <sandbox>/.cache/r-keep`.
4. Birth with backend `directory-partition` and capacity **48 GiB**. Pass: `image.json` says 51539607552 (not clamped to free space); no refusal for host space; `v`'s inode = `mountDirectory.ino`; `df` practically unchanged.
5. Move back as in step 5 below. Pass: same inodes and link counts as in 2.
6. One admission: open the partition again in `existing` mode and reserve one small write. Record the verdict. `floor` is possible: a write is refused when free space minus the write falls below the 32 GiB host floor, whatever the capacity. **WRONG, corrected 30 December: nothing calls that rule but its own test, see `rust-partition-floor-2026-12-30.md`.**
7. Close and check no lease of the sandbox is left. Cleaning the sandbox is the main session's call.

If 4 or 6 fails, the 48 GiB number is wrong: stop and decide the capacity again.

## 7. Steps

Preconditions: A, B and C live; `partition-use-stage`, `partition-move-guard-stage` and **`partition-delete-guard-stage` live and promoted** (the running roles and the birth command execute that code). Without the last one, a receipt whose `fixed.dir` is missing makes today's torn-receiver path move the partition aside and **delete** it, since it holds only plain files. Its stage comes after `partition-use-stage`, `foreign-root-stage` and `partition-move-guard-stage`. The trial passed.

| # | Step (from the repo root, every `repo` with `SEMIO_REPO_SELF_REINSTALL=off`) | Changes | Verify | Back |
| --- | --- | --- | --- | --- |
| 1 | Tell remote-cache-exec; **it records the witness** (`live-state-witness.py before.json`) | nothing | it confirms | — |
| 2 | Pause as in section 5; wait for `free` | processes only | answer recorded | resume |
| 3 | `mv .cache/b/r/m .cache/r-keep-20261227` (outside `.cache/b`, same volume) | `m` leaves | `ls -A .cache/b/r` empty; lanes in the keep folder | `mv` it back to `.cache/b/r/m` |
| 4 | `repo cache birth rust` (A), 48 GiB | `r/{image.json,fixed.dir,m,v}` | as trial step 4; inode of `m` differs from `v` (attached, as in `l`); if not, stop | `mv .cache/b/r .cache/r-failed`, `mkdir .cache/b/r`, undo 3. Whether `l` keeps a record of the birth is unverified |
| 5 | Move the content back, see below | content returns | the two name checks | move the moved names out again |
| 6 | One small `repo cargo check` | builds into `m` | the usual "partition is unavailable" notice, exit 0, warm lane. `custody refused` → go back | undo 5, 4, 3 |
| 7 | **remote-cache-exec records `after` and compares**; `repo show projects` | nothing | only `r` differs; no refusal | as 6 |
| 8 | Resume the cache role, then **the real test**: Nx once, watched, one small `repo run <target>`; **remote-cache-exec compares before and after** | Nx artifacts in `m/nx` | no `stranded` line, no `r-stranded-*` or `birth-*`, inode of `m` unchanged, lanes intact | stop builds; move lanes from `r-stranded-<ms>` back into `m`; if the partition is damaged, undo 5, 4, 3; restore the Nx ban |

**Step 5, exactly.** `mv -n` skips an existing name without a word, so compare lists:

```
T=<this ticket folder>
ls -A .cache/b/r/m | sort > "$T/born.txt"            # the birth's own entries: read them first
ls -A .cache/r-keep-20261227 | sort > "$T/kept.txt"
comm -12 "$T/born.txt" "$T/kept.txt"                 # must print nothing, else stop before moving
while IFS= read -r n; do mv -n ".cache/r-keep-20261227/$n" .cache/b/r/m/; done < "$T/kept.txt"
ls -A .cache/r-keep-20261227                         # any line is a leftover: stop
ls -A .cache/b/r/m | sort | diff - <(sort "$T/born.txt" "$T/kept.txt")   # must be empty
```

(Never replace `m` itself.)

**Time limit of the keep folder.** `.cache` is the ledger's `native` root; a name no area declares is collected after **7 days** unused (`undeclaredUnusedAgeMs` 604800000, quiet 1 h; the 14 days belong to the repository cache root). No size budget applies to such entries. The mesh tiers look only at `.cache/b`, the declared partitions and `.r/u` (read). Move it back the same day; if the plan stops at step 3, undo step 3.

## 8. 25 December, and not again

- **(G)** The mesh emergency tier: its policy lists `b/r` among the partitions; below the floor it renames an unheld one to `birth-<digest>` and may remove it later. `m` was made anew at 22:16:51 by the Rust fallback. No audit line from that day and no `birth-*` folder is left, so this is not proven.
- A directory partition gets **no** protection by itself: between builds nothing holds it, and it stays on that list. Needed: take `rust` off the emergency's whole-partition list (keep its `rustContents` trimming of idle lanes), or make the emergency ask `partitionUseV1` (`partition-use-mesh-stage`). Keep the free space above the floor.

## Build orders (nothing built; the main session decides)

- **A. Birth command** `repo cache birth rust --capacity=<GiB>` (en/de). Opens and closes the partition with backend `directory-partition`, pins the stated capacity (today's sizing would give 8 GiB), starts no graph and no Nx. Refuses if `r` already has a receipt or a non-empty `m`, or if the check does not answer `free`. Test: the trial of section 6.
- **B. `cargo-stores-stage` resolver.** A receipt without a mount is `plain` with the budget rule; a mounted receipt stays `image`. Shared fixture row, Rust twin, Python oracle.
- **C. Emergency tier.** Remove `rust` from `Policy.disk.emergency.partitions` in the mesh schema; keep `rustContents` (idle lanes). Test: below the floor, an unheld `b/r` is not set aside. Takes effect only once the mesh program is updated on the hub. `emergency-ends-fleet-jobs-only-stage` works in the same tier: agree the base first.

## Later, separately

To give `repo cargo` the case-sensitive store: the custody must open `l` with the backend it is anchored to, and accept a directory partition or the funded lane. That is Rust code and a new native binary, which nobody publishes without the user.

## Addition, 27 December 16:30: the cache role keeps running

Agreed with remote-cache-exec, who owns the role and withdrew the objection about pausing it (read in its code, not tried). **This replaces everything above about pausing the cache role in step 2.**

A pass of the role in the gap does no harm: it fails to write `retire.stamp`, ends quietly, creates nothing. Passes come about every ten minutes, under pressure as close as 42 seconds, so timing the gap between them is no basis.

Conditions before step 3:
1. `reclaim-stamp-root-stage` is live **and the role runs it**. The cache server notices changed code itself, waits for a short quiet period and hands over to a successor without a gap: minutes, not hours (corrected by remote-cache-exec, 27 December; seen at 16:19). It confirms with one line and the start time of the process before the switch. Without it the role may create `m/u` in the gap, which collides with the content coming back.
2. No reclaim can start in the gap: `reclaim-target-stage` is in force and more than the reserve (27.8 GiB) is free with a margin, or the last start in `reclaim.stamp` is less than 50 minutes old. Under the old rule this does not hold.
3. No Rust build, uploader or offload client: `partitionUseV1` with `quietMs` 60000 answers `free`. If it catches a running pass, wait and ask again.
4. `partition-delete-guard-stage` is live and promoted (as before).
5. **Nobody lands anything during the gap.** Landed code that the role uses can start its handover, and the new process begins with a pass. Harmless by reading once condition 1 holds, but a needless risk. The main session stops landings for these two minutes.

State of condition 2, 27 December evening: remote-cache-exec concludes from the behaviour that the new reclaim rule is in force (five passes with 32 to 38 GiB free, no reclaim). Free space is checked again right before the switch.

**Limit for the whole gap, step 3 to step 5: two minutes; go back if it takes longer.** The duration of the birth and of renaming the entries back is unknown and is measured in the scratch trial.

A switch to skip passes is not built: a forgotten one would let the cache grow unnoticed.
