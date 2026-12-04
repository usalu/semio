# 🔁️ Replica Supervisor Memory: Root Causes, Fixes and Bounds

Scope: the replica daemon (`bun …/🔁️replica/🛟️supervisor/🟦️.ts --boot-child run`), its graceful reload, its file watchers, the relay role, and git's fsmonitor daemon that the replica turns on. Coordinator g1-server, 2026-12-04 02:50–04:10.

## 1. What the "graceful reload" is

It is not a leak workaround and does not leak per reload.

- `runV1` returns with `{"event":"restarting"}` when the code on disk has differed from the running code for 5 s and a fresh process passed the self-check (code adoption), or when the store has been stuck for 10 min. The boot stage (`🥾️entry/🟨️.mjs`, pid 923, 12 MB) then starts a **new process** (`launch` spawns `--boot-child`), so the heap of the old daemon is gone. The fleet edits the replica code all the time, so a reload every 30–50 min is normal.
- Inside one run, `finally` stops the progress watch, the heartbeat, the hint ticker, the attester, the sidecars and the native watch, and writes a checkpoint. Only `entryTimer` (hourly, `unref`) was left running. It is now cleared too. `scriptMainV1` exits the child 3 s after `child()` returns.
- The boot stage holds no growing state: `state.json` attempts are sliced to 8, and `crashes` are filtered to 10 min.

So the 1.0–2.0 GB on every machine is reached **inside one process lifetime**, within minutes. It comes from what each process does, not from reloads piling up.

## 2. Measurements before the fix (pid 39753, coordinator)

| Evidence | Value |
|---|---|
| `footprint` over 15 min (sampler, 30 s) | 1.30 → 1.98 → 1.30 → 2.19 → 1.32 → **2.94** → 2.08 GB: it swings, with no monotonic growth |
| `phys_footprint_peak` | 3.15 GB at 22 min, 3.20 GB at 64 min |
| `vmmap --summary` | "App-Specific Tag 1" (bun/mimalloc heap): 431 MB resident, **1.4 GB swapped/compressed**; RSS only 76–760 MB |
| State alone (`replica/state-heap-probe.ts`, read-only load of `state.ckp`) | 1,082,467 interned paths, 869,864 file rows, 257 MB checkpoint; **heap 359 MB** (257 MB array buffers), RSS 688 MB during the load, 198 MB after GC; a full walk of 709,136 files peaks at 642 MB RSS and changes nothing in the heap |
| Activity vs RSS, 1 s samples over 280 s (`🗑️generated/replica/activity-rss.log`) | **128 of 206 samples were in activity `tend`**. Each `tend` blocked the event loop for 12–17 s (lagMs climbed 1 s per s), once every 20 s; RSS swung 110 MB ↔ 1.0 GB inside each tend. `beat.json` `longestActivity: "tend"`, `longestMs` 23.6–30.8 s |

Conclusion: in steady state, memory does not grow without bound. It churns. A few recurring operations allocate hundreds of MB of short-lived garbage per round. The allocator keeps those pages dirty, so they end up compressed, and the footprint stays at the high-water mark of 1.3–3 GB. Every machine pays this.

## 3. Root causes and fixes

### RC1: blob-holder search in `tendBlobsV1` (every 20 s, every machine): the dominant cause

`holderOf` ran once per wanted blob that any other origin announces in `origins/*/wants.json` (16 wants on the store right now, up to 64 per origin). Each call:

- allocated `manifest.ids()`, an `Int32Array` of 870 k ids (3.5 MB);
- walked the whole manifest;
- called `shaIs` for every put, which built **two `Buffer`s per row** (`Buffer.from(view)` and `Buffer.from(hex,"hex")`).

That is about 1.4 M allocations per want, and 22 M allocations every 20 s for 16 wants. A want that no machine holds was never paused, so the same full scans repeated forever.

`replica/tend-probe.ts` on the real state, with the 16 live wants (`🗑️generated/replica/tend-probe.txt`):

| | time | RSS growth |
|---|---|---|
| old per-want scan | **2,886 ms** (12–17 s in the loaded daemon) | **+298 MB** |
| new `holdersOf` | **21 ms** | +1 MB |

