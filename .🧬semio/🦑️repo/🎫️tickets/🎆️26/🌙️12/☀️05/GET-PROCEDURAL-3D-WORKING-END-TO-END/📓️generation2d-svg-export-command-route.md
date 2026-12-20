# Generation2D SVG export through the retained command route

## Decision

The SVG file export of the 2D procedural editor rides the same retained command route that Generation3D uses for STL. No field was added to the framework's `ArtifactMediaExportJobRequest`, and the `exportMediaFile` media-port route (the `drawing:svg` port, `SvgFileFactory`, `build_media_export_job`) is gone for good.

| Concern | Generation3D (STL) | Generation2D (SVG) |
| --- | --- | --- |
| Command row | `Generation3dCommand::ExportDocument` | `Generation2dCommand::ExportDocument` (appended last, ordinal 26) |
| Payload module | `🎮️commands/📤️export-document` | `🎮️commands/📤️export-document` in the commands crate |
| Work | `Generation3dDocumentIoWork` | `Generation2dDocumentIoWork` in `✏️editor/📤️svg-file/🦀️.rs` |
| Evaluation lease | `📤️stl-export/📥️source` | `📤️svg-file/📥️source` (command inputs plus the mounted `Generation2dInstanceOperationOwner`) |
| Continuation | `📤️stl-export/🧵️work` (`StlWork`) | `📤️svg-file/🧵️work` (`SvgWork`) |
| Tool row | `GENERATION3D_DOCUMENT_IO_TOOL_IDS` | `GENERATION2D_DOCUMENT_IO_TOOL_IDS`, also a member of `GENERATION2D_BOUNDED_TOOL_IDS` |
| Publication lane | `HostOnly` | `HostOnly` |
| Result | `Emit::effect(Effect::DownloadMediaExport)` | the same effect, text SVG, no encoding |

## Custody

The work owns the source lease (an alias of the settled `EvalChannels`), the output selector, the framed rectangle, the pinned `RetainedSvgWriter` and the single output page. Every turn that touches the live evaluation goes through `with_document_evaluation`, which revalidates the committed snapshot authority (`snapshot_read` source binding, store generation, canonical revision, context revision) and the owner's `export_proof` under the instance owner lock, exactly as `StlEvaluationLease` does. The published lease, writer and page retire through the work's paid close (`begin_close`, `close_step`, `next_close_*`), so cancellation and refusal release everything.

Refusals are typed faults with code `generation2d.io.export`: evaluation failed, no drawing, unsupported geometry or style, page limit exceeded, unsupported format. A `format` other than `svg` is refused with `generation2d-export-format-unsupported`.

## Moved and removed

- `svg-publication` crate: `🧾️job` (request-based job and program trait) removed; `📄️pages` rewritten without any request or completion types and now owns one 8 KiB page with paid birth, writer emission, whole-page transfer to a `String` and paid close.
- Editor: `🏭️factory` and `🧵️program` removed, `🧵️work` added.
- `GENERATION2D_IO_EXPORT` added to the model crate.

## Surfaces

- Manifest: `shell_command("exportDocument", "Export Drawing as SVG" / "Zeichnung als SVG exportieren", "transfer")`, required `format` select defaulting to `svg`, `mod+shift+e`, description in both languages, interactive job `Migrated`.
- Wire: `command_from_action("exportDocument")`, tool producer branch in `build_tool_job`.
- Fixtures: `📤️svg-file/🧪️tests/🔣️.json` and its schema `🧬️.json` describe the command, format row, chord and lane.

## Results

- Non-test builds: `cargo check -p semio-s-artifact-procedural-2d-editor -p semio-s-artifact-procedural-2d-svg-publication -p semio-s-artifact-procedural-2d-model --offline` prints Finished with no errors.
- Hub wasm (`wasm32-wasip2`, `-j3 --offline`): the procedural package and the four procedural apps (2d/3d editor, 2d/3d viewer) all print Finished.
- Budgets: editor crate 17 files / 236,107 bytes; svg-publication crate 6 files / 38,442 bytes (limits 32 files / 262,144 bytes).
- Test targets do not compile in this worktree for reasons unrelated to this change: `semio-s-artifact-procedural-2d-testkit` fails on the unresolved `semio_framework_job::OriginalJobFixtureCaller` and `semio_plugin::artifact_app_laws`, which blocks `--workspace` and `--all-targets`; the editor-config, io-text, io-binary, mutations and editor test targets fail on framework drift (`diff`, `DslValue`, `SnapshotReadRegistryHandle`, `admit_shared_retirement`, private `PreviewEvalRunLink` fields). No error mentions the svg-file module or `export_document`. The one error this change caused (`export_document` unresolved in the command-surface laws) is fixed.
- Obsolete: the composition test `generation2d-mounted-svg` still drives the removed `exportMediaFile` / `drawing:svg` route and needs a rewrite to dispatch `exportDocument`.
