# Replica supervisor memory, 2026-12-06

Scope: the resident replica daemon (`bun …/🔁️replica/🛟️supervisor/🟦️.ts --boot-child run`, pid 89483 at the time) on the 16 GB macOS host. No ticket was opened, closed or reopened. No tree-modifying git ran. The running supervisor was not killed. Scratch files live in `🗑️generated/replica-mem/` (only that subfolder is mine).

## 1. What was measured

| Fact | Value | How |
| --- | --- | --- |
| State size | `state.ckp` 272 MB: 1,174,642 paths, 970,812 live local files (336,268 tracked + about 460k loose `.git/objects` files are shared), book pages 140 MB | header of `.cache/f/state.ckp` |
| Steady state of the compact tables | 391 to 439 MB footprint, 377 MB JS heap (typed arrays count into the heap), after open and a forced full GC | `footprint` plus `bun:jsc` in a harness that opens a copy of the real state (`lock:false`, copy in `🗑️generated/replica-mem/mirror`) |
| Live daemon | footprint 1.09 to 1.35 GB; `vmmap`: tag 1 (allocator heap) 391 MB resident, 376 MB dirty and **792 MB swapped out**; peak footprint 1.5 GB (earlier processes: 2.4 and 2.7 GB, see `loop-blocked-*.sample.txt`) | `footprint`, `vmmap -summary`, 2 s samples against `beat.json` activity |
| RSS lies | live RSS 427 MB while the footprint was 1.1 GB; in a harness the RSS read 1.19 GB while the footprint was 406 MB | `ps` against `footprint` |

So the tables are not the problem: they are about 400 MB, as the README says (about 1 MB per 1,000 paths). The daemon carried **2 to 3 times** that, and every restart peaked higher.

### Root cause

`foldedDirectories()` in `🔁️replica/🟦️.ts` (the filter of `settleClashes`, run on every follow pass that applies events) held a `Map<string,number>` with one string per directory of the case-folded tree (225,604 keys), built by a pass that makes a fold string and a slice per ancestor of each of the 970k files (about 10 M short strings). It was rebuilt completely whenever `files.writes` moved without `setFile` knowing, and eight call sites write registers directly (`files.write`, `clearId`, `copyRow` in follow, adopt, operations, `replayOwnTail`, the clash retirement). Measured on the real state:

- one build: 1.0 to 1.25 s synchronous, **+285 MB footprint**, the Map kept for ever;
- three rebuilds in a row: 439, 724, 576, 890 MB footprint although the JS heap was constant (377 MB) and `Bun.gc(true)` ran between them: the typed arrays count into the runtime heap size, so its collector lets short strings grow to a multiple of the live tables before it runs, and the allocator never gives the pages back; a later harness run with the Map-free build grew to 1.38 GB and was killed by the warden (exit 137);
- that matches the live process (1.1 GB footprint, 800 MB of it swapped dead pages) and the 55 s `follow` turns of `beat.json` (`longestActivity: follow`) that ended in 32 `loop-blocked-restart` records. A swapped-out process stalls in the rebuild, the watchdog kills it, the next open peaks at 2.4 to 2.7 GB and the cycle repeats. The stack samples of the blocks show the main thread in synchronous `stat`/`openat`/`read`, which is what a swapped-out process looks like; I did not prove that chain end to end, only the memory side of it.

Not the cause (checked): the checkpoint load (reads straight into the final arrays, footprint 406 MB), the WAL replay, `walkLocalV1` (bits plus a columnar changed list), the journal slice (1,024 events per slice, `followBudgetMilliseconds` 500), `replica.changed`, the queue.

## 2. What changed

Schema first (`🔁️replica/🧬️schema/🔣️.json`):

- `FoldedDirectories` `{slotBits:21}`: two hashed 2^21 counter arrays, 16 MiB in all, allocated on first use.
- `MemoryBudget` `{baseMegabytes:192, megabytesPerThousandPaths:0.6, sampleMilliseconds:30000}`: 897 MB for the real tree against 440 MB measured.
- `Status.daemon.memory`, event kind `memory`.
- `🛡️resilience/🧬️schema/🔣️.json`: `Beat.memory`.

Code:

- `📇️book/🟦️.ts`: `FoldedDirectoriesV1` (count is the smaller of two slots, so a collision only raises it and an exact scan runs that was not needed; it never hides a file). `CompactTableV1` owns it: `write`, `copyRow` and `clearId` update it on a transition of "live and no delete", `adopt` and `clear` drop it, `foldedBelow(key)` builds it from the UTF-8 bytes of the path book on the first question (no string for ASCII paths, the string fold for the others). No writer can bypass it any more, so there is no rebuild loop. `ReplicaBookV1` gained `pageOf`, `offsetOf`, `lengthOf`.
- `🔁️replica/🟦️.ts`: `foldedDirectories`, `countBelow`, `directoryKeys` and the `held` bookkeeping of `setFile` and `forget` are gone. `settleClashes` no longer builds the sorted array of every live file (`ordered`, 970k objects) for a positive filter answer: `scanInsideV1` does one sliced pass for the wanted directory names (yielding between slices), `sortInsideV1` restores the old order.
- `🧠️memory/🟦️.ts` (new): `memoryBudgetMegabytesV1`, `sampleMemoryV1` (footprint through the existing host-capacity observer, alone, so macOS, Linux and Windows are covered; resident set where unreadable), `ownFootprintMegabytesV1`.
- `reviewMemoryV1` (in `🟦️.ts`), called from the daemon loop every 30 s without blocking it: publishes the sample with `memoryV1`, above the budget runs `settleHeap()` and says one `memory` event per crossing. It is not a failure and never costs trust.
- `🛡️resilience/🟦️.ts`: `MemorySampleV1`, `memoryV1` (same hook pattern as `activityV1`). `🛟️supervisor/🟦️.ts`: the watchdog writes the sample into every beat (shared buffer 24 to 56 bytes; the file stays self-contained).
- `repo replica status`: `Memory: footprint N MB, resident N MB, heap N MB, budget N MB` (or `… is over the budget of N MB …`), English and German (`status.daemon.memory`, `status.daemon.memory.over`).
- README capacity section documents the budget, the footprint-over-RSS rule and the "no string per path" rule.

