# 📊️ tables — cells

State 2026-12-23 22:40. **No cell is done**: code is written for all four artifacts, nothing is compiled or tested. Per-plugin detail and resume commands: `cells-program.md`, `cells-forms.md`, `cells-vcs.md`, `cells-curation.md`.

| Artifact | csv I/E | tsv I/E | xlsx I/E | json I/E | txt I/E | zip I/E | n/a |
|---|---|---|---|---|---|---|---|
| program | written | written | written | written | written | written | none |
| forms | written | written | written | written | not a target | written | none |
| vcs | written | written | written | written | written | written | none |
| curation | written | written | written | written | written | written | none |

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
