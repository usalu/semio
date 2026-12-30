# 💤️ The idle replica daemon (pid 54156, 22 Dec 20:27 to 20:45, measured from outside)

Installed binary of 21 Dec 08:55; source statements are from the live tree. Tools: `ps`, `vmmap --summary`, `footprint`, `sample`, `nm`, `llvm-objdump`. Nothing was signalled or restarted. State: started 05:49, sync switched off 06:08:57, `state.ckp` last written 06:09.

## 1. The 2.5 GB
**Measured.** Footprint 2.5 GB (peak 3.3 GB), 2.4 GB swapped, 10 to 200 MB resident. Malloc holds 2.5 GB in **14.65 million allocations** (about 170 B each): small zone 1.8 GB swapped, large zone 600 MB in 29 regions.

**Structures (source).** `Replica.files` (BTreeMap) and `Replica.manifest` (HashMap), one owned path, hlc and hash per row, over 1,289,550 paths (773,409 deletes, 691,271 of them loose Git objects, none ever expired, `../../state-checkpoint.md`); `ManifestDigest.terms`, a second copy of path and hash for every live file; verdicts, judged heads, proof; the watcher's message queue.

**Inference.** About 11 allocations per path. Loading the same state alone peaks at 1.63 GB (`repo replica status`), so the maps are most of it and the rest is indexes, caches and queues. No tree index or snapshot list of notable size was found.

**Not done.** `heap 54156` walks every allocation: it would page 2.4 GB back in while the daemon is suspended, with swap 93 % full. So there is no per-structure byte count.

**Growth.** Five readings in 6 minutes: 14.650 to 14.689 million allocations, back to the baseline each time, 244 tree files changed meanwhile. **No steady growth measured** in that window. Two things grow without bound by construction: delete rows (with history), and the watcher queue while sync is off: only the `step` closure drains it (`Tiers::watch`), and `working` is false when `synced` is false (`retirement_allows_work`). Its present size is unknown.

## 2. `turns + 27088`, and what touches the memory
- `turns + 27088` is the **return from `nanosleep`** (stub `_nanosleep`, retried on EINTR): the loop's idle sleep. Those 1,130 of 1,500 samples are not work.
- `attest::record::read_retirement` (source: every 500 ms) reads the NFS record on the loop's thread; `watch_store` reads all origins' records on another.
- A 45 s sample shows what walks the heap, on the loop's thread, with sync off: `Fleet::tick` → `ManifestDigest::of` (all of `files`, then `missing_shared_rows` over all of `manifest`; source: at most every 60 s) and `heads_summary` (all of `manifest`; source: every 30 s). `fleet.tick` is gated on `store_ok` only, not on sync, and recomputes although nothing changed. That is the page-in every 15 s or so.
- Beside it: the duty thread spends 321 of 857 samples in `native_digest` (reads and hashes every Rust source). CPU and file reads, not heap.
- `Sidecars::tick_at` → `read_record` → `validator()` clones the schema, prints it and compiles it on every read.

## 3. FSEvents and `fseventsd`
**Proven (source).** The callback does no I/O, waits on no bounded channel, and takes one mutex that the consumer holds only for a `mem::take`; it appends to an unbounded `Vec`. In both samples no thread runs the callback.
**So** the daemon does not block delivery through a lock or a channel.
**Inference, not measured.** Under swap a reallocation of a large queue can stall one callback. FSEvents delivers asynchronously and reports a slow client with `UserDropped` rather than waiting for it. `fseventsd` (3.3 to 3.5 GB resident by `ps`, 738 CPU minutes) was not examined; its growth is **not** attributed to this daemon by anything seen here.

## 4. Repairs (`replica-idle.patch`; not compiled, not applied; `git apply --check` passes on the turn-2 chain copies and on the live tree)
- **Full walks only on changed inputs.** Digest and heads summary are made again only when tree epoch, clock, folded events or the sizes of manifest, register or queue moved (then after 60 and 30 s; the digest at once on a new epoch). Cases `💤️due.json`. There is no timer for an unchanged state: a change that moves none of the inputs would go unseen, and no case yet proves every mutation moves one.
- **Delete rows: rule only, not wired** (`🪦️expiry/`, agreed with a3eb3d): `expired` (all members that are not retired passed it; the path absent, not queued, in no open or stalled set, in no held round, no pending, held or conflicted entry, no put row in the register) and `held_after_forgetting` (a retired or probation sender's put stays held). Cases with a Python cross-check: 17 agree. **Saves no memory yet.** Wiring needs `settled` times from the journals, the same step on the register row, `forgotten[origin]` in snapshot and `compaction.json`, and feeding it to the put verdict, the Reassert kind, the delete-head branches of publishing and stale-base; TypeScript twin included.
- **Watcher queue while not working.** The daemon empties it each turn (`Tiers::discard`, on the turn-2 chain); the walk on resume finds the edits. `enqueue` also bounds it at 65,536 messages, one `Overflow` beyond (FSEvents, Windows; cases `🪣️queue.json`). No case runs `discard` itself.
- **Sources hashed after a change only.** `NativeProbe` lists and stats the sources, and reads them only when a path, size or time changed (law).
- **Validator once; retirement records** read again only when their file's time or size changed (laws). A record by another author is read every time.

**Memory.** Nothing here shrinks the maps. After (1) delete expiry wired: (2) drop `ManifestDigest`'s second copy of path and hash; (3) read the columnar `state.ckp` in place instead of building owned maps. No memory figure is claimed.
