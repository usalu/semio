# Replica daemon memory: what is staged and what remains (2026-12-24)

Follows `worker-memory-cuts-2026-12-23.md`. All sizes are estimates from type layout; nothing was measured per structure or on a new binary.

## Staged: `~/.local/share/semio/replica-memory-stage`

| Change | Expected gain per daemon |
| --- | --- |
| Rows of deleted loose objects are dropped at load (step 1), Rust and TypeScript | ~350 MB steady, ~700 MB at a save |
| A save takes the proof first and frees each copied row while it builds the tables, so the copy is gone before the checkpoint parts are built | up to ~170 MB of the save peak; small freed strings may stay counted by the allocator |

Not verified: Rust compile and the three Rust tests in `💽️engine-persist/🧪️tests/🦀️.rs`.

The rows are dropped at load only. Delete rows that arrive while the daemon runs stay until the next start. Dropping them at run time would also forget the tombstone while a slower origin may still deliver the older put, and would need the open change sets excluded.

## Remaining

| Step | What | Why not in this stage |
| --- | --- | --- |
| 2 | Columnar tables as the live state instead of `files` and `manifest` (`⚙️engine/🦀️.rs`), checkpoint written from them | Engine-wide rewrite: every reader of the two maps changes, including the files the change-group stage holds. Own stage after it has landed. Largest gain (~500 MB steady, ~1500 MB at a save). |
| 3 | Journal index kept across rounds | `replica-history-index-stage` (other owner) |
| 4 | `twin_index` and `verdicts` keyed by path id (~200 MB) | Follows from step 2 |
| - | Freed blocks that stay counted (500-800 MB) | Needs a measurement on a running daemon: `footprint` before and after `malloc_zone_pressure_relief` (macOS) or `malloc_trim` (Linux), then a platform interface around it |

## Measurement still open

After the stage is in a released binary: on one Mac compare `footprint` and the row count of `state.ckp` before and after, 20 samples a minute apart (the daemon swings by 1.5 GB).

The 1.5 GB target per idle worker is not shown to be reached by this stage.

## `state.ckp.prev` (disk, about 270 MB per machine)

**Kept.** It is the only fallback when the newest checkpoint is corrupt or missing. Without it the state is rebuilt from the store, which loses the queue and the marks of kept local files. One recovery costs far more than the disk.

**Not compressed.** It is made by renaming the old checkpoint (no cost). Compressing 275 MB would run at every save (every 60 s or more); zlib level 1 gave 66 MB and took 27 s on this busy Mac.

**Bounded by the row drop.** Measured read-only on a copy of this Mac's `state.ckp` (275 MB, 1,332,998 rows): 739,836 rows (55 %) are deleted loose objects. Their fixed columns and paths are about 106 MB, so each checkpoint should be about 165 MB (estimate), about 220 MB less for the two files. The previous file shrinks at the second save after the new binary starts. Nothing is deleted by hand.

**Not changed:** `state.ckp.corrupt` is a third full copy that stays after one recovery until the next one. `tmp/` is already cleared at every start.