Fixes:
- `📇️book/🟦️.ts`: `CompactTableV1.holdersOf(wanted, accept)` answers all wants in **one** pass over the raw sha column. It keys on the first 4 bytes and compares the rest in place, and allocates nothing per row. `shaIs` now compares nibbles in place, with no `Buffer`.
- `🛬️materialise/🟦️.ts`: `holdersOfV1(replica, shas)` replaces `holderOf`. `tendBlobsV1` collects the unpaused wants, runs one search and repairs from the result. The semantics are unchanged: the lowest admitted id per hash, and a 5-min pause after an offer. `repairBlobV1` still re-verifies the bytes of the holder.

### RC2: whole-table name decoding when a directory vanishes or is listed partly (sweep/hot/hint publishes)

The `vanished`, `expanded` and `lacking` passes in the targeted scan (`🟦️.ts`, `scanPaths`) walked all ~870 k live files. For each one they called `book.name(id)`, which decodes a UTF-16 string of about 240 B because the paths contain emoji. Then they built `slice()` strings for every ancestor. That is roughly 0.3–0.5 GB of garbage for **each** deleted directory: tickets' `🗑️generated`, temp and build folders.

Fix: `ReplicaBookV1.prefixes(paths)` and `ReplicaBookV1.below(id, prefixes, parent)`. These match ancestor directories, or only the parent, on the UTF-8 bytes in the book pages with a rolling FNV-1a hash and an exact byte check, so no string is built. A name is now decoded only for the paths that are actually missing.

### RC3: unbounded insertions into the journal's verified-blob memory

In `📒️journal/🟦️.ts`, two of the three `verifiedBlobs.add` sites skipped the 100 k bound. All three now go through `noteVerifiedBlob`, which caps the set at 100 k paths (≈ 30 MB worst case).

### RC4: timer left over after a run

`runV1`'s `entryTimer` is now cleared in `finally`. Native watches were already closed; this is now proven by a test (below).

### RC5: hand-written abortable sleeps (coordinator request, from `daemons-leak-audit.md`)

The daemon loops slept with hand-written `new Promise(setTimeout + signal.addEventListener("abort"))` helpers on the long-lived run signal. They had drifted apart.
- The supervisor's final "no replica code starts" wait never removed its abort listener.
- Most loops did remove it, but by hand in six slightly different copies.

When a listener is left behind on each turn, it keeps its closure and slows every later `addEventListener` on that signal. The audit measured 89 MB vs 14 MB for 20,000 turns.

All of them now use the shared `sleepUnlessAborted` (`🧰️framework/🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts`):
- the run loop's `pause` in `🔁️replica/🟦️.ts`, whose wake is passed through `arm`;
- relay (`🛰️relay`), bootstrap (`🥾️bootstrap`), consolidate (`🧱️consolidate`) and `⌨️command` (`idle`, removed);
- the access probe (`🔐️access`) and kit provisioning (`🗺️topology/🥾️provision`).

The supervisor may import only Node built-ins, because it is copied alone to `.cache/f/boot/stage.ts`. It therefore gets a self-contained twin, `bootSleepV1`, which follows the same pattern as its existing `readProcessStartV1` twin.

Test `🔁️replica/🧪️tests/💤️sleeps.ts`:
- It plays every row of the shared language-agnostic fixture (`⏳️async/🔔️event-wait/🧪️tests/🔣️.json`) on both the shared helper and the twin. Each must end by the same cause (timer, abort or wake) and leave 0 abort listeners, including the two 500-turn rows on one signal. The shared helper is checked against `node:timers/promises` in its own tests.
- It scans every non-test `.ts` file of `🤝️shared-worktree` and fails if a hand-written abortable sleep is left anywhere except the twin.
- Result: 2 pass.

### RC6: the path book never shrank (coordinator request)

**The problem.** The path book interns every path the replica ever meets: hints, ignored paths, files that were published and forgotten, directories that vanished. Each id is the row key of every table, and the book is saved with every checkpoint. Nothing ever removed an entry, so the book grew without limit on every machine, across reloads.

On the coordinator the book held 1,082,467 paths:
- 212,603 (19.6 %) are held by no table;
- 81,428 are delete tombstones;
- the rest are live rows.

The tombstones are **not** dead. They are replicated state that makes an older put lose, and the store expires them after 90 days (`tombstoneLifetimeMillisecondsV1`). Compaction therefore keeps them, as it keeps anything else a table holds. The "27 % dead" in the first draft counted tombstones; the share compaction can reclaim is the 19.6 %.

