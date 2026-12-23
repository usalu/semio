# wfc-fem: common brief for the implementation subagents

Read first: `CLAUDE.md`, `../brief.md`, `../../plan.md`.

## Shape (same for every artifact)
- Pure conversion in `🚪️io`: one leaf per format under `📥️import/🧩️deserializers/🗿️artifacts/<fmt>/…` / `📤️export/🧵️serializers/🗿️artifacts/<fmt>/…` plus `🚪️io/🔀️exchange/🦀️.rs` (`EXPORT_FORMATS`, `IMPORT_EXTENSIONS`, `export_file(snapshot, format)`, `import_file(name, bytes)`), register every leaf in `io()` entries, list kinds in `import_stdio_kinds`/`export_stdio_kinds` AND wherever the artifact root declares them (`ArtifactKindSpec`), package manifests (Cargo deps).
- Reference: `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io` (`🔀️exchange`) and editor `🎮️commands/📤️media`.
- Never reimplement a format. 2D: build a `SemioDrawingSnapshot`, then `encode_drawing`/`encode_drawing_pdf` (stdio semio drawing subset, `🚪️io/📤️export`). 3D: build a `SemioMeshSnapshot`, then `encode_mesh(.., SemioMeshFormat::{Gltf,Obj,Stl,Ply,Png})`. Raster: semio image subset bridges (`SemioImageFrom*/To*`). Tables: stdio csv / xlsx codecs. Import goes through `decode_drawing` / `decode_mesh` / stdio engines.
- Editor: commands `exportMedia` (answers `Effect::DownloadMediaExport`), and for import `loadMediaRequest` (`Effect::RequestFileOpen`) + `importMediaFile`; declared in the command enum / manifest so a user can pick them (toolbar/menu), labels in English and German, a diagnostic/notice for anything the format cannot hold (no silent drops). Import is an event-sourced edit (mutations) or the sanctioned `LoadDocument` effect, never a new CRUD path.
- Stdio crates belong to the sessions `io-stdio-docs` / `io-stdio-geometry`: do NOT edit them. Report a missing codec feature in your final report.

## Tests
Language-neutral fixture, round trip, and a third-party oracle that reads our export (or writes our import input). Use dev-dependencies already in the repo's lock files (e.g. gltf, tobj, stl_io, ply-rs, roxmltree/usvg, dxf, lopdf, image, csv, calamine — check what exists). Oracles are dev-only.

## Rules
- One shared worktree, others edit it now. `repo claim add <paths> --agent=wfc-fem-<yours>` before editing; never revert others' changes; no git commands that change anything; no commits.
- Build/test only `repo capacity run --memory=1500 -- repo cargo --store=shared --configuration=prototype -- test -p <crate> --lib`, one at a time. A queue is normal. Never call cargo directly. Run long commands in the background and wait.
- Temporary files only under `packages/wfc-fem/` of the ticket; delete tool outputs.
- Concise code, emoji docstrings, no comments inside definitions, no legacy.
- Write your rows to `packages/wfc-fem/cells-<yours>.md`: artifact × format × direction, state done / gap / n/a+reason, evidence (test name + command + result). Only mark done what you ran. Final report: short, done / open / failing / not run / shared issues.
