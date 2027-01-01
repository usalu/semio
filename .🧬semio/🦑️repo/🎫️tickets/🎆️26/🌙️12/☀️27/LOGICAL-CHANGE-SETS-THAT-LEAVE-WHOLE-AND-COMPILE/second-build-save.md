# 💾️ Second build: the save of the replica state

## Point 4: does anything else hold 1 to 1.5 GB for minutes? (by reading, nothing measured)

**Answer: no single other holder of that size was found.** The save is the only place that adds about 1 GB (estimate below). Several smaller holders can stand on top of each other, about 0.6 GB together.

All paths are below `🔁️replica` in the base text. Rows assumed: 1,400,000, of them 877,000 deletions, paths 100 bytes.

| Where | What is held | How long by the code | Estimate |
|---|---|---|---|
| `🏃️daemon/📡️tiers/🦀️.rs:173` `begin_scan` | path text of EVERY row of `files`, deletions too, plus times and order | one whole pass of the known-file tier: 10 ms per turn (`fileSliceMilliseconds`), 5 % duty. Every deletion is also stat'd. With turns of 1 s, 1.4 million stats take many minutes, maybe hours. Then dropped; next pass after `next_delay` | 0.22 GB |
| `🔄️engine-refresh/🧾️proof` + `⚙️engine/🧾️proof/🦀️.rs:206` `start_proof` | `pass.table` (hash to clock text and flag) and `loaded` | a whole proof: all journals, 20,000 events per origin and slice. Also in every receive-only compare | 0.15 GB |
| `⚙️engine/🔏️rules/🦀️.rs:24` `walk_step` (kept in `run.paths`, `🏃️daemon/🦀️.rs:571`, and `sweep.paths`, `🔄️engine-refresh/🔬️compare/🦀️.rs:86`) | tree entries and a copy of all live paths while scanning (`paths.extend(self.files…)`), then the deduplicated list | a whole walk: published in chunks of 2,000, so minutes. The compare keeps it for the whole sweep | 0.25 GB for a moment, then 0.07 GB |
| `📜️engine-history/🦀️.rs:59` `PathHistory` | 32 bytes per journal event and kept rows | for ever, capped at 200 MB (`journalIndexBytes`) | at most 0.2 GB |
| `🏃️daemon/🩺️report/🦀️.rs:30` `ManifestDigest.terms` | path, checksum text, term per live file | for ever | 0.15 GB |
| `⚙️engine/🦀️.rs:695` `event_knows` → `stored_shas` (`📜️engine-history/🦀️.rs:218`) | set of 560,000 checksum texts | until the next fold plus a new question; rebuilt by reading and parsing ALL journals on the loop thread | 0.07 GB; the cost is time, not memory |

Looked at and small or not in the daemon:
- The tree compare rows (`🔄️engine-refresh/🔬️compare`): chunks of 2,048.
- The apply plan (`🛬️engine-follow/🦀️.rs:728`): a bounded heap.
- The seed from a snapshot: 8 batches of 4,096 rows in flight.
- A full fold of all journals (`🧮️operations` `fold_store`, about 0.45 GB per fold by the same per-row sizes) is called only by `🗜️compaction`. The daemon uses only the settings and the lag jump of that crate.
- `adopt_worktree` (`⚙️engine/🦀️.rs:833`) clones the whole manifest, but only at a first start without state.

**Also seen, in scope of my folders but not changed:** `load_state` (`💽️engine-persist/🦀️.rs`) holds the tables, a vector of all rows and then both maps at one time, once at each start. Estimate 1.2 to 1.4 GB for some seconds.

**So why did people see jumps for one to two minutes?** Assumed, not measured: a save that runs on a Mac under memory pressure is slowed by swapping, and the allocator keeps freed small blocks for a while.

## Stage `~/.local/share/semio/second-build-save-stage`

6 files. Bases are the texts in B. **Never compiled, never run, never measured.** Paths below are under `🔁️replica`.

### Review of `save-lean-stage` (read)
- No error found in types, borrows, moves or imports of its 5 files. Its bases equal B.
- Written bytes: same. The column encoders give the same little-endian bytes. The pages are moved and the last one is cut to `used`, as before. The part order is unchanged. The memo order is a sorted map, as before.
- What it left: `snapshot()` still copied every row as text (path, clock text, about 300 bytes per row), and that copy lived until the tables were built. This stage mends that.