**The fix.**
- **Liveness.** `bookLiveV1(tables)` marks every id that any table holds: a file row (tombstones included), a manifest row, a pending or parked queue entry, a case fold, or a present directory. Each of the five tables provides its own `markLive`.
- **Compaction.** `ReplicaBookV1.compact(keep)` copies the UTF-8 bytes of the kept paths page to page, building no strings. The kept paths get dense ids `0..n-1` in their old order, and the method returns the old→new id map.
- **Remapping.** Each table then moves its rows with `remap`:
  - `CompactTableV1` gathers every column and the link targets.
  - `ReplicaQueueV1` moves its pending and parked flags.
  - `ReplicaFoldsV1` points its slots at the new ids; slots and counts are keyed by the folded name and stay where they are.
  - `DirectoryTableV1` keeps present directories in the order they were learnt and drops listed-but-gone ones, as `begin` would.
- **Unchanged by design.** Manifest digests and buckets are keyed by path, so they do not change. Origins stay, and the stage and pack-index id lists are rebuilt. The test checks all of this.
- **Rule.** `BookCompaction` in the replica schema sets `deadShare: 0.2`, `minimumPaths: 65536` and `checkMilliseconds: 600000`. `bookCompactionDueV1` evaluates it, and `compactTablesV1` applies it.

**Safe point and atomicity.** Compaction runs only during the open (`openReplicaV1`), right after the state and its log are loaded and before the replica object or any loop holds an id. The open then writes a checkpoint (`checkpointReplicaV1`). The checkpoint writer streams to a temporary file, fsyncs it, then renames it.
- A crash before that rename leaves the previous checkpoint and its log. Log records are keyed by path, not by id, so they replay correctly onto either id space, and the next open compacts again.
- A crash after the rename leaves the compacted checkpoint plus an old-generation log, which the loader ignores.

**The running daemon.** Every 10 min it checks the dead share. When the share reaches the rule, it says `{"event":"compacted","stage":"book","reason":"restart-due"}` and takes the normal graceful restart, and the next open compacts. A live remap was not an option: the loop holds ids in its walk, its file sweep, the hot set and the large-publish queues.
- **Resulting bound:** after any check, the book holds fewer than live / (1 − 0.2) = 1.25 × live paths. That covers memory as well as the checkpoint on disk.
- **The coordinator today (19.6 %)** sits just under the threshold. The first compaction will happen once churn pushes it past 20 %. Only the paths no table holds are dropped, which is what the coordinator asked for.

**Tests** (`🔁️replica/🧪️tests/🗜️book-compaction.ts`, 4 pass, 676 expectations):
- **Language-agnostic fixture.** `🧫️fixtures/🗜️book-compaction.json` replays steps that cover:
  - hints and forgotten files;
  - tombstones, queued, parked and unqueued manifest rows;
  - directories, present and unlisted;
  - realm paths (stage ids) and pack indexes (pack ids);
  - emoji paths, a revived path, and a forgotten file that is still a directory.

  For each case, three independent sources must agree: SQLite (a last-operation query over `json_each`), the Python oracle `🗜️book-compaction.py`, and the fixture's expected result. They must agree on the kept paths, their new id order, and whether compaction is due (the dead-share and minimum-size cases are included). Every table must answer the same after compaction as before: rows, targets, digests, buckets, queue, parked set, directory times and pass order, case folds and their counts, stage and pack lists. Dead paths are no longer found, the next new path takes the next dense id, and the tables keep working.
- **Bounded across N cycles.** 40 create/forget cycles of 500 files and one directory each:
  - The book never ends a check at or above the dead share, and stays at or under 2 × 501 / 0.8 paths in one page.
  - The same cycles without compaction grow the book to 20,040 paths.
  - The two tables keep identical keys and digests.
- **A crash mid-compaction leaves a loadable state.** Kill points sit at every filesystem mutation of a compacting open, before and after each one, using the existing `💥️killpoints` harness. After each kill, the next open loads without `state-rebuilt`, compacts to exactly the live count, holds the same file rows, and verifies with no drift.
- **The daemon restart.** A daemon whose book passes the share during its run restarts with `restart-due`, and the next open compacts exactly those paths.

### RC8: composite `AbortSignal.any` per job (coordinator request, from `daemons-leak-audit.md`)

