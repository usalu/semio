# 🗜️ Third build: the register in its compact form (1 January 2027)

Design only. Nothing changed in the program. Text read: `second-build-check-4-folder` (moved on to check-6 while this ran). Model: `/private/tmp/claude-501/s/721204036117/scratchpad/third-build-model/` (`model.c`, `extract.py`, `reshape.py`, `run.sh`, `run.log`).

## Measured figures

**Only today's shape is measured.** The hub's load stayed above the calm limit (24) for most of 07:00 to 10:45, so the runs for (a), (b), side tables and the two malloc settings did not happen. Their figures below are **calculated**, not measured.

| 1,397,857 rows, `files` + `manifest` only | today (measured) | (a) (calculated) | (b) (calculated) |
|---|---|---|---|
| physical footprint | **980 MB** (1,001 after 300,000 updates) | about 0.7 GB | about 0.36 GB |
| pieces | **6.80 M** | about 3.0 M | under 2,000 |
| million lookups, `files` / `manifest` | **2.5 to 2.7 / 0.5 to 0.6 µs each** | not measured | not measured |
| walk over all rows in order | **18 to 28 ms** | not measured | not measured |
| a save that copies the rows as text (installed program) | **+264 MB at the peak, +143 MB stay after it** | | |

Model: C, `cc -O2`, Rust's sizes and the system's malloc, a B-tree with 9 of 11 places filled and a hash table with 2^21 slots. Paths, stamps and checksums from the journals (1,151,373 events, 647,880 paths, mean 97 bytes with the padding). The journals no longer hold most deletions, so 749,977 paths are variants of real ones and the mix was set to the hub's (63 % deletions, 29 % files, 8 % other). Limits: no Rust, no running program, no side tables, less fragmentation than a process that ran a day.

The runner `run.sh` is stopped and kept. (a), (b) and the allocator settings are measured on the coordinating session's word, after the memory trial of both sync programs.

**What this means for a Mac (calculated):** the two maps are about 1 GB of the hub's 2.4 GB in use. (b) takes about 0.6 GB of it away, (a) about 0.3 GB. (b) **alone does not bring the program near 0.3 GB**: side tables, the installed program's extra tables and freed memory that macOS keeps stay. **Recommendation: (b), calculated, to be confirmed by measurement;** start with step 0 and then `manifest`.

This item comes AFTER items 0 to 2 of `third-build-list.md`: two versions of one file come first (coordinating session).

## Where the pieces are (by reading; counts for 1,397,857 rows: 877,481 deletions, 406,811 files, 113,565 other)

| Table | Rows | Pieces per row | Pieces | Bytes per row, allocator rounding included (estimate) |
|---|---|---|---|---|
| `files` `BTreeMap<String, Known>` | 1.40 M | path, stamp; checksum for a file; node 1/9 | 3.5 M | path 112 + stamp 32 + checksum 64 + node 1536/9 = 170 |
| `manifest` `HashMap<String, Entry>` | 1.40 M | path, stamp; checksum | 3.3 M | path 112 + stamp 32 + checksum 64 + 2^21 slots of 89 B = 133 |
| `verdicts` (`⚙️engine/🧾️proof`) | live rows, about 0.5 M | path | 0.5 M | 112 + slot |
| `ManifestDigest.terms` (`🏃️daemon/🩺️report`) | live files 0.4 M | path, checksum | 0.8 M | 176 + slot of 105 |
| `twin_index`, only after a first question about a twin | live 0.5 M | folded path, path | 0 to 1.0 M | 224 + slot |
| recent-content rings, at most 100,000 paths | 0.1 M | path, head, list, contents | 0 to 0.5 M | about 500 |
| `lineage`, `bases` | grows while running | path, list, contents | not known | not known |
| marks (`kept_marks`), holds, echoes, notes (`memos`: raw bytes) | small | 1 to 3 | under 0.1 M | small |
| journal index (this text: numbers only; texts of asked paths up to 32 MB) | events 1.15 M | none | under 0.3 M | 32 B per event |
| proof verdicts of packs, module stamps | thousands | | small | |
| **Sum** | | | **8 to 10 M** | |