### The way of one save (read; estimates for 1,400,000 rows, path 100 bytes)
Trigger: `🏃️daemon/🦀️.rs:642` `save_state_in_background`, at most every 60 s (`persist_gap`), also `:288` and `:688` at the end, and `save_state` in refresh and proof.

| Step | Place | Alive at the same time, before | After |
|---|---|---|---|
| copy | `⚙️engine/💽️persist` `snapshot` | maps + rows as text (0.42 GB) + set of unshared paths | maps + tables (0.35 GB); proof computed from borrowed paths |
| tables | `💽️engine-persist` `write` | rows as text + tables (0.43 GB) | digest and case folds added in place (`settle`) |
| bytes | `📇️book/📥️load` `checkpoint_of` | rows + tables + a copy of all columns and pages + the byte parts (0.35 GB) | each column freed once its bytes exist, pages moved |
| file | `💾️state/📸️checkpoint` | no further whole buffer: parts are written one by one | unchanged |
| **Peak above the resident state** | | **about 1.2 GB** | **about 0.35 to 0.45 GB** |

The upper figure is for a large queue: the manifest table of the save is sized by the highest queued id (up to 77 MB).

### What changed
- `📇️book/🗂️table`: `write` is split into `place` (columns) and the digest. New `reckon` (digest of all rows) and `room` (one allocation of the columns; the table length grows as before, so the file is the same).
- `📇️book/📥️load`: `place_file` and `settle` beside `store_entry`.
- `💽️engine-persist`: `Rows::of` builds the tables from the maps. `Snapshot` carries `rows` in place of `files`, `queue`, `uncounted`. A row the tables refuse is still reported by `write`, so the daemon's retry stays as it was.
- `⚙️engine/💽️persist`: passes the maps by reference.
- From `save-lean-stage`: the consuming `checkpoint_of` and its book test.

### Tests (`💽️engine-persist/🧪️tests`, not run)
- `a_save_from_the_maps_writes_the_bytes_of_the_row_by_row_way`: whole-file equality for a mixed state (6,000 rows, links, deletions, case twins, non-ASCII paths and origins, dropped and unshared waiting heads) and for the empty state. The old way is `store_entry` per row with B's proof rule.
- `the_saved_proof_counts_each_live_shared_path_once_and_the_rows_come_back`.
- `a_save_holds_the_compact_tables_once_and_no_copy_of_the_rows_as_text`: 100,000 rows, counting allocator per thread, bound 16 MiB + 450 bytes per row. Estimated rise: new about 40 MB, bound 61 MB, B about 110 MB.
- `📇️book/🧪️tests`: the existing oracle test checks the new `checkpoint_of` part by part against the checkpoint fixture of the third-party oracle.
- On B the new tests do not compile (new interface), so they "fail" there only in that weak sense. A behaviour test through `Replica` would have to go into `⚙️engine/🧪️tests`, which was not in my folders.

### Doubts
1. Not compiled. The places with most risk: closure and reference types in `Rows::of` (`💽️engine-persist/🦀️.rs`), the block that holds `rules` in `⚙️engine/💽️persist/🦀️.rs`, the test file.
2. **Loop thread time.** `snapshot()` now interns every path (hash, fold, page copy) on the loop thread; before it cloned them. The digest and folds stay on the save thread. I guess some tenths of a second more for 1.4 million rows. Not measured. Please run the ignored test `turn_cost_table_of_a_retired_replica_with_a_large_tree` (`⚙️engine/🧪️tests/🦀️.rs:3814`) before and after.
3. The bound of the memory test comes from estimates. If it fails, read the number in the message before changing anything.
4. Found in B, kept on purpose for equal bytes: a waiting head that is only `dropped`, unshared and not a live file row is counted in the saved proof, while the load does not count it. The next load would then start a proof that was not needed.
5. **Live differs from B** in `⚙️engine/💽️persist/🦀️.rs`: live has no `WRITER_MEMO`. The stage is on B's text, so it needs the first build to land first.
6. The memory the allocator keeps after a save is not measured. Fewer small blocks should help.

TypeScript twin: `checkpointOf` in `📇️book/🟦️.ts`. Format and fixtures unchanged, so not touched.