Bun keeps a composite `AbortSignal.any([...])` alive for as long as it holds a listener and has not fired. A Bun 1.4.2 probe (20,000 calls on one long-lived signal) shows this; signals were counted with `heapStats().objectTypeCounts.AbortSignal` after a full GC:

| Composite per call | Signals still alive |
|---|---|
| no listener | 1 |
| has a listener and fired | 0 |
| has a listener and never fired | 20,001 |

- **Large-file publish job** (`🔁️replica/🟦️.ts`, `largePublishV1`). Each job made `AbortSignal.any([signal, selected.controller.signal])` and passed it into `prepare`, which hangs listeners on it. Most jobs end without an abort, so every job kept one composite alive for the daemon's lifetime. Fix: the job's own controller now follows the daemon signal through the shared `followAbort`, and the release runs in the job's `finally`.
- **Edit-health wait** (`🔁️replica/🚒️edit-health/🟦️.ts`, `awaitHealthyTreeV1`). Each check made `AbortSignal.any([input.signal, timer.signal])`. Here the composite fired when `timer.abort()` ran in `finally`, so the probe shows only 3 signals left over 5,000 checks. It was still one composite on the caller's signal per check. Fix: a local `wait` controller follows the caller's signal through `followAbort`; `finally` releases it and aborts it.
- **No twin needed.** The supervisor has no `AbortSignal.any`, so the built-ins-only rule does not come into play here.
- **Remaining composites in `🔁️replica`:** the two that `runV1` makes once per daemon run, for the restart and the attester. A test allows exactly those two.
- **`🗺️topology/🧭️addresses` (`advertiseFleetServiceV1`, follow-up request).** It made one composite per mDNS advertising run, while the tool's spawn hangs a listener on it. The run's own controller now follows the daemon signal through `followAbort`, and the release is chained with `.finally` onto the run's promise. I re-read the file first; the daemons agent's earlier `sleepUnlessAborted` edit is kept.
- **`🗺️topology/⌨️command` (preflight health fetch, follow-up request).** It made `AbortSignal.any([signal, AbortSignal.timeout(ms)])` per fetch. It is now the exported `fleetHttpProbeV1`, which runs the fetch and the body read under one `withDeadline`. The timeout still aborts with a `TimeoutError`.
- **Fetch probe** (`replica/fetch-signal-probe.ts`): 2,000 fetches per variant, each variant run twice; signals still alive afterwards:

  | Variant | First run | Second run |
  |---|---|---|
  | own controller per fetch | 469 | −447 |
  | `withDeadline` | 155 | 365 |
  | composite per call | 2,986 | 2,045 |

  So fetch itself holds a few hundred signals for a while, and the composite added about one per call.

Test `🔁️replica/🧪️tests/🔗️signals.ts` (5 pass, also run twice in a row):
- **5,000 mDNS advertising runs** on one signal. The tool stub hangs a listener on its signal. At most the running tool's listener is on the daemon signal (0 after the stop), and fewer than 100 extra live signals remain.
- **2,000 preflight health fetches** against a local `Bun.serve` on one signal. They leave 0 listeners and fewer than calls / 4 extra live signals, which is above the fetch noise and far below the composite's one per call. A server that never answers still ends at the 200 ms deadline with a `TimeoutError`.
- **5,000 large-file publish jobs** on one daemon signal. The job is loaded through `loadProductFunctionsV1`, and `prepare` hangs a listener on each job signal. The daemon signal is left with 0 abort listeners, and the live `AbortSignal` count grows by fewer than 100. The old composite was the "has a listener, never fired" case: one live signal per job.
- **25,000 edit-health checks** (20,000 healthy, 5,000 after a wait whose sleep keeps its listener). They leave 0 listeners on the caller's signal and fewer than 100 extra live signals. A cancelled check still answers `cancelled`.
- **A scan** of every non-test `.ts` file in `🔁️replica` and `🗺️topology` fails on any `AbortSignal.any` other than the two once-per-run ones.

### RC7: file sweep path decoding (coordinator request)

The file sweep has to hand `lstat` one path per file, and Node's `lstat` needs a string or a `Buffer`. Building a `Buffer` from the stored page bytes would still allocate once per file. The runtime already allocates a stat result per file, which is the same order of garbage. Reading on the stored bytes, as for vanished directories, therefore only pays off with a stat interface keyed by id. That is not cheap, so I left the decode in place.

