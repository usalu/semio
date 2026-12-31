# 🧠️ Memory of the fleet program (30 December, evening)

> **Read first:** `sync-memory-2026-12-30.md` (this morning, ticket `☀️17/SATURATE-WORK-FLEET-…`) is the basis. It measured the sync's memory and explains it table by table. This page only adds the rows per folder (evening) and the roles beside the sync. Two statements of the first version are WITHDRAWN against it (22:14): "about 1.7 GB not explained" and "freed memory that the allocator keeps"; the text below is corrected.

**In short:** the gigabytes are the sync process itself. On the hub it keeps **1.55 million entries, and 63 % of them are deleted files**; 58 % of all entries are git's loose objects, nearly all deleted. It holds every entry twice in memory. Every cure needs the native program.

"Measured" = read from the process or a record; "inferred" = concluded or calculated. No `vmmap`, `heap`, `leaks` or `sample` was run. Nothing ended, no worker asked.

## 1. Not counted twice (read, live)

`W` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden`
- "others" skips every process that is, or descends from, a subject (`W/🟦️.ts:511-521`), and every live booking is a subject (`W/🔁️loop/🟦️.ts:787`, `:813`).
- The measure is macOS `phys_footprint`, compressed and swapped memory at full size (`W/🔁️loop/🟦️.ts:352-361`, `:413`).
- m10: row `boot.sh` 4,074 to 5,221 MB in 13 processes, of which the sync 3,058 to 4,200. The bookings (9, about 3,000 MB) are not in it; they are the `dev mcp` servers, not the roles.

## 2. The hub's sync, measured at 22:05

`footprint -p` (tried first on a process of my own, 1.6 GB: longest gap 22 ms against 25 ms idle) and `ps`: **footprint 2,737 MB, peak 3,882, resident 1,610**. All of it is the allocator's heap (`Malloc Small` 1,846, `Large` 874); no mapped files, small stacks. About 1.1 GB is compressed or swapped.

## 3. What is tracked (counted in the hub's `state.ckp`, generation 9718)

1,545,145 rows: **457,427 files, 979,676 deleted, 108,042 links**.

| Top folder | Rows | Deleted | Files |
|---|---|---|---|
| `.git` | 900,681 | 898,803 | 1,878 |
| `.🧬semio` | 280,901 | 43,973 | 236,927 |
| `✏️s` | 142,666 | 1,761 | 140,905 |
| `.cache` | 119,322 | 11,282 | 0 (108,040 links) |
| `🧰️framework` | 73,274 | 7,207 | 66,067 |
| `.bazel-sandbox-*` (three) | 15,164 | 15,164 | 0 |
| all others | about 13,000 | | |

- In `.git`: `objects` 898,374 (896,673 deleted), `refs` 2,305.
- Ticket folder by month: 2026-11 142,937 (45,799 deleted, 33,880 links), 2026-09 55,504, 2026-12 43,223, 2026-10 41,890, 2026-08 34,962, earlier about 18,000.

**The history, not the tree, is what grew.** 92 % of all deleted rows are git loose objects.

## 4. Bytes per tracked file

**On disk** (`state.ckp`, 299 MiB of parts, columns): names 98, hash 32, size, three times 8 each, name start 8, others about 30 per row. About 200 bytes.

**In memory** (read: `💽️engine-persist/🦀️.rs`, `load_slot`; `⚙️engine/🦀️.rs` `Replica`):

| What | Per row (inferred) | All rows |
|---|---|---|
| `files: BTreeMap<String, Known>`: node 125, path 100, time stamp text 32, hash as 64 characters (files only) | about 280 | about 430 MB |
| `manifest: HashMap<String, Entry>`: a **second copy** of path, time stamp and hash (`tables.manifest.mirror(&tables.files)`) | about 275 | about 420 MB |
| Also twice: hashes again in `shas_cache`, paths again in `lineage`, `bases` and the waiting sets | small | 50 to 100 MB |
| Each save (`⚙️engine/💽️persist/🦀️.rs` `snapshot`, `write`): a third copy of all rows, the column tables again, then the file's bytes again | | about 1.1 GB, for the time of the save |

The two maps are about 0.9 GB. They are not all there is: the morning page finds about 1.4 GB always present (also the digest terms, the folder tables, the verdicts), about 2.1 GB with the walk, scan, twin index and checksum set, and measured the allocator's fragmentation at 237 MB (10 %). The save explains the peak.

**Workers, 2,387 to 4,447 MB:** one reading shows the moment a process is in. The morning page saw one machine move between 2.2 and 4.5 GB within 9 minutes, and the process falls again after a peak; the allocator gives it back. Inferred there: temporary tables that overlap differently; a long high level on some machines is still open.

## 5. A denser form: estimates, largest first. All need the native program

| # | Change | Saves, steady | Saves, peak | Note |
|---|---|---|---|---|
| 1 | Keep the rows in memory as the file holds them (columns, names once), not as two maps | about 550 MB | and the third copy at each save | the largest, and the most work |
| 2 | Drop deleted rows that no machine can still need, above all `.git/objects` | about 400 MB, file 313 → about 150 MB | about half of the save | needs a rule for when a deletion may be forgotten; without it a machine that was away would bring files back |
| 3 | Write the checkpoint row by row, without a copy of everything | 0 | about 1 GB | |
| 4 | Without 1: keep the manifest as differences from `files` only | about 420 MB | | contained in 1 |
| 5 | Without 1: hash as 32 bytes, time stamp as numbers | about 180 MB | | contained in 1 |

**Without a new program:** nothing shrinks the rows already held. Taking git's objects out of the sync (the open question 14) stops new ones; the old rows stay. Retired machines and old copies are not what fills it: it is one row per path, not per machine.

## 6. The look on a sync in scratch

Dropped for now (the morning page answers most of it).

## Still open

Step 2 (what is above 100 MB beside the sync). Step 1 (memory per role) is built by worker-readiness.

## Roles above 100 MB beside the sync (hub, `ps`, 22:15, resident memory)

| Process | MB | Note |
|---|---|---|
| cache service | 574 | off on workers |
| agent | 556 | on every worker |
| graph service | 312 | |
| ready | 237 | |
| pool | 175 | |
| spool (18:00 figure) | 143 | |
| graph work while a graph is read: farm worker, walk children | 1,507; 776, 185, 184 | gone afterwards |

At rest the roles above 100 MB are about 2.0 GB of resident memory on the hub, about 1.4 without the cache service. Workers' own role figures are not published; `memory.json` shows only their small helpers (healer 43, fleet status 43, power 30).