**Missing: 5 to 7 M of the 15.7 M.** The hub runs the installed program of 21 December, not this text (read at commit `f7277870b18`, 22 December):
- `shas_cache` is a `HashSet<String>` of every checksum of every journal: about 0.56 M pieces, for ever.
- A publish pass that asks about a path builds `HashMap<String, Vec<(String, Option<String>, …)>>` of **every event of every journal**: about 2.5 to 3 M pieces while the pass runs.
- A save copies every row as text first: about 4 M pieces while it runs.
- A save or a pass running at 06:16 would explain the rest (**assumed**). `heap` on the daemon would settle it; not run, it halts the sync while it walks.

## Two designs

### (a) Shared texts
Path and stamp as `Arc<str>` held once by `files`, `manifest` and the side tables; checksum as `[u8; 32]` inside the row.
- **Reading places:** order and lookups stay as they are. A shared text reads like a text. But the checksum changes its type: 246 lines outside tests name `Operation::…`, and the type `Entry` belongs to the journal crate, so events change too, or the register gets its own row type.
- **Order by path:** unchanged, the tree stays.
- **Lookup:** as today.
- **Steps, each runs alone:** 1. stamp shared. 2. path shared between the two maps (built so at load). 3. own row type with 32-byte checksum.
- **Limit:** one piece per path and per stamp stays, and both containers stay.

### (b) Numbered rows in the tables that exist (recommended: calculated, to be confirmed by measurement)
`📇️book` (paths in 1 MB pages, number per path) and `🗂️table` (columns; stamp as number, 32-byte checksum) stay in memory. `load_state` already builds exactly these and then turns them into text; that turn goes. The save copies columns instead of building tables row by row.
- **No extra layer for changed rows:** the columns are written in place.
- **Order by path** is needed at six places: `📡️tiers` 141 and 215 (files below a folder), `🚪️engine-gate` 23 (count below a folder), `🧵️engine-modules` 12, `🔭️engine-drift` 32 and `🔬️compare` 41 (in slices, from a mark). For `files` only: a sorted list of numbers (4 B per row) plus a small `BTreeMap` of paths added since it was sorted. `manifest` needs no order (it is a hash map today).
- **Reading places:** 235 lines in about 35 files use `files` or `manifest`; 110 are a single lookup, 31 walk all rows, 22 write, 9 remove. Signatures with the map types: `lineage::admit`, `Judged::judgement`, `engine-retire`, `engine-gate`, `engine-modules`, `engine-compare`, `engine-persist`, trait `engine-follow`. The tests reach into the two maps on about 290 lines.
- **Lookup:** one hash, one probe, one compare, then columns. Text is made only for the row that needs it.
- **Side tables, last step:** `verdicts` one bit per number; `ManifestDigest.terms` goes (`Table.fold` is the same digest, to be proven by a test); `twin_index` can use the folded hash the book already keeps; `shas_cache`, rings, `lineage`, `bases` by number and 32 bytes.
- **Dead paths** stay in the book until `Book::compact`, which renumbers: every table keyed by number and the sorted list must follow.

## Order of work for (b)
| Step | What | Risk | Tests that would notice |
|---|---|---|---|
| 0 | memory test: 1.4 M invented rows, count pieces (the counting allocator of `💽️engine-persist/🧪️tests` line 7) | none | itself, red today |
| 1 | `register` as an interface over the two maps; no change of behaviour; lookups give a row by value | large mechanical change in 35 files that others touch | `⚙️engine` scenarios (`🌐️scenarios.json`, also played by the TypeScript twin), all engine tests, which need the same change |
| 2 | `manifest` behind it as `Table` | no order needed, smallest real step; a stamp that is no clock value is refused by the table (a save refuses it already) | scenarios, `manifest-proof` row digests, byte equality in `engine-persist` |
| 3 | `files` as `Table` with the sorted list | order wrong after an insert: a file skipped by drift check or a folder count too low lets a large delete pass the brake | delete-breaker tests, drift and compare fixtures; **new test needed:** walk in order after random inserts, deletes and compaction against `BTreeMap` |
| 4 | save from the columns | checkpoint bytes differ | `a_save_from_the_maps_writes_the_bytes_of_the_row_by_row_way`, checkpoint fixtures with the Python oracle |
| 5 | side tables by number | a bit or number kept over a renumbering | digest fixtures of `attest`, lineage fixture; **new test needed** for compaction |

Twin: `🟦️.ts` of the replica already has `ReplicaBookV1` and `CompactTableV1`; no fixture should change.