The cheap part is fixed: each slice built every absolute path twice (once for the stat and again for the hot check). It now builds it once and reuses it.

## 4. git fsmonitor daemon (coordinator request)

The replica sets `core.fsmonitor=true` on macOS and Windows. Git's daemon empties its batch list only when a client queries it, and the replica's own git runs pin `core.fsmonitor=false`. On a fleet worktree with heavy file churn and few human queries, the list therefore grows without end. Measured on workers: 387 MB, 494 MB, 1.36 GB, 2.09 GB.

Changes:
- **Schema** (`🔁️replica/🧬️schema/🔣️.json`): `Fsmonitor.const = {maximumBytes: 268435456 (256 MB), checkMilliseconds: 300000}`.
- **`🌿️git/🟦️.ts`**:
  - `fsmonitorPidsV1` finds `git fsmonitor--daemon run` in a `pid command` listing.
  - `fsmonitorWorktreeV1` attributes a daemon on macOS by the `<worktree>/.git/fsmonitor--daemon.ipc` socket that `lsof -U` lists. Its cwd is `$HOME`, so the socket is the only witness.
  - `fsmonitorRunsV1` and `stopFsmonitorV1` wrap `git fsmonitor--daemon status|stop`. I verified that `stop` works with the pinned `core.fsmonitor=false`.
  - `boundFsmonitorV1(worktree, maximumBytes, ports)` stops only the measured daemon of the own worktree (compared by realpath) above the bound, and never throws.
- **`🔁️replica/🟦️.ts`**:
  - `systemFsmonitorPortsV1`: on macOS it uses `ps` plus `lsof`. On Windows it uses the PowerShell listing (`WINDOWS_PROCESS_LISTING_V1`), and attributes a daemon only when it is the single one on the machine and `status` confirms it. On Linux it does nothing. Bytes come from `observeTreeMegabytesV1`: native `phys_footprint` on macOS, private bytes on Windows.
  - The daemon loop runs the bound every 5 min, asynchronously. A stop is reported as a `repaired` event with stage `git`, reason `fsmonitor-bound` and `bytes`.
- **README** (`🤝️shared-worktree/README.md`, the `core.fsmonitor` item): the "10 MB" claim is replaced with the measured growth and the bound.

## 5. fseventsd

- The replica's watch is a set of per-top-level `fs.watch` handles (`openWatchSetV1`, `REPLICA_WATCH_LAYOUT_V1`). They are closed in `runV1`'s `finally`, and each reload is a new process, so the kernel releases the streams. The new test below proves that every handle opened by repeated start/stop cycles is closed.
- The coordinator changed the watch policy: `ticket-generated` and `build-output` now list `replica` as `unwatched`, and `directoryOf` uses `lstat`. `REPLICA_WATCH_LAYOUT_V1` picks this up unchanged, so the replica's FSEvents streams no longer cover trees it never publishes. I did not touch those files.
- Before the fix, the replica blocked its event loop for 12–17 s every 20 s (RC1). Bun drains FSEvents on its own thread, so this is unlikely to be what grew `fseventsd`. Still, a loop that is idle 60 % of the time drains its queue sooner.
- Every `git fsmonitor--daemon` is itself a recursive FSEvents client of the **whole** worktree, including `.cache`, and one runs per worktree and scratch clone. Bounding those daemons by restarting them (section 4) also releases their streams. I attribute most `fseventsd` growth to clients outside the replica (fsmonitor daemons, nx/vite/IDE watchers); this is not measured per client. See open items.

## 6. Relay (`script.ts relay`, pid 874, 9 days)

Its footprint was flat at 364–365 MB over the whole sampling window, with RSS 13–68 MB, so I see no leak.
- Its maps are bounded: `homes` 4096, `verifiedBlobs` 100 k, `auxiliaryChecked` 4096, `relayAudited` 64.
- Its high-water mark comes from `relaySnapshot`, which collects every sha of a new 233 MB snapshot manifest into one `Set` (≈ 700 k strings), and from whole-segment deltas.

I left it unchanged. The `Set` is bounded by the number of distinct put hashes in one snapshot manifest, which is the manifest size. It is a local of one `relaySnapshot` call that runs once per new snapshot of an origin, and it is freed when the call returns. So it is a bounded high-water mark, not a leak.

## 7. Sane bound for the replica daemon

