# Memory of the native sync program, 30 December 2026

Analysis only: nothing built, installed, restarted or changed on live. Code read: the worktree of today (`R` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree`, `P` = `R/🔁️replica`). Census script: `sync-memory-state-census.py <state.ckp>`.

## Short answer

The program holds the whole synchronized history as text, twice (`files` and `manifest`), 1.53 million rows each, although only about 514,000 are files. Further tables repeat the same paths. On top come temporary copies (save, journal index, scan) of up to about 2 GB. No small change reaches 600 MB; three changes together can.

## Measured

| What | Value |
|---|---|
| Hub process, `footprint` 07:13 / 07:19 | 2718 MB / 2607 MB; highest since start 4076 MB |
| Hub allocator, `vmmap -summary` | 2.3 GB in 14.97 million live allocations; 2.5 GB dirty+swapped; 237 MB (10 %) fragmentation; `vmmap` took 18 s wall time (longer than the brief's "some seconds"; used once, do not repeat on a loaded hub) |
| `state.ckp` of the hub | 303 MB; 1,529,998 rows: 514,270 files, 108,042 links, 907,686 deletions; mean path 98.5 bytes; 301,935 directories over all rows, 258,989 over live rows |
| Rows below `.git/objects/` | 888,475 = 58 % of rows (824,778 deletions = 54 % of all rows and 91 % of all deletions; 63,697 files). `manifest` is a mirror of `files`, so the same share holds for it |
| Journals of all origins | 379 MB, 1,080,666 events, 727,281 distinct contents, 602,427 distinct paths |
| Git objects in the journals (the fold's input) | 485,407 events = 45 % (34 % of the bytes); 355,866 distinct paths = 59 % |
| Ring memo | 20,000 paths, 43,134 contents |
| Rows two days earlier (`replica-memory.md`, 28 December) | 1,397,857; so about +60,000 rows a day |

Each process over 9 minutes, from `memory.json` (MB; n = distinct records):

| Machine | lowest | median | highest | Machine | lowest | median | highest |
|---|---|---|---|---|---|---|---|
| m02 | 2403 | 4005 | 4169 | m15 | 2722 | 2756 | 3978 |
| m03 | 2165 | 2252 | 3241 | m16 | 3525 | 4571 | 5038 |
| m06 | 2275 | 2456 | 3270 | m17 | 2285 | 2343 | 3754 |
| m07 | 2919 | 4400 | 4528 | m18 | 2947 | 2972 | 4206 |
| m08 | 2316 | 3971 | 4241 | m20 | 2394 | 3417 | 4007 |
| m10 | 2580 | 2847 | 3398 | m21 | 2847 | 3339 | 4534 |
| m11 | 2155 | 2273 | 3451 | m22 | 2298 | 3999 | 4112 |
| m14 | 2485 | 2755 | 3277 | hub | 2511 | 2808 | 3835 |

## Calculated: structures of the hub

Sizes from the types and the census; heap blocks rounded to 16 bytes; hash table = next power of two of buckets (8/7 of the entries) x (key + value + 1). Calculated, not measured per structure (`heap` is forbidden).

| Structure (file:line) | Entries | One entry | MB | Lives |
|---|---|---|---|---|
| `files: BTreeMap<String, Known>` (`P/⚙️engine/🦀️.rs:54`) | 1,530,000 | node slot 24+96 (about 150 with node slack) + path (mean 107) + hlc 32 + checksum 64 (files) or target 48 (links) | **481** | always |
| `manifest: HashMap<String, Entry>` (`:55`) | 1,530,000 in 2,097,152 buckets | bucket 89 + path + hlc + checksum or target | **438** | always |
| `ManifestDigest.terms` (`P/🏃️daemon/🩺️report/🦀️.rs:26`) | 622,000 live | bucket 105 + path copy + checksum copy | **240** | always |
| `DirectoryTable.rows` and `.members` (`R/🎣️tiers/🦀️.rs:130`, filled `P/🏃️daemon/📡️tiers/🦀️.rs:96`) | 259,000 | path twice (172 each), row 41, vector 24 | **125** | always |
| `verdicts: HashMap<String, bool>` (`⚙️engine/🦀️.rs:158`) | 450,000 | bucket 33 + path copy | **91** | always |
| rings (`P/🗃️engine-ring/🦀️.rs:14`) | 20,000, may grow to 101,000 | path, head, up to 12 contents | 8 (to 40) | always |
| `lineage` (`R/📒️journal/🧬️lineage/🦀️.rs:11`) | paths with an event since the start | path + up to 64 checksums of 88 | up to 50, **inferred** | grows, never shrinks |
| memos, raw bytes (`⚙️engine/🦀️.rs:58`) | 9 | recent.hashes 8 MB, hot 2 MB | 11 | always |
| walk list, `walk_step` (`P/⚙️engine/🔏️rules/🦀️.rs:24`) | 622,000 | path copy + 24 | 125 | while a tree walk runs (most of the time) |
| scan pass `Scan` (`P/🏃️daemon/📡️tiers/🦀️.rs:27`, built `:172`) | 1,530,000, deletions too | path copy + 24 + time + order | 225 | while a file pass runs |
| `twin_index` (`⚙️engine/🦀️.rs:149`, built `P/🛬️engine-follow/🦀️.rs:625`) | 622,000 | folded path + path | 246 | after the first applied deletion; rebuilt after folds |
| `shas_cache` (`⚙️engine/🦀️.rs:67`) | 727,000 | bucket 25 + 64 | 73 | after the first question; re-read from all journals after a fold |
| journal index `PathHistory` (`P/📜️engine-history/🦀️.rs:48`, built `:57`) | 602,000 paths, 1.08 million events | path, vector of 64-byte rows (first block 4 rows), hlc, checksum | about 370 | one publish round |
| save: `snapshot()` rows (`P/⚙️engine/💽️persist/🦀️.rs:12`) | 1,530,000 | path copy + 112-byte row + hlc | about 420 | one save |
| save: compact tables, then bytes (`P/💽️engine-persist/🦀️.rs:102`; one allocation per number in `P/📇️book/📥️load/🦀️.rs:173`) | | about the state file, twice | about 600 | one save |

Not large: `bases`, `dropped`, `queue`, echo and kept maps (own or waiting paths only), ignore caches (bounded), journal read-ahead (`R/📒️journal/🔭️rounds/🦀️.rs:10`, at most 100,000 events), git answers (no long-lived cache found).

## Check of the sum

| | MB | Share of 2718 |
|---|---|---|
| Always-present structures | about 1440 | 53 % |
| with walk list | about 1570 | 58 % |
| with scan pass, twin index, checksum set | about 2110 | 78 % |
| plus measured allocator overhead (fragmentation 237, emptied large blocks about 150) | about 2500 | 92 % |

- The allocation count fits: about 13.7 million from these structures against 14.97 million measured.
- **The always-present structures alone explain less than two thirds.** Two thirds are passed only if walk, scan, twin index and checksum set were present when measured. That is **inferred**, not observed. Missing otherwise: up to about 700 MB.
- The save peak (about 1.0 GB, plus 0.37 GB if a journal index lives at the same time) fits the measured 4076 - 2718 = 1360 MB.

## Older running program against live

Measured by `git diff d9a463a0f42` (read only): every structure above exists in both. Since then the publish path was reorganized (one journal index per round, `Round`/`Cache`), a loaded queue was added, nothing was made smaller. **Live does not need less.** `save-lean-stage` (28 December) is not on live and no stage folder of it was found. The newer candidate adds a journal index that is **kept** (its own estimate 200 MB, `native-after-next.md`; here about 370 MB): measure it with `memory-trial.sh` before any yes, on data that contains the deletions.

By the attestations the hub does not run `e13d499a` but `8c3af72f`, and m16 runs `48ceffa6`; this was not traced further.

## Why machines differ by a factor of two

- **Measured:** one machine alone moves between about 2.2 and 4.5 GB within 9 minutes. A single reading of the fleet mostly shows the moment each process was in.
- **Measured:** no link with age (m02, 141 h: lowest 2403; m22, 29 h: 2298; m03, 4.5 h: 2165). All machines read the same about 24 journals.
- **Measured:** the allocator gives the peaks back (the process falls again; hub 4076 to 2607). Retention is not the main cause.
- **Inferred:** the difference is made of the temporary structures (table above, lower half), which overlap differently.
- **Not explained:** on m02, m07, m08, m16, m22 the median is near the highest value, so about 1.5 GB stays for more than half of the time. A save is too short for that. Long publish rounds holding the journal index, a walk and a scan together give at most about 1 GB. m16 also has a higher floor (3.5 GB).

### The re-reading of all journals (question of worker-readiness)

- Source: `P/📜️engine-history/🦀️.rs:57` (`indexed`) reads every segment of every origin with `read_to_string` and builds the index; `:99` (`stored_shas`) reads them all again for the checksum set.
- It lives in the `Cache` of one round (`P/🔄️engine-refresh/📮️publish/🦀️.rs:39`, created at `:117`).
- It is **not built in every round** with a waiting file, only when a file needs history: content also held by others (`:438`, `:468`, `:473`), own successor (`:61`), a kept-file burst (`:265`), a path without an applied head (`:581`). How often that happens was not measured.
- It explains about 0.4 GB of a peak (calculated). It does **not** explain memory that is never given back: no such amount was found (10 % fragmentation).

### Git objects left out

| What is left out | Saved, steady | Saved in peaks |
|---|---|---|
| all 888,000 `.git/objects` rows | `files` about 220, `manifest` about 180 (table halves), terms, walk, twin about 20: **about 420 MB**; scan pass 90 more | journal index about 185, save about 400 |
| only the 825,000 **deletions** of them | **about 370 MB**, scan 85 | about the same as above less 30 |

With today's program the hub would then hold about 2.2 to 2.3 GB, not 600 MB. Leaving out the live objects would stop their synchronization; leaving out their deletions does not: the name is the content, so an object that comes back is harmless garbage for git. The manifest digests leave `.git` and deletions out (`manifest_rows`, `ManifestDigest`), so old and new programs should still agree (**inferred**, needs a test). At +60,000 rows a day the `manifest` table doubles in about 5 days (1,835,000 rows): +190 MB.

## Proposal, in order of gain

Sizes of change are estimates from reading; gains are calculated for the hub.

| # | Change | Gain | Size | Risk |
|---|---|---|---|---|
| 1 | The compact tables (`📇️book`, exist and are tested) stay in memory as the only register; `manifest` becomes `files` plus a small overlay of rows that differ (as `state.ckp` already stores it). The maps become an interface first, without change of behaviour | resident -920, +400: **about -0.5 GB** | about 150 places (`.files.`/`.manifest.` uses), 1,500 to 2,500 lines | high: core of the sync; needs the long scenarios and a two-program trial |
| 2 | Everything else refers to the row number: digest from the table's own fold (drops `terms`), one bit for `verdicts`, numbers in scan and walk, twin and directories from the book | **-0.45 GB resident, -0.6 GB while passes run** | 400 to 600 lines | medium; follows 1 |
| 3 | Save writes from these tables, column by column, no row copy | **peak -1.0 to -1.3 GB** | 150 to 250 lines | medium: a torn or wrong state file; the file stays byte for byte the same, which is testable |
| 4 | Journal index: built once, extended with new events, keyed by row number, or on disk; `shas_cache` from the same | peak **-0.3 to -0.4 GB**, far less reading | 200 to 300 lines | medium: a stale index could let an old content be sent |
| 5 | Deletions of git objects leave the register (rule: below `.git/objects/`, no file, older than N days) | today **-0.37 GB**, after 1 about -0.17 GB; stops half of the growth | under 100 lines | low to medium; other deletions need the silent-machine rule of `replica-memory.md` and a decision |
| 6 | Bounds for `lineage` and rings | stops growth, up to -0.1 GB | under 50 lines | low |

**Expected result (calculated, not measured):** 1+2: register about 400 MB with all deletions, about 230 MB without the git ones; with rings, lineage, code and allocator about **0.45 to 0.55 GB resident** (about 0.4 with 5). With 3 and 4 peaks stay about 0.2 GB above that. So "below 600 MB" needs 1, 2, 3, 4 and, for the peaks and some room, 5.

**If a smaller first step is wanted** (before 1): shared texts `Arc<str>` for path, hlc and checksum of `files` and `manifest` (about -0.2 GB), `terms` removed (-0.24), twin index keyed by a number (-0.2), save-lean (peak about -0.5). Together about -0.6 GB steady: hub near 2 GB. It does not reach the aim and most of it is thrown away by 1.

## Without a new native program

**None of the proposal.** All of it is native code. Not recommended and not tried:
- A restart gives back fragmentation, `lineage` and the grown tables for a while, not the register; restarts are held anyway.
- Rewriting `state.ckp` by script without the git deletions (program stopped) would save about 0.37 GB. It is a migration of sync state and collides with the holds (no reset, held deletions stay); only with the user's yes.
- Compacting the journals would shrink the journal index and its reading (peak only). Not assessed with the installed program.

## Not done

No profile per structure (would stop the process), no test of any saving, no look at other machines beyond the published files, the lifetime of the plateaus not traced.
