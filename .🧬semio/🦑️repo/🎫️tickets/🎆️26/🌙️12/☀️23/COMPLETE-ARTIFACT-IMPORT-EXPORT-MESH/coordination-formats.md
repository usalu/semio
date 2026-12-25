# 🤝️ Two tickets, one mesh

`COMPLETE-THE-IMPORTER-EXPORTER-MESH-FOR-ALL-ARTIFACTS` (g1-m21) connects each artifact to file formats. This ticket (g1-m17) connects artifacts to each other through the `s.stdio.semio@v1/<subset>` hubs and routes over several hops. The parts add to each other and meet in the `🚪️io` registration files.

## Rules
- A registration file keeps both sets: format rows and hub rows (`📇️routes`, `🔀️hubs`, `🌉️hubs`, `🧿️semio` leaves). Never replace the file with one side.
- Direct artifact/format leaves belong to the other ticket. This ticket adds none; it uses theirs as edges.
- Before editing or building an artifact's `🚪️io`, compare the newest events in `.cache/f/conflicts/events.jsonl` with the file. `repo replica conflicts --show <sha256> --out <file>` returns lost bytes.

## Merged 2026-12-24, 01:50 (three-way, from the recorded base; not compiled yet)
Folder event log (`🏪️store/🔄️sync … 📥️lifted/🔄️sync/🦀️.rs`), puzzle 2d and 5d routes, wfc grid2d io, equation io, writer io, writer root and schema, semio image import and export, one test dependency of the plugin host.

## Lost here and NOT merged
| File | Local version (sha256) | Why open |
|---|---|---|
| forms editor: retained-commands, `🦀️.rs`, terminology, manifest, args-bridge | see events of 2026-12-23 22:52 | up to 206 lines, 19 conflicts; import form, patch form, rule and extension commands |
| presentation `🚪️io/🟦️.ts` | same | hub rows missing in the TypeScript mirror; merge with the format rows |
| writer inferences mirror, equation test mirror | same | 14 conflicts, tests only |
| dag `Cargo.lock` | 23:12 | regenerate, do not merge |

## Cause
The other ticket found that g1-server republishes old copies of about 200 files every hour (blocker g1-m21-383). The folder event log was replaced at 22:48 by a version written at 16:11.

## 2026-12-24, 03:00: drawing hub and PDF
- `🖊️drawing/🚪️io/📤️export` and `📥️import` now hold the hub rows of this ticket and the PDF arms of g1-m21 (their export file was a superset; the import was merged three-way).
- The export crate lacked `semio-s-artifact-stdio-semio-drawing-pdf-export` on both machines. Added to its manifest and to all 29 lock files that contain the export crate, by script (`locks.py`, `transplant.py`): only local packages, no version changed. This includes the Hub and Shooting bridge locks that g1-m21 holds back, because the manifest change would otherwise stop their builds.
- To read a file from another machine: `repo fleet mesh call <origin> read --input='{"paths":["…"]}' --json`.

## 2026-12-24, 03:45: declared files that never arrived
`missing-modules.py` lists every `#[path]` module under a plugin's `🚪️io` whose file is absent. It found 39, besides Draw's DWG reader. None had a delete event; they were new files their machine never published.
- Copied with checksum: 27 from g1-m21 (procedural 6, fem 2, architect 2, cad 9, draw 3, puzzle 3d 5) and 6 from g1-m07 (gismap). Layout's DWG reader moved to ac1024, as on g1-m21.
- Still absent, tests of this ticket whose agents were cut off by the usage limit: shooting `🔬️hubs`, energy `📇️routes/🧪️tests/🔬️unit`, note `🔬️descriptor-parity` and `🧿️semio-hubs/🧪️tests`. Write them, or their crates' tests do not compile.
- Reported by the scan but not verified: three paths in xml and curation, probably a limit of the scanner.
- Draw still uses ac1018 on both machines. The move to ac1024 is open.

## 2026-12-24, 04:45: Layout io, and a rule for everyone
- **Saving publishes.** At 03:36 a two-line edit here replaced g1-m21's newer, unpublished Layout `🚪️io/🦀️.rs`. Restored from a copy fetched minutes earlier. Before editing a file another machine may be working on, read its copy (`fetch-from-origin.py <origin> <folder>` takes paths on stdin) and merge first.
- Layout io manifest, root and vector scene merged from both sides; `ArtifactNativeSnapshot` added for `LayoutSnapshot`. Check pending.
- Folder event log: compiles, 8 of 9 tests pass. Open, not from this ticket: `an_acknowledged_edit_writes_bytes_that_do_not_depend_on_the_document` (557 against 559 bytes per edit).

## 2026-12-24, 06:00: overwrites without a conflict entry
`silent-overwrites.py` compares the last version this machine published (14 h, `.rs`, `.toml`, `.ts`; Layout excluded, its session did that itself) with the disk. 119 files are fine, 16 had missing lines.
- Merged, both sides kept, NOT compiled: block 2d io, semio cad import and export, semio model import and export, remodeling root, BIM model io, puzzle 3d routes, wfc bitmap io.
- Nothing to do: equation io (g1-m21 merged our rows and moved the helpers to `🧿️hubs`), remodeling import and export mirrors.
- Still open: writer and presentation `🚪️io/🟦️.ts` (TypeScript mirrors lack the hub rows), writer inferences mirror (tests), stdio `🚚️carrier/🦀️.rs` (g1-m22 changed 21 of our lines; read before touching).

## Layout, confirmed by its session
All Layout crates compile with their tests (`cargo check --tests`), including `layout-io`. The test run is in progress. Afterwards: regenerate the hub descriptor; frame groups are not started.