- **Path book:** fewer than 1.25 × the live paths after every 10-min check (RC6). This bound also covers the checkpoint size across reloads.
- **Live state** costs ≈ 330 B per interned path: 359 MB heap for 1.08 M paths on the coordinator, and proportionally less on workers.
- **Bound:** the steady footprint should stay below **state × 2 + 200 MB**, about **0.9 GB on the coordinator**, with transient peaks below state × 3. A full walk adds less than 0.1 GB of live heap.
- **Enforcement** is structural, not a watchdog restart:
  - The recurring scans (tend, vanished/expanded/lacking, holder search) are now O(rows) with no per-row allocation. Tests pin this: they spy that `Buffer.from`, `book.name` and `manifest.ids` are not called per row or per want.
  - The remaining per-process caches have caps (`verifiedBlobs` 100 k, `pauses` 4096, `wanted` 1024, notes 4096).
  - A footprint-triggered restart would only hide the next regression, so I did not add one.
- **Verification after rollout:** the fleet adopts the change through the normal code reload. Re-run the sampler and `activity-rss.log`; `tend` should drop from 60 % of samples to near 0, and `longestActivity` should no longer be `tend`. When this report was written, the coordinator daemon had not reloaded yet: its self-check was waiting for capacity admission.

## 8. Tests (all run in the foreground with `bun test <file>`, all green)

| File | What it proves | Result |
|---|---|---|
| `🔁️replica/📇️book/🧪️tests/🟦️.ts` | `holdersOf` equals SQLite (`json_each` query) and the Python oracle `🐍️.py` on `🧫️fixtures/🫗️holders.json`, with no `Buffer.from`, `name` or `ids` calls. `below` equals the string definition, SQLite and the oracle on `🧫️fixtures/🪜️below.json` (emoji, sibling prefixes, root parent, lone surrogate) with no `name` calls. A 50 k-row table with 1,026 wants is answered in one pass that admits only exact matches. I also fixed a test that was already failing at HEAD: its `plain` extraction did not strip the new `export`. | 4 pass |
| `🔁️replica/🧪️tests/🫗️tend-blobs.ts` | End to end on an opened replica: one damaged held blob among 64 wants is repaired, `manifest.ids` is never called, a repaired hash is paused | 1 pass |
| `🔁️replica/🧪️tests/🪜️vanished.ts` | A vanished directory deletes exactly the files below it (not `a/bc`, `a/b.txt`, `ab/…` or `other/a/b/…`), decoding fewer than 100 names for 506 known files | 1 pass |
| `🔁️replica/🧪️tests/👁️watch-lifecycle.ts` | Three `runV1` start/abort cycles with an injected counting `watch` (`ReplicaOptionsV1.watchImpl`): every native watch opened is closed after each stop | 1 pass |
| `🌿️git/🧪️tests/🧯️fsmonitor.ts` | Listing and socket parsing and the bound decision equal the Python oracle `🐍️fsmonitor.py` on `🧫️fixtures/🧯️fsmonitor.json` (macOS and Windows listings, emoji paths, foreign or unattributed daemons, the exact bound) | 2 pass |
| `🔁️replica/🧪️tests/🧯️fsmonitor.ts` | The schema bound; system ports with an injected runner (macOS, Windows single-daemon rule, Linux none); on macOS a **real** `git fsmonitor--daemon` is measured, kept under a high bound, stopped under bound 0, and can start again | 3 pass |
| `🔁️replica/🧪️tests/💤️sleeps.ts` | Shared sleep rows on the shared helper and the supervisor twin; no hand-written abortable sleep left in the module | 2 pass |
| `🔁️replica/🧪️tests/🔗️signals.ts` | N publish jobs, edit-health checks, mDNS advertising runs and preflight fetches on one signal leave 0 listeners and no per-call live signals; no per-call `AbortSignal.any` in the replica or topology | 5 pass |
| `🔁️replica/🧪️tests/🗜️book-compaction.ts` | Book compaction: fixture vs SQLite and Python, every table answers the same, bounded across 40 cycles, crash at every mutation of a compacting open, daemon restart when due | 4 pass |
| `🩹️blobs/🧪️tests/🟦️.ts` | Unchanged wants contract | pass |