No format change: the checkpoint, the WAL, the journal and the store protocol are untouched. `beat.json` and `status` gained one optional object each; an older reader that validates the beat would refuse the new field, but the beat is read only by the same module on the same machine and the supervisor and the daemon ship together, so there is no live-peer impact. The daemon of the running host picks the change up at its next restart (not triggered).

## 3. Result

Real state, `🗑️generated/replica-mem/measure5.ts` (4 builds with reset and full GC between them):

| | before | after |
| --- | --- | --- |
| first build | 1.0 to 1.25 s, +285 MB | 0.8 to 0.9 s, +0 MB beyond the 16 MiB arrays |
| footprint after 4 builds | 439, 724, 576, 890, then 1.38 GB (killed) | 401, 385, 382, 382, 382 MB (flat) |
| recurring cost | full rebuild on any direct register write | none |
| filter memory | 225,604 strings | 16 MiB fixed |

Expected steady state of the daemon: about 400 to 450 MB footprint, peak at open about 450 MB. This was measured in a harness on a copy of the real state, not yet on the live daemon, which still runs the old code.

## 4. Tests

- `🔁️replica/🧪️tests/🧠️memory.ts` (new), `bun test`: 3 tests, all pass.
  - 200,000 synthetic entries (202,082 directories, mixed case) plus 2,000 accented paths: every directory count of the filter is at least the exact count and equal for at least 99 % of them; absent names answer positive below 2 %; after deleting, clearing and adding 30,000 entries the counts still hold without a rebuild (`ready` stays true); `adopt` drops it and the rebuild agrees; the filter allocates at most the 16 MiB plus 4 MB; the table costs under 450 bytes per path (344 measured).
  - Independent oracle: `🧠️memory.py` (Python, `str.lower` and prefix counting) gives the same counts as the exact JavaScript count for all 200k paths and the filter never undercounts.
  - Budget arithmetic, verdict from the footprint, fallback to the resident set when the observer answers null or throws, `Beat.memory` accepted by the closed beat schema and an extra field refused.
- Existing suites after the change: `⚖️clash/🧪️tests` 24 pass (real replica fleets, exercises `settleClashes`), `🧪️tests/🟦️.ts` pass, `🧪️tests/🗜️book-compaction.ts` pass, `🧪️tests/🛟️boot.ts` pass, `🧪️tests/🛡️resilience.ts` 24 of 25 (see below).
- Type check (`tsc` over the changed entry files and their imports): no error in any file I touched; 11 errors exist in unrelated files (warden, disk-recovery, closure).
- `🛡️resilience.ts` "a lock … steal race": fails with `ReplicaBusyV1` for all eight opens because macOS treats pid 2147483646 as alive. It does not touch any code I changed (`acquireLock`) and fails the same way in a standalone script; it is a pre-existing, host-specific failure.

## 5. Follow-ups (not done, on purpose)

1. **String-heavy git passes**, same failure mode as the Map but not measured here: `parseGitViewV1` (the whole `git status` as one string, split, a `lines` array plus several Sets), `trackedEntriesV1` and `spellingV1` on APFS (336k tracked entries as objects and strings, only on case-insensitive volumes), `stageMissingV1` (a 336k-line `ls-files -s` into a Set of oids). Each is a transient of 100 to 300 MB at the 970k-file scale. They should stream the git output in chunks and keep ids, not strings. Measure with `reviewMemoryV1` samples in `beat.json` first, now that they exist.
2. **Allocator retention**: freed pages stay in the footprint after a garbage-heavy pass. `MIMALLOC_PURGE_DELAY=0 MIMALLOC_PURGE_DECOMMITS=1` showed no clear gain in one noisy run, so nothing was shipped. A restart on a sustained over-budget verdict is possible with the existing `restart` path (as `bookCompactionDueV1` does), but a restart peaks at open, so I left it at "collect and say".
3. **`repo replica status` loads the whole state** (`tablesV1` plus `loadLocal`, about 400 MB) into a throw-away process each time; it could read the counts from the checkpoint header and the beat instead.
4. **Loop blocks in `follow`** (synchronous `lstatSync` and `readFileSync` in `hotChanged`, `materialise`) are a separate latency issue; the memory fix removes the largest synchronous block in that phase (the 1.2 s rebuild) but not the per-file syncs.
5. The README capacity figure "idle daemon 240 to 290 MB" refers to 270k paths; the tree now has 1.17 M paths, so the 400 MB measurement is consistent with 1 MB per 1,000 paths.

## 6. Files touched

`🔁️replica/📇️book/🟦️.ts`, `🔁️replica/🟦️.ts`, `🔁️replica/🧠️memory/🟦️.ts` (new), `🔁️replica/🧮️operations/🟦️.ts`, `🔁️replica/⌨️command/🟦️.ts`, `🔁️replica/🛟️supervisor/🟦️.ts`, `🔁️replica/🧬️schema/🔣️.json`, `🔁️replica/📖️texts/🔣️.json`, `🛡️resilience/🟦️.ts`, `🛡️resilience/🧬️schema/🔣️.json`, `README.md` (all below `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/`), tests `🔁️replica/🧪️tests/🧠️memory.ts` and `🧠️memory.py`.
