# SQLite snapshot and mutation receiving (grid2d run 32992: 9 + 1 failures)

## Causes (read from the code)

A. Nine `sqlite_snapshot_*` failures had two independent causes, both left behind by new fields.
1. Hand-counted row width: `identity(doc,19)` while `FloatRow` strips the 4 IEEE companion columns (15 logical). Fixed by the grid2d session (19 -> 15) before this work; it also added the `restricted` rows to the Rust codec.
2. The two "native media field differs" failures and `assertion failed: interior` are NOT explained by 1. `WfcTile2dDsl` gained `symmetry` before `media`, so `media` moved from record field 3 to 4, while `admit_record` in `io/text/snapshot/native` still read `tile.get(3)`. Decode was refused before the masked stage was reached, so `interior` stayed false. Fixed: `get(4)`. 2d and 3d read field 3, which is correct there; grid3d's native admission matches its own field order; bitmap has no such admission.

B. `every_mutation_round_trips_...`: not a quote/grant shortfall in copy, capacity, release or depth. The nested receiving of `CreateTile.tile` (a `NativeReceive` record, not a `DslRecord`) settles `NATIVE_SCHEMA_METADATA_ITEMS` = 3 items in one turn and declares that through `step_item_demand`. Production hydration grants the declared items; the test driver `receive_to_completion` used a fixed quantum of 1 item and ignored the demand. The production quote is right, the driver was wrong. Fixed in the driver. This is independent of the `artifact_persisted_binary_operation!` fix in the store's operation wire: the failing test receives through `OpBinaryReceiving`, not through that path. Whether the paid close after receiving is also satisfied with a 1-item quantum is not proven until the run.

## Row width: derived from the declaration now

The TypeScript `validateSqliteDatabaseSchema` already refuses rows whose width differs from the declared table; Rust did not, so every codec re-counted by hand. Rust now refuses it in the schema check (both variants), and the `n` arguments are gone from all five codecs and the shared bitmap module. All existing hand counts were correct at the time of removal (checked against the SQL with sqlite3).

## Other artifacts

- grid3d TS oracle failed (4/5): the fixture `fixtures/semantic` had gained 2 restriction rows (23 rows, 1194 bytes) but the test still pinned 21/1068. Test pins updated (the same test measures 23/1194 independently from the database) plus a pin for the restriction table.
- Restrictions are present in the SQLite declaration and codec of bitmap, 2d, grid2d, 3d and grid3d.

## Follow-up: the two open points (fixed, Rust not compiled)

- Native decode admission now counts restriction tile ids against `max_rows`: grid2d `restricted[].tileIds`, 2d slot `allowedTileIds`, 3d slot `restrictedTileIds`. The grid2d and 2d encode-side `rows()` count them too (3d already did). New at-limit/over-limit case per artifact, parameters in the fixture (`restrictionRowLimit`: 64 ids, 66 rows), Rust test plus TypeScript oracle with an independent `bun:sqlite` row count.
- grid3d: the snapshot schema requires `tileIds` minItems 1, so a restricted cell with no tiles is refused when writing SQLite rows ("Cell x:y:z needs at least one allowed tile.") in the Rust codec, the native writer and the TypeScript codec. One Rust and one TypeScript test.
- Other artifacts: grid2d keeps an empty set (restriction row plus child rows), so nothing vanishes; in 2d and 3d an empty list means every tile; bitmap has no tile sets.
- TypeScript oracles (`repo test-file`): 2d 8/0, grid2d 5/0, 3d 4/0, grid3d 6/0.

## Changed files

- framework sqlite-snapshot: `🏛️model/🦀️.rs`, `🔁️transfer/🦀️.rs`, `🧪️tests/🔬️unit/🦀️.rs`
- framework `🗣️dsl/🫴️receiving/🦀️.rs`
- grid2d `io/text/snapshot/native/🦀️.rs`
- `io/sqlite/snapshot/🦀️.rs` of bitmap, 2d, grid2d, 3d, grid3d; `🪶️sqlite/🎨️bitmap/🦀️.rs`
- grid3d `io/sqlite/snapshot/🧪️tests/🟦️.ts`

## Test results

- TypeScript oracles (before the Rust run): 2d 7/0, grid2d 4/0, bitmap 9/0, 3d 3/0, grid3d 4/1 then 5/0 after the fix. The shared bitmap `🪶️sqlite` TS test was passed as a path but not listed in the runner output, so it is not counted.
- Cargo: NOT RUN. My own queued run was ended before it compiled anything, at the coordinator's request. The results are to come from grid2d's `cargo test --workspace` run (run directory `.cache/f/runs/20261222T211221682Z-94623-2qujqk`), which was still waiting for memory when this was written. It covers the grid2d SQLite and op-form tests only. Nothing compiles or tests the 2d, 3d, grid3d and bitmap codec edits or the framework sqlite-snapshot unit test.
