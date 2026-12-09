# VDI 3805 editor: six failing tests (2026-12-06)

Package `semio-s-artifact-norm-vdi3805-editor`, last log: 29 passed, 6 failed. Reference: EN 1990 (all green), EN 1992.

## Root causes

| Failing law test | Cause in the VDI 3805 sources |
| --- | --- |
| `kind 'geometry': no kind inserts into 'geometry'` (4 tests: secondary-click menu, grips, duplicate/copy/paste, touch actions) | The insert palette is `ENTITY_KINDS`, which listed `geometry`. Geometry is an id-keyed map (`RetainedOrderedMap`), not a list of id rows, and has no `insertItem` rule. The shared laws walk every palette collection as a row list. |
| `the scaled document has 4 entities, the bench needs 200` | The shared scaler clones only top-level arrays of id rows. VDI products sit under `catalog.products` and geometry is a map, so nothing grew. |
| `kind 'product': undoing the one batch restores the document` | `index` (`CatalogIndex`) was stored derived state. Raw tree edits (duplicate/paste) leave it stale, while every product diff rebuilds it, so undo can never equal the raw before-state. Derived data must not be persisted. |

## Changes

1. Palette: `EntityKindSpec.palette` flag (product true, geometry false); `insert_specs` filters on it. Geometry is created by `add-geometry`.
2. Bench: `scaled_valve_dataset(n)` in the reference fixture; the editor bench seed is `scaled_valve_dataset(220)`.
3. Stored `index` removed (approved by the coordinator):
   - snapshot and artifact structs lose the field; `Vdi3805Snapshot::index()` computes it on demand; `CatalogIndex` and `CatalogIndexEntry` become plain derived view types;
   - `Vdi3805Diff::apply` no longer rebuilds it;
   - the catalogue checks `vdi3805.1.index*` (dangling entries, sheet, DN, tags) are removed, as there is no stored index to be inconsistent;
   - sqlite: tables `vdi3805_index_entry` and `vdi3805_index_tag` dropped (30 tables), native field positions shifted (geometry 4, curves 5, limits 6), TS and Rust codecs and tests updated;
   - JSON schemas, TS/GraphQL/proto twins edited (the VDI dialect has projection `off`, so twins are hand maintained);
   - 46 JSON fixtures and 23 `.dsl.semio` assets lose the top-level `index`; no compatibility reading.

## Verification log

- Pinned bun on the stage overlay: sqlite snapshot TS test 112/112 pass (first run 2 fails, fixed: contract numbers rows 57, valueBytes 2794, schemaBytes 10309, table limits 30/29); the demo, nonconforming and demo-session example TS tests pass.
- TS twin reader `parseVdi3805Snapshot` accepts all 46 staged snapshot fixtures (0 rejected).
- Twin generation is off for VDI 3805 (`🧬️twin-dialect` projection `off`), so the TS, GraphQL and proto twins were edited by hand and checked by the two points above.
- Schema catalog: regenerating in the stage was refused on purpose, because the stage overlay lags the live tree (other agents' Raster scopes would be dropped). Run `schema generate` and `schema docs` on the live tree right after the landing.
- Rust: `repo stage cargo ... check --tests` over 16 VDI 3805 crates is NOT yet run: the host warden kills every managed command (exit 137) and the sealed front door does not start. Waiting for the warden fix; then check, land, editor test.

## Status at hand-off

- Live tree: palette flag and `scaled_valve_dataset(220)` bench seed (not compiled).
- Staged, NOT landed: the stored-`index` removal, in `🗑️generated/vdi3805-fix/stage` (96+ files, plus the field-meta rows). Kept on purpose, because it is the unlanded work product; `repo land check <stage>` then `repo land <stage>`.
- Staged `repo stage cargo ... check --tests` (16 VDI 3805 crates, `pkgs.txt`) never produced a compiler verdict: first the warden killed it (137), then the edit-health gate refused it because of other agents' broken edits, then I stopped on the coordinator's instruction. The Rust side and all 35 editor tests are therefore unverified.
- Open steps: cargo check and fix errors, land, `schema generate` and `schema docs` on the live tree, editor test run.
- The coordinator closes the ticket; I did not call any ticket tool.

## After HOLD-HEAVY was lifted

- `repo stage cargo ... check --tests`: internal error "Original Repo build caller required" after 374 s (no compiler verdict).
- `repo land check <stage>`: typecheck gate passed (791 s); the Rust gate was killed with exit 137 in three attempts while swap sat at 6.6 of 7.2 GB. Nothing was landed; the stage is intact in `🗑️generated/vdi3805-fix/stage`.
- Next when swap recovers: `repo land check <stage>`, then `repo land <stage>`, then `schema generate` and `schema docs` on the live tree, then the editor test run.

## Retry with SEMIO_OFFLOAD=distribute

`repo land check` (offload distribute) was again killed with exit 137 during the Rust gate; the log shows the host below the disk hard watermark (about 15.9 GiB free, 17.5 GiB required) with the reclaim waiting. The pipeline stopped at the check, so nothing was landed, no catalogue was regenerated and the editor tests did not run. The stage is intact. Run again when disk and swap have recovered: `repo land check`, `repo land`, `schema generate`, `schema docs`, then the editor test.

## Retry after disk reclaim (24 GiB free)

`repo land check` with `SEMIO_OFFLOAD=distribute` fanned the Rust gate into 3 groups of 10 crates; no fleet worker took any group (queue-timeout: connect), each fell back to local `repo cargo` waiting for a capacity grant, and the whole command was killed with exit 137 after about 75 s of waiting. Nothing landed. Open: fleet workers reachable (or a local grant), then `repo land check`, `repo land`, `schema generate`, `schema docs`, editor test.