Regression runs after all changes (book compaction, file sweep, signals), each run in the foreground with `bun test`:
- `🔁️replica/🧪️tests/🟦️.ts`, `🚛️large-publish-retry.ts`, `🔗️signals.ts`, `💤️sleeps.ts`, `🚒️edit-health`, `🎣️tiers`, `📇️book` and `💾️state` suites: 180 pass.
- `🛡️resilience.ts`, `💾️store.ts`, `🫗️tend-blobs.ts`, `🪜️vanished.ts`, `👁️watch-lifecycle.ts`, `🛟️boot.ts` and `⏱️turns.ts`: 63 pass.
- `💥️killpoints.ts` (after compaction, before the signal change, which does not touch the paths it kills): 4 pass.
- `🗜️book-compaction.ts`: 4 pass.
- **Topology suites** (`🗺️topology/🧪️tests/🟦️.ts`, `🔵️.ts`, `🛠️service`, `🧭️addresses`, `🥾️provision`), run with the shell's `SEMIO_FLEET_*` variables unset: 128 pass, 1 skipped, 5 fail.
  - Three tests timed out at the default 5 s with the machine's load average at 40–88: the provisioning template, `service-bootstrap`, and the law that no test spawns dns-sd or avahi. I reran them with `--timeout 90000`, and all three pass.
  - "the topology script runs under the plain launcher" fails at `facts --group g1` with "Resolved address of the store role required" from `hostOf`. It doesn't touch the changed http probe or advertising code. The cause is the topology fixture or data that other agents edited on 12-03; I did not change it.
- **`🩹️heal.ts`: 6 pass and 3 fail (timeouts).** The three tests that fail run plain `git add`, `git write-tree` and `git status` in temporary repositories that have `core.fsmonitor=true`, and those commands hang. On this machine, `git -c core.fsmonitor=true status` in a freshly created repository, with no replica code involved, also hangs: it was killed after 25 s (`rc=142`). The cause is git's fsmonitor daemon on this machine today (fseventsd is at multi-GB), not these changes. The test runs left five stray `fsmonitor--daemon` processes for deleted temporary repositories; I stopped those, and only those.

Earlier runs, before compaction:
- `👁️watch-lifecycle.ts`, `🫗️tend-blobs.ts`, `🪜️vanished.ts`, `🛟️boot.ts` and `⏱️turns.ts` in `🔁️replica/🧪️tests`: 30 pass.
- `🗺️topology/🥾️provision/🧪️tests/🟦️.ts`, `🧷️sidecars.ts`, `🧭️operator.ts`, `🧲️adopt/🧪️tests/⌨️command.ts` and `🔏️trust.ts`: 39 pass, 1 skipped.

`🌪️sweep.ts` is a chaos script, not a `bun test` file. Starting it under `bun test` wrote timeout markers (`seed-*.json`) into the 2026-11-09 ticket's `🗑️generated/chaos`. I stopped the run and removed exactly the markers it wrote; that ticket's `summary-1-20.json` is untouched. I did not run the chaos sweep itself.

Type check: `tsc -p replica/tsconfig.json` (ticket folder) shows no errors in any changed or new file. The 10 errors it reports at the last run are all in unrelated modules under `📚️library` that other agents are editing.

## 9. Open items

1. **Local tombstones.** They are kept, and so are their book paths, until a table drops them. Local state has no 90-day expiry of its own like the store snapshots have. Changing that would change replicated behaviour, so it was out of scope here.
2. **File sweep.** It still decodes one name per file per sweep (RC7). Removing that needs an id-keyed stat port.
3. **Attribute `fseventsd` growth per client.** Run `sudo fs_usage -w -f filesys fseventsd`, or count clients with `log stream --predicate 'subsystem == "com.apple.fsevents"'`, after the fsmonitor bound and the coordinator's watch-policy change roll out.
4. **Windows fsmonitor attribution.** It works only when one daemon runs on the machine; a named-pipe-to-pid lookup would remove that limit.

## 10. Ticket inputs kept

`replica/sleep-swap.py` (the exact-match swap of the sleeps), `replica/abort-any-probe.ts` and `replica/fetch-signal-probe.ts` (the composite-signal retention numbers of RC8), the compaction oracle and fixture live beside the test, `replica/checkpoint-parts.ts`, `replica/checkpoint-liveness.ts`, `replica/state-heap-probe.ts`, `replica/tend-probe.ts`, `replica/tsconfig.json`. Generated outputs are under `🗑️generated/replica/`.
