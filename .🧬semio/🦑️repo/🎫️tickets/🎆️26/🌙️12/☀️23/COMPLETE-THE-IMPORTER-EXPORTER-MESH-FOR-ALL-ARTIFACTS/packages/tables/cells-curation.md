# curation: table import/export cells

Status (2026-12-23 22:45): written, mounted and declared (`mesh-matrix.py`: `curation: complete`, which checks source text only); ; **nothing is compiled or tested**. The curation `Cargo.lock` (16:53) is not yet refreshed for the new dependencies (csv, tsv, xlsx, calamine), so no build was queued.

Claim: agent `tables-curation` on `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/`.

## Cells (all: code written, unverified)
| Format | Import | Export | Test meant to prove it |
|---|---|---|---|
| csv | written | written | `io::tables::tests` (round trip, fixture text, `csv` crate both directions) |
| tsv | written | written | same (round trip, `csv` crate with tab) |
| xlsx | written | written | same (round trip, `calamine`) |
| json, txt, zip | editor command added (merge by id) | editor command added | existing leaf tests; editor import is only tested with csv |

No n/a cells.

## Decisions
- `curated` table (objectId, count, name, moduleId, typology, availability): csv, tsv, xlsx sheet 1. xlsx sheet 2 `stock`.
- Import merges `count` by `objectId`; 0 removes; unnamed curated kinds stay; over-availability is clamped; skipped rows, duplicates and edits to read-only columns are reported by row.
- A row cannot add or change a stock kind (no stock mutation; a kind needs geometry).
- csv/tsv report the left-out stock; tables report mesh geometry.
- Editor: `exportCurationFile`, `openCurationFile`, `importCurationFile` on their own job factory; one import is one `Emit`.

## Where
- Tables: `🚪️io/📊️tables/🦀️.rs`; fixture and tests under `🚪️io/📊️tables/🧪️tests/`.
- Leaves: `🚪️io/{📥️import/🧩️deserializers,📤️export/🧵️serializers}/🗿️artifacts/{📊️csv,📑️tsv,📕️xlsx}/`; `🚪️io/🔀️exchange/🦀️.rs`.
- Editor: `✏️editor/🎮️commands/📤️files/` (with tests), retained-commands, sourcing-app, manifest.

## Still to do (after the lock refresh)
1. Build and test: `repo capacity run --memory=1500 -- repo cargo --store=shared --configuration=prototype -- test --manifest-path <curation Cargo.toml> -p semio-s-artifact-sourcing-curation-domain --lib` (table tests).
2. Editor test crate: `... -p semio-s-artifact-sourcing-curation-editor-tests --test editor_commands` (one-undo import: not yet verified that publication accepts several mutations in one `Emit`) and `--test editor_actions` (counts updated to 17 commands, 18 routes).

The mesh check is the coordinator's; my two earlier `repo test-file` runs of it give no result (the first output was filtered to nothing, the second was stopped).
Queue builds in the background (local queue exceeds the 10 minute foreground limit), or submit one `fleet-when-fresh.sh ... cargo check <curation workspace>` once replicated.
