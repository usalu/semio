# 💽️ Which of our code forces drive flushes on the hub (28/29 December 2026)

Read-only investigation, 01:00 to 01:10. Scratch: `~/.local/share/semio/rce-logs/20261228/flush/` (`hits.txt` raw grep, `spy.c` + `t.mjs` + `spy.out` call tracer). Marks: **[M]** measured, **[R]** read in source or documentation, **[E]** estimated from the code.

`R/` = `🧰️framework/🛍️products/🦑️repo/🔨️modules`, `W/` = `R/🤝️shared-worktree`, `B/` = `R/📚️library/🏗️build`.

## 1. Which call reaches the drive on macOS

| Call | Drive flush | Evidence |
|---|---|---|
| `fsync` | No. Data goes to the drive, its cache is not flushed | [R] `man 2 fsync` |
| `fcntl F_BARRIERFSYNC` (85) | No flush; fsync plus an ordering barrier | [R] `man 2 fcntl`, `sys/fcntl.h` |
| `fcntl F_FULLFSYNC` (51) | Yes. Drains the whole device queue and drive cache; data fsync'ed earlier on the same device is persisted with it | [R] `man 2 fcntl` |
| Rust `File::sync_all` **and** `sync_data` | `F_FULLFSYNC`, both | [R] toolchain 1.94.0, `std/src/sys/fs/unix.rs:1381-1402` |
| Node `fsync`, `fdatasync`, `FileHandle.sync` (libuv) | `F_FULLFSYNC`, else barrier, else fsync | [R] libuv `v1.x` `src/unix/fs.c`, `uv__fs_fsync` (not traced on the hub's Node 24) |
| **Bun 1.4.2** `fsyncSync`, `fs.fsync`, `FileHandle.sync`, `writeFileSync{flush:true}`, directory fsync | plain `fsync` | **[M]** `DYLD_INSERT_LIBRARIES` tracer on `fsync`/`fdatasync`/`fcntl` |
| **Bun 1.4.2** `fdatasyncSync`, `FileHandle.datasync` | plain `fdatasync` | **[M]** same |
| **bun:sqlite** (Apple system SQLite 3.54.0, source id ends `aapl`) | defaults: `synchronous` 2 (delete) / 1 (WAL), `fullfsync` 0, `checkpoint_fullfsync` 1. A delete-journal commit is 4 x `fsync`. With `fullfsync=1` and at a WAL checkpoint it issues `F_BARRIERFSYNC`, **never `F_FULLFSYNC`** in any traced case | **[M]** same |
| **rusqlite 0.38 `bundled`** | `synchronous` FULL, `fullfsync` off: `full_fsync()` calls plain `fsync`. No Rust code of ours sets either pragma | [R] `libsqlite3-sys-0.36.0/sqlite3/sqlite3.c` `full_fsync`, `SQLITE_DEFAULT_SYNCHRONOUS`; grep |
| `hdiutil attach/detach/create/compact` | **Not settled.** The man page says nothing about flushes (it only mentions `F_FULLFSYNC` for images on file servers) | [R] `man hdiutil` |

**Consequence:** of our own code, only the **Rust** programs (and TypeScript if it runs under **Node**) force drive flushes. Everything under Bun, including the leases, the capacity ledgers, the build cache server, the TypeScript scheduler and the TypeScript replica paths, does not.

## 2. The first ten, ranked by calls per minute x cost

"Calls" are `F_FULLFSYNC` calls on the hub. Cost of one call was not measured.

| # | Where | Caller | Grain | Calls/min | Protects |
|---|---|---|---|---|---|
| 1 | `W/📒️journal/🗂️store/🦀️.rs:76` (`replace_file`) through `W/🩺️attest/📮️record/🦀️.rs:41,56,71` | replica daemon: `activity.json` each fleet round (`🏃️daemon/🛡️fleet/🦀️.rs:122`), `heads.json` (30 s), `attest.json`, `sidecars.json` | one per small file | 8 to 25 [E] (pace 5 to 20 s) | status records, **rebuildable** |
| 2 | `W/🔁️replica/⚓️durable/🦀️.rs:54` | `snapshot()` before every checkpoint (`⚙️engine/💽️persist/🦀️.rs:13`) | **one per changed directory** | bursts; about 0 to 5 on average [E] (331 applied changes in 65 min [M], a checkpoint every 4 to 5 min [M]) | applied files of the sync, **not** rebuildable |
| 3 | `W/📒️journal/🛢️blob/🦀️.rs:145,269`, `✍️append/🦀️.rs:62,70` | publish and republish of the replica | one per blob, segment and head | at least 3 to 4 [E] from 1.3 publishes/min [M]; a republish of 18 paths is about 20 at once | sync **journal** and unsent edits, **not** rebuildable |
| 4 | `B/🗓️scheduler/🔒️writer/🦀️.rs:220` (append), `:42,48,227` (compaction) | Rust ticket owners only: `🦀️test-rust/⌨️command/merged.rs:307`, `🌡️host-capacity/⌨️command/🏃️run/schedule.rs:79` | one per transaction with events, heartbeats included | up to 11 (all writers of the hub log: 20 events in 96 s [M]); Rust share unknown | scheduler tickets, **rebuildable** (owners die with the power) |
| 5 | `B/📥️source/🔏️closure/🧱️materialization/🦀️.rs:203,287` | `repo` source snapshot of a build (`⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs` configures it for kind `build`) | **one per new source content**, one per manifest | at least 1 per build; hundreds after wide changes [E] | content store, **rebuildable** |
| 6 | `R/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs:1488` | unit cache publish (`:1519`) | **one per file** | unknown; bursts during cargo builds [E] | unit cache, **rebuildable** |
| 7 | `W/🔁️replica/💾️state/📸️checkpoint/🦀️.rs:73` | replica checkpoint writer (background) | one per checkpoint, **289 MB** [M] | 0.2 to 0.25 [M]; one call drains much dirty data | local sync state, costly to rebuild; treated as **not** rebuildable |
| 8 | `B/📊️reporting/🦀️.rs:117,170`, `B/🚧️limits/👁️watch/🦀️.rs:19` | `repo` compile reports (`🎛️commands/🧬️schema/🏗️compile/🦀️.rs:91`), limits watch | 2 per report | about 2 per compile [E] | reports, **rebuildable** |
| 9 | `R/📚️library/🏃️process/🦀️cargo/🛤️native/🖼️image-shards/🦀️.rs:437`, `🗑️unit-hashes/🪫️relief/🦀️.rs:82`, `👟️kick/🦀️.rs:202,206`, `🏃️process/🔒️leases/🗃️transaction/{writer.rs:93,🔐️byte-range-lock/🦀️.rs:241}` | cargo native helpers, Rust leases | event, ballast, canary; lease only when a resource image is **created** | rare [E] | all **rebuildable** |
| 10 | `hdiutil` (`🏃️process/💿️image-detach`, warden, native image growth) | warden, cache clean-up | per image operation | rare; `build-agent.log` lines were not attributed | images with rebuildable content; flush effect **unsettled** |

Also `F_FULLFSYNC`, but rare or not running on the hub: the other `sync_all` of `W/` (conflict copies, quarantine, compaction, retirement: keep), `R/💻️client/🔌️mcp/📥️installation` (on install), `R/⌨️cli/🧭️repo-cli/🏃️script-runtime/📥️adoption` (on tool adoption), `R/🎛️dashboard` (human dashboard), `R/📡️events/🗄️store` and `R/🖥️server/🎛️coordinator` (not seen running), `🧰️framework/🔨️modules/📁️filesystem` (`📜️event-log`, `🫙️blob-folder`: no repo service found using them; dependents not checked thoroughly).

**Many calls but no drive flush** (Bun, [M]): `🏃️process/🔒️leases` in SQLite (delete journal, 4 `fsync` per commit, opened by every command), machine-state repair and cache-gc ledgers, the `🏃️process/📦️artifacts/🏗️native-build` storage journals, `B/🗓️scheduler/💾️store/🟦️.ts:177`, the TypeScript journal of `W/`. The build cache server (`B/🌐️remote-cache`) has no sync at all. They are not what drains the drive; leave them. Under Node the same lines would be full flushes; `B/📥️inputs/💾️storage/📒️ledger/🟨️.mjs` and `⚡️caching/🚀️bootstrap/🔌️nx-plugin/🧊️engine-references/🟨️.mjs:41` are `.mjs` that may run there.

## 3. Smallest safe changes (first five)

`flush_data` (plain `fsync` on Apple, `W/📒️journal/🛢️blob/🦀️.rs:35`) already exists and `engine-follow` already uses it with one `barrier` per batch.

1. **Status records:** give `replace_file` a flush choice; `activity`, `heads`, `attest`, `sidecars` use `flush_data`. `head.json`, `retired.json`, `restart.json` and `conflicts.json` stay. Lost at a power cut: the last heartbeat or summary, at worst an empty file that readers treat as absent; the daemon writes it again within seconds.
2. **Apply barrier (batching only):** in `Durability::settle`, `flush_data` every noted directory, then **one** `sync_all`. Same guarantee when `settle` returns, because the full flush persists everything fsync'ed before on that device. Precondition: all noted directories are on one volume (group by device). Lost: nothing.
3. **Publish (batching only):** blobs with `flush_data`, one `barrier` before the append; segment and head keep their order (segment durable, then head). Smallest form: segment `F_BARRIERFSYNC`, rename of the head, one `sync_all` before the publish reports success. Lost: nothing that was reported as published.
4. **Rust scheduler writer:** `flush_data` for append, checkpoint and truncate (the TypeScript writer of the same journal already only does `fsync` under Bun [M]). Keep the order checkpoint, rename, truncate, with a barrier between. Lost: the last seconds of ticket events, whose owner processes are gone after a power cut anyway.
5. **Source materialisation:** `flush_data` per content and manifest. Not "no flush": a held content is accepted by its length (`store_image`), so a torn file of the right size must stay unlikely. Lost: a snapshot that the next build writes again.

Next in line: unit cache publish (#6) `flush_data`; reports (#8) no flush. For the checkpoint (#7) keep the full flush and only `fsync` every few MB while writing, so the final flush has little left to drain (same protection).

## 4. What the measurements say about the standstills

- [M] `hub-recorder.py` probes with Python `os.fsync`, a **plain** fsync. So even plain fsync (every Bun writer on the hub) stands behind whatever holds the volume.
- [M] From 23:00 to 00:06 UTC the replica's `persist` step (`snapshot()`: apply barrier, orphan healing, copy of the state) held the main loop for 9 to 21 s, median about 14 s, every 4 to 5 min. The log does not split it, so the share of #2 is unknown.
- [M] No clear match between the four recorded standstills (23:01:22, 23:52:31, 23:54:20, 23:56:25 UTC) and the checkpoint cycle. 23:52:31 falls into a loop turn of 74 s whose largest step was `git=50452`.
- [M] In the standstill samples the oldest waiting process was twice a `repo` process of 9 s age (15931, 6001), at other times `bun` or `Python`. This names waiters, not the cause.
- [E] Items 1 to 6 together are some tens of full flushes per minute. **Nothing here proves that they cause standstills of 2 to 30 s.** The test would be: log time, path kind and duration of every `sync_all` in the replica and `repo` above 500 ms and lay it beside `now.txt`.

## 5. Not settled

- Whether an `F_FULLFSYNC` inside a mounted disk image (hot volume `.cache/b/g/m`, two images under `~/.l`) reaches the physical drive as a full flush.
- What `hdiutil attach/detach/create/compact`, unmounting, APFS snapshot and clone-heavy deletes flush.
- Flush behaviour of processes that are not ours: `git`, `cargo`, `rustc`, linkers, Claude, macOS services, `nfsd` (an NFS client's commit may force flushes; it often is the oldest waiter).
- Duration of one `F_FULLFSYNC` on this drive (no load allowed during the measurement hour).
- The Rust share of scheduler transactions, the number of directories per apply barrier, the rate of unit cache publishes.

## Checked against the recorder (01:17, coordinator)

Whole hangs counted (seconds of one hang are not independent). From 23:17 to 01:17 there were 24 hangs of the small write of more than 1 s. "By chance" is the share of time in which the replica's loop turn contained that step for at least 3 s, times 24.

| Step of the replica's loop turn | hangs inside | by chance |
|---|---|---|
| `git` | 12 | 5.7 |
| `persist` | 5 | 2.2 |
| `fleet` | 6 | 4.5 |
| `publish` | 4 | 1.5 |
| `status` | 3 | 1.2 |

- `git` stands out, and in all of its cases the turn had begun before the hang. The step takes 31 to 58 s per turn and blocks the loop that long. It is a correlation: a busy hub can slow `git` and the write alike.
- An earlier version of this section said that `persist` is ruled out (4 of 44 seconds). With the later hangs that no longer holds: it is not shown, not ruled out.
- `git` 2.54 hardens packs, indexes and references by default ("committed,-loose-object", its own manual), through the "fsync() system call or platform equivalents". Whether that is `F_FULLFSYNC` in this build was not measured. We set neither `core.fsync` nor `core.fsyncMethod`.
- From 01:20 on `writers.txt` names every running `git` command with its parent at each hang, so the next hangs show which command it is and whether it belongs to the replica at all.

## Answer of change-sets (01:26)

- The `git` step shares the git state of the hub (index and loose objects), applies it on the other machines and checks the repository. They see no need for its reading part to run inside the loop; an agent of theirs is finding out which command takes the time. Measured by them since 21:00: 59 slow turns with a `git` share, median 26 s, longest 58 s.
- Nothing is built before a hang is confirmed. Proposal 1 looks harmless to them, if an old `attest` stays recognisable by its time. Proposals 2 and 3 only after a test that cuts the power between the steps, in the candidate after the present one.
- What the long `git` step is (change-sets, `git-step.md` in their ticket): the hub's staged state has been "waiting / objects-missing" since 21 December, 19:42. The daemon tries again about every two and a half minutes: `git write-tree`, `git diff-tree` over 51,047 paths (14.3 s), then about 11 s of its own preparation (inferred). It cannot succeed, because it sends loose objects only. Repair after the present candidate. Whether these reads cause hangs is open.

## Hangs with names (from 01:20 on)

| Time | Longest wait | Running `git` |
|---|---|---|
| 01:52:42 | 1.9 s | desktop app 2, a Claude session 1, `git ls-files -- <package>` of scripts 2; none of the replica |
| 01:56:12 | 1.1 s | desktop app 2 (`diff --numstat --raw`, `ls-files --others` over the whole tree), a script 1; none of the replica |

How often `git` runs anyway (every 4 s, 01:58 to 02:00, 23 samples): desktop app 20, others 14, replica 1. So the desktop app's `git` at a hang says nothing: it runs almost always. The replica's `git` runs rarely, and neither of these two hangs had one. That speaks against the trail of 01:17, but two cases are few. `git-rate.tsv` goes on until 08:00.

## State at 02:25: 28 hangs, one pattern, no cause yet

- Largest so far: 02:14:07, 12.2 s. The replica service (38950) had been in disk calls for about 9 s before; its `git write-tree` was running. The turn: 51 s, of which `git` 49 s.
- Pattern (measured, 23:17 to 02:15): right before 23 of 28 hangs one process had been in a disk wait for 4 s and more; that is so in 7.5 % of all seconds (5 s and more). Which: `repo` 7 (four of them `repo fleet mesh call … listing/read`, one `repo cache gc --idle`), Python 7, bun 4, the replica 3, others 2.
- Limit of that pattern: "in a disk wait for 10 s" means the process was waiting at every look, once a second. A program that reads thousands of small files waits at every look too. So it may show a disk that is already slow, not the one that slows it.
- First data on that (`waiters.txt`, from 02:19): the four longest waiters READ 0.3 to 5 MB a second and wrote nothing. No large write among them so far. One small hang fell into that time (02:19:38, 1.5 s).
- Checked and not fitting: the replica's background writing of its state (12 of 29 within 90 s after it, by chance 9.4), the relay's pack, the desktop app's `git` (runs almost always).
- Not looked at yet: deletes and renames in folders with very many entries (`.cache/f/runs`, gate transcripts), and freeing the blocks of large files.
- Aside: after Cargo had ended (02:17:54), `repo stage cargo` held its hub slot until 02:23:29 for its own closing work.

## 02:55: it is the disk, and much of what it writes is our own waste

- The hangs are the tip of SLOW PHASES of the SSD (76 between 23:19 and 02:33, median 11 s, up to 29 s, every 2 to 3 min; 7,000 instead of 33,000 operations a second; about 6 s later the small writes hang). In them a read takes 4 ms instead of 0.15 while nobody asks for more (`hub-disk.py`).
- The replica's `git` step is out: 19 of 76 phases begin in it, by chance 16.7. An earlier section calls it a trail; that is overtaken.
- Guess: the SSD (96 % full, 52 MB/s written without a break, TRIM on) tidies up inside. A first look at 8 phases: 2.7 to 10.5 GB written between two starts; the amount written varies a little less (0.33) than the time (0.44) or the amount read (0.54). Far too few to decide.
- A tiny append costs a whole memory page of 16 KB. Found by comparing counts with `ri_logical_writes` of the processes:
  - Scheduler: one byte per cache answer (`remote-cache/🛰️fleet/🧮️client-counters`): 1,698 counts, 28.8 MB in 10 s.
  - Build cache: a ledger row per blob read (`cas/🗃️store/🟦️.ts:72-78`), because the throttle's table is emptied at 4,096 entries: 69 % of 157,308 rows were repeats within its own window of 60 s. In 75 s: 2,049 MB written, about 348 MB new content (32 of 256 folders sampled).
- Repairs: `client-counts-in-batches-stage`, `store-notes-a-read-once-stage`.

## 03:53: a slow phase comes after about 8 GB written

`hub-disk.py`, 02:35 to 03:53, 30 slow phases (23 an hour, median 11 s, 7.3 % of the time); 53 MB/s written, 188 read. From one start to the next:

| | mean | spread (deviation / mean) |
|---|---|---|
| GB written | 8.2 | 0.29 |
| seconds | 151 | 0.46 |
| GB read | 28.6 | 0.49 |

- The amount written is the steadiest of the three, and a phase is the longer the more was written before it (correlation 0.59). If phases came by the clock or by reading, one of the other two would be the steadiest. So writing sets the pace; the SSD tidying up inside is the fitting explanation, not a proof of what it does inside.
- Free space against length: only 0.25, with 33 to 47 GiB free. In this range free space hardly shows.
- What follows: halving what we write should halve the number of phases. To be tested after 06:30 with the two stages against useless writes. Baseline: these numbers.

## 05:20: after the landing. The scheduler's repair works, the cache's hardly shows

| 10 min each | before (04:15) | after (05:03) |
|---|---|---|
| Scheduler, written | 2.0 MB/s, 16,180 bytes a count | 0.04 MB/s, 511 bytes a count |
| Cache, written logically | 18.8 MB/s at 634 reads/s | 20.2 MB/s at 460 reads/s |
| Cache, ledger rows (counted from the ledger itself) | 69/s, about 1.1 MB/s | 58/s, about 1.0 MB/s |

- I was WRONG about the cache: the ledger rows are a large post only in minutes of heavy reading (02:50: 300 to 800 rows a second, 69 % repeats). In these two quiet windows they were about 6 % of what the cache writes, before and after alike. The repair is right, but it does not lower the load of a quiet hour.
- Where the cache writes (75 s, 05:16): 562 MB of uploads through temporary files, 377 MB became new objects, 185 MB did not (three files of 50 to 70 MB, 176 MB of it; some of them may still have been under way when I stopped looking).
- Who writes at all (90 s, 05:18): disk 33.9 MB/s; build cache 8.0, Python scripts 5.3, replica 3.2, desktop app 1.8, scheduler 0; about 15 not by processes of our user (`nfsd` for the workers, the file system itself; not separated).
- Slow phases 05:00 to 05:13: 4, too few to judge; disk 52 MB/s. Expect no clear drop from these two repairs alone.
- The next lever is therefore not the small writes but storing less: what is uploaded and never read (`what-is-stored-and-not-read.md`), and not writing an upload whose blob is already there.
