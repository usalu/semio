# process3d-model source boundary breach (2026-12-15)

## Cause
`admitCargoSourceBoundariesV1` (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts) caps authored source per crate (maxFiles 32, maxBytes 262144, plus active lines). `semio-s-artifact-process-process3d-model` read 277813 bytes: its `snapshot/🦀️.rs` still `#[path]`-included machines-and-catalogs (99 KB), document-records (11 KB) and brep-converters (17 KB). The fleet's crates `process3d-records`, `-document-records` and `-snapshot-converters` already compile those same files, and the model already depended on them (uncommitted Cargo.toml, Dec 14 19:45), so the sources were counted and compiled twice.

## Split (aligned with the fleet, no new crate)
- `snapshot/🦀️.rs` in the model: the three `#[path]` modules became `use` of the existing crates (records::machines_and_catalogs, records::document_records, snapshot_converters::brep_converters). Re-exports unchanged.
- Lib closure now about 193 KB, 13 files (was over 277 KB).
- document-records working-tree file was a stale 11 KB copy (missing ChainBarFamily, StockMaterial, ProfileProcess, many ProcessMeasure variants, extern crate, DslField macro). Restored the 42 KB version from `.cache/f/lost/1796968037886-000232-g1-m06`; HEAD still holds the old one.
- No io-codec crate was created: the io sqlite/binary/text modules fit once the duplicates are gone.

## Files
- ✏️s/…/🧬️schema/📸️snapshot/🦀️.rs (edited)
- ✏️s/…/🧬️schema/📸️snapshot/📐️document-records/🦀️.rs (restored from lost)

## Verification
- `check -p semio-s-artifact-process-process3d-model`: records and document-records now compile; the run then stops in `semio-plugin-instance-app` (framework plugin-app-impl: `ActiveDocumentArchiveLoad::new_paged` called with 7 args, takes 5; `progress_mark` missing), someone else's in-progress edit.
- Re-check of the leaf crates was refused for memory (cargo needs 1664 MB, 0 MB free). Test `--no-run` and the admission re-check are pending; the dev loop shows the admission result.
