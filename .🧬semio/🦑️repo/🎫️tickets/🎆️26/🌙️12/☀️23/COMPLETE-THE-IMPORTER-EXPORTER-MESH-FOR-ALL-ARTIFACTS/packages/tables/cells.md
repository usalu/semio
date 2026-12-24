# 📊️ tables — cells

State 2026-12-23 22:40. (updated 2026-12-24) First proven cells: vcs csv, tsv, xlsx and zip, import and export. Everything else is written and untested. Per-plugin detail and resume commands: `cells-program.md`, `cells-forms.md`, `cells-vcs.md`, `cells-curation.md`.

| Artifact | csv I/E | tsv I/E | xlsx I/E | json I/E | txt I/E | zip I/E | n/a |
|---|---|---|---|---|---|---|---|
| program | written | written | written | written | written | written | none |
| forms | written | written | written | written | not a target | written | none |
| vcs | **done** | **done** | **done** | round trip passed, no third-party check | round trip passed, no third-party check | **done** | none |
| curation | written | written | written | written | written | written | none |

`done` = round trip and third-party check passed (run `20261224T001535522Z-53853-tdmuwu`: `csv`, `calamine` and `zip` crates); that the editor reaches it is read from source only, because the editor laws have not run.
`written` = declared and mounted per `mesh-matrix.py` (curation: per its own report), uncompiled and untested.

## To finish
1. Coordinator refreshes `Cargo.lock` for the workspaces: forms, curation, vcs, program, architect `🏭️bridge`, stdio `📕️xlsx`.
2. Build and test per plugin (commands in the per-plugin files), fix compile errors.
3. Shared helper test: `semio-s-artifact-stdio-xlsx-base-snapshot-model` `--lib text_sheets` (queued once, never got capacity; not run).
4. Coordinator runs the mesh check.

## Shared changes made by this package
- stdio xlsx base `schema::construction`: `XlsxTextSheet`, `text_sheets`, `build_text_xlsx` with fixture and test; `serde_json` dev-dependency in `xlsx-base-snapshot-model`.
- Claims still held by subagents: `tables-program`, `tables-forms`, `tables-curation`.
- Reported, not verified: `repo fleet` waits on a macOS network-volume consent prompt on this Mac.

## 2026-12-24, fleet results and unmounted files

- vcs, run `20261224T001535522Z-53853-tdmuwu`: 37/38 passed. All table tests passed (round trips, `csv` and `calamine` readers, header mapping). Editor laws not run. Failing: viewer `a_document_without_checkpoints_still_paints_its_own_row` (UI arena not registered in the test; not table code). Fixed the imports of `⚙️operations/🧪️tests`.
- After that run: g1-m17's semio hubs mounted in vcs (new stdio semio dependencies, lock refresh needed) and program (`routes`, plus tsv/xlsx/zip importers; composer registry removed as g1-m17 did); forms txt leaves mounted; vcs kinds functions restored. None of this is compiled yet.
- program, run of 00:28Z: stopped in `semio-plugin-instance-members` (framework, `ArtifactDownloadOutput.report`). Resubmitted.
- forms, curation: not compiled.
- `orphans.py` leftovers, both old and not import/export leaves: forms `🎚️config/🚪️io/🦀️.rs` (stub of 12-17), curation `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/💰️backing/🦀️.rs`.
- 01:38Z: curation and forms fleet runs blocked: content store HTTP 507 (store partition at its hard reserve). Asked the coordinator. Curation command: `fleet-when-fresh.sh --on any --seconds=900 --language=en test-file <curation>/🚪️io/📊️tables/🧪️tests/🔬️unit/🦀️.rs` (dry run resolves `semio-s-artifact-sourcing-curation-domain --lib`).

## Open state at the pause (2026-12-24, about 04:10)

The fleet helper reports this session as paused to save the weekly usage limit (`packages/paused-sessions.txt`). Nothing more is submitted until the coordinator says so.

- Proven: vcs csv, tsv, xlsx, zip (codec level). vcs json and txt lack a third-party check.
- Not run: curation table tests, forms tests, program tests, vcs editor laws, vcs rebuild after the hub mounts, stdio xlsx `text_sheets` test.
- Next, in order: curation (`fleet-when-fresh.sh --on any --seconds=900 --language=en test-file <curation>/🚪️io/📊️tables/🧪️tests/🔬️unit/🦀️.rs`), then forms, then program.
- Claims not released: the curation, vcs, forms and program artifact folders (this session and its `tables-*` subagents).
