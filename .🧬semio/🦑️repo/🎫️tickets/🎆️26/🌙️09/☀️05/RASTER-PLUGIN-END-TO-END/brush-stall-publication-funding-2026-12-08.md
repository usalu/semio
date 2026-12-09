# Brush Stall Publication Funding (2026-12-08)

## Symptom

`mounted_example_switch_replaces_a_document_edited_by_a_stroke` (raster mounted tests) never finished. Each publication turn ended with "cannot fund one receiving step" and about 2M retained-clone items were copied overall.

## Root cause

It was a throughput problem, not a funding deadlock.

- The mounted interactive policy grants 64 phase items per turn. A receiving step needs more than `original_receiving_scope_headroom().0` (10), so a fresh turn always funds one step. The "cannot fund one receiving step" line is only the exit reason of the last unit of a turn that had already spent about 57 of its 64 items.
- The real cost was the sealer hashing the roughly 1 MiB `rgba8` field through `ArtifactCanonicalJsonTreeCursor`. That cursor quoted one retained-clone item per array element (one byte), so a stroke cost about one item per pixel byte and each turn advanced only 3 to 7 bytes.
- Refuted along the way: the 256-unit apply budget in store preparation (run 53, identical counts), the durable planner's 1-byte buffer (run 56, identical counts, not on this path), the retained clone of `Vec<u8>` (already bulk, 1024 items per 64 KiB page).

## Fix

1. Progress guarantee: the interactive policy grants more phase items (64) than the receiving scope headroom (10). Covered by the unit test `a_fresh_interactive_turn_funds_a_receiving_step_and_a_short_tail_is_handed_back` in the mounted-run-and-pump module.
2. Performance (octet agent, outside this ticket's edits): the tree cursor now passes octets as bulk base64 runs (a 1 MiB octet costs fewer than 4096 copied items) and the seal digest matches the independent reference.
3. Sealer window chaining (this ticket): `ArtifactStoreCanonicalSource` no longer holds a stored window. It derives the hash window from the grant at each step through `next_work_demand_for(grant, wide)` and `advance_for(effect, wide)`. The sealer quotes the wide window first and falls back to the narrow one when the wide quote is not funded, so a funded turn spends exactly what it quoted.
4. Durable planner: `DurableCanonicalOutputV1::advance` writes in multi-byte chunks (`ARTIFACT_CANONICAL_JSON_BULK_BYTES = 4096`) and the bulk u8-array path of the canonical JSON cursor uses that limit. This is not on the raster publication path.
5. Debug output removed: the `#[cfg(test)] eprintln!` lines in raster `borrowed.rs`, the store-preparation trace helper and every `[stallprobe]` and `[TRACE]` line.

The operation-wire hex path (`operation-wire` per-byte hex encoding) was reviewed and not changed.

## Files

- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧵️canonical-edit/🧳️source/🦀️.rs` (window derived per step)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️canonical-edit/🦀️.rs` (sealer wide-to-narrow retry)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧵️canonical-edit/🦀️.rs` (bulk constant)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧵️planning/🦀️.rs` and its unit test
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump/🦀️.rs` (policy test)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧵️canonical-edit/🧳️source/🧪️tests/🦀️.rs` (`constructor_grant()` derived from the real constructor demand, new sealer chaining test)
- Raster `borrowed.rs` and store-preparation cleanup.

## Test results

| Run | Result |
|---|---|
| `mounted_example_switch_replaces_a_document_edited_by_a_stroke` (after the octet fix) | passed, 5.31 s |
| `-p semio-s-artifact-raster-raster-host --lib` | 27 passed, 0 failed |
| `-p semio-s-artifact-raster-raster-editor-mounted-tests --lib` (all) | 15 passed, 0 failed |
| `native_source_tests` (store tests bin-06) | not yet verified (see below) |
| Planner test `durable_canonical_planning_pays_a_mebibyte_octet_field_by_chunks_not_by_bytes` | not yet run |
| wasm32-wasip2 build | not yet run |

The three results above predate the final source refactor and are to be rerun.

## Open items

- The constructor demand of the sealer is now 8056 copy bytes (Edit 392, source 16, sealer 7648) against the old fixture grant of 4096, so the fixture grant is derived from `constructor_copy_byte_demand()` rather than a constant.
- Two existing `native_source_tests` (`canonical_store_native_sealer_mounts_original_sources_and_keeps_prepared_and_frame_closure_separate`, `canonical_store_original_native_source_preserves_semantic_paged_identity_hash_and_all_cancellation_frontiers`) failed with "retirement field requires its original producer invocation". The test file shows another change migrating them to the `fx` helper, whose effect carries no producer invocation. Not caused by this ticket; not confirmed at HEAD.
- The sealer's wide-to-narrow fallback is not covered by a unit test, because the fixture work recipient always admits.
