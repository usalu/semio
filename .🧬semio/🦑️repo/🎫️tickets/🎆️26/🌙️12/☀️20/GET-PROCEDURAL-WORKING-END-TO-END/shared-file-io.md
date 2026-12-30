# 📂️ Shared file in/out: 2D owns, 3D calls (proposal)

Basis: live tree plus stack A (all 118 patches apply `-F0` to a scratch copy). Read only; nothing compiled or run.

`A` = `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts`, `✳️` = `🏅️standards/🔖️1/🪆️subsets/✳️any`, `2D` = `A/🌀️generation2d/✳️`, `3D` = `A/🧊️generation3d/✳️`, `K` = `🧰️framework/🔨️modules/🎠️kernel`, `P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`.

## 1. Where it is today

**2D export** ("Export Drawing", patches 01, 09, 14c–e)
- Labels, format argument, `mod+shift+e`: `2D/✏️editor/🦀️.rs`; route: `🕹️play-app-editor`, `🧵️retained-commands`, `🎁️contributions-route`.
- Work: `2D/✏️editor/📤️svg-file/` (`🦀️.rs` emits `Effect::DownloadMediaExport` and `Notify`; `🧵️work`, `👣️steps`, `📥️source`).
- Format table (`ExportFormat`, `ExportedFile`, writers): `2D/🚪️io/📤️export/🗂️formats/🦀️.rs`. `bilingual_line`: `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/🚫️refusal/🦀️.rs`.

**2D import** (patch 17, on 16)
- Picker: `2D/✏️editor/🎮️commands/📂️import-drawing-request` (`Effect::RequestFileOpen`, `dataUrl`, `max_file_bytes: None`); verb: `📥️import-drawing`.
- Stepped work, progress en/de, cancel, staging bound: `2D/✏️editor/📥️drawing-import/🦀️.rs`; `import_maximum_bytes` in `🕹️play-app-editor`.
- Reader and graph leaves: `2D/🚪️io/📥️import/🖊️drawing/🦀️.rs`.

**Host doors (already generic)**: effects `K/🦀️.rs` (`DownloadMediaExport`, `RequestFileOpen`); bytes rule and `ImportStaging` `K/🎞️media-jobs/🦀️.rs`; staging call `P/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs`; browser picker `…/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts`.

**3D already has both, partly**
- `3D/✏️editor/🎮️commands/{📤️export-document,📂️import-document-request,📥️import-document}`, routes in `🎮️dispatch` and `🌊️flow-eval-and-document-io-routes`, retained writers `📤️stl-export`, `📤️obj-export`; tables `EXPORT_FORMATS`/`IMPORT_FORMATS` in `3D/🚪️io/🦀️.rs`.
- Viewer: `3D/👁️viewer/🎮️commands/📤️export-document`, declared in `👁️viewer/📜️viewer-manifest` ("Export Artifact").
- Gaps: the editor declares no label, format argument or keybinding (only a context-menu row and two inspector buttons); no STEP; no GLB (the glTF leaf emits `.gltf` only, on purpose); import **replaces the document** outside undo (`Effect::LoadDocument`); the limit is 64 KiB of transferred text and its refusal is English only, in bytes.

## 2. Generic or 2D-specific

| Generic (move) | Stays with the artifact |
|---|---|
| format row (id, mime, filename, en/de), select options | writers, readers, which formats |
| download effect plus notices; `bilingual_line` | evaluation lease, scene/geometry reads |
| open-request builder | request id, accept list, action name |
| one-request byte bound, size refusal | document-side bound (parts, edit bytes) |
| stepped-import `ArtifactCommandWork` (progress, cancel, notices, one emit) | graph leaves, preview owing |
| nothing of factory/proofs: `bounded_first_step_tool_proofs!` needs a literal `owner_file` | factory and proofs |

## 3. Where it goes

**Framework plugin SDK: `P/📂️file-transfer/🦀️.rs`, exported as `semio_plugin::file_transfer`**, with `🧬️schema/🔣️.json` and `🧫️fixtures` beside it (schema first; en/de rows and limits are the language-agnostic test, a TS/`ajv` check the third-party one). Reason: nothing in it names drawings or procedural, and many plugins emit these two effects. `A/../🫀️foundation` would be a procedural-only home for neutral code; a 3D→2D crate dependency is wrong. "2D owns" means the 2D lane writes and maintains this patch, although it lives in the framework.

```rust
pub struct FileFormat { pub id: &'static str, pub mime: &'static str, pub filename: &'static str, pub label: [&'static str; 2] }
pub fn format_options<'a>(rows: impl IntoIterator<Item = &'a FileFormat>) -> Vec<ActionArgOption>;

pub struct DownloadFile { pub data: String, pub encoding: Option<&'static str> }
pub fn download(format: &FileFormat, file: DownloadFile, notices: &[Notice]) -> Vec<Effect>;

pub fn open_request(request: u64, accept: &str, import_action: &str, args: Option<DslValue>) -> Effect; // one file, dataUrl

pub const ONE_REQUEST_IMPORT_BYTES: usize = COMMAND_MAXIMUM_BYTES - 65_536;
pub fn one_request_import_contract(decoded_items: usize, work_items: u64) -> ToolExecutionContract;
pub fn size_refusal(code: &'static str, offered: usize, limit: usize) -> Fault; // en+de, KiB, says why

pub trait SteppedImport { type Value;
    fn step(&mut self) -> Result<Option<(Self::Value, Vec<Notice>)>, Fault>;
    fn progress(&self) -> (usize, usize); }
pub trait FileImportRoute<A: ArtifactApp> { type Reader: SteppedImport;
    const TOOL_ID: &'static str; const PROGRESS: [&'static str; 5]; // {"en","de"} previews
    fn open(&self, command: &A::Command) -> Option<Self::Reader>;
    fn land(&mut self, value: <Self::Reader as SteppedImport>::Value, input: &ArtifactCommandInputs<'_, A>)
        -> Result<Emit<A::Mutation, A::ConfigMutation>, Fault>; }
pub struct FileImportWork<A, R> { /* implements ArtifactCommandWork<A> */ }
```

Signatures are a sketch: exact generics must follow `ArtifactCommandWork`. `bilingual_line` moves next to `notice_line` in `semio_framework_diagnostic::notice` (the plugin crate already depends on it) and the drawing crate's copy is deleted.

**Size limit.** Upload over the staging bound already answers `file-import.size` with `{offered}`/`{maximum}` KiB and the reason (patch 17). Keep `max_file_bytes: None`: the bounded browser path reports its own `import-size-limit`, which I did not see name a number. The document-side bound uses `size_refusal`. Both texts should add "until content references exist" (`content-reference.md`).

**Cancel/progress.** Upload: the shell's transfer task, per chunk. Read: cancel between steps. A synchronous importer is one step with no progress inside it.

## 4. What 3D does
1. Editor declarations: `shell_command("exportDocument", "Export Model"/"Modell exportieren")`, format argument from `format_options`, `mod+shift+e`; `shell_command("importDocumentRequest", "Import 3D File…"/"3D-Datei importieren…")`; `importDocument` hidden from the palette. Editor and viewer share one table, so viewer3d gets new formats too.
2. Both export commands end in `download(..)`; `📤️stl-export`/`📤️obj-export` stay as writers.
3. Picker uses `open_request`; `import_maximum_bytes("importDocument") = ONE_REQUEST_IMPORT_BYTES`.
4. `importDocument` becomes a `FileImportRoute`: add `InputNote` + `brep.io.importStep`/`Stl`/`Obj` (or mesh) nodes as Artifact mutations in **one edit**; drop the `LoadDocument` replacement. Keep the texture-target branch. Whole-document `json`/`txt` belong to "Import Document…", not to this command (decision to confirm).
5. Document-side bound: one edit holds 64 KiB today (`GENERATION3D_ARTIFACT_STORE_MAXIMUM_BYTES`), 2D's note says one store edit 196 608 B and splits scenes to fit evaluation requests (65 536 B). 3D needs the same split or an honest `size_refusal`; splitting STEP is not possible, so refuse.

**Not solved by sharing** (3D's own work): STEP export needs B-Rep from the brep component (`brep.io.exportStep`), a paged read like 2D's `readScene`, or delivery through an output widget; editor export only holds meshes. GLB needs a binary writer. Binary STL/GLB/DWG as note text is unchecked. The `dwg` row names `ac1024` but calls the `ac1018` serializer.

Order: (a) 2D lands A, then a new patch "file-transfer" that moves 2D onto the module; (b) 3D patches on top.

## 5. Still changing
| File | Patches | Other machine (`🗑️generated/replaced.log`) / mtime |
|---|---|---|
| `2D/…/📤️svg-file/🦀️.rs`, `🧵️work` | A: 01, 09, 14c–e | live 22 Dec |
| `📤️svg-file/👣️steps`, `📥️drawing-import`, import commands, `🚪️io/📥️import/🖊️drawing` | A: 09, 17 (new files) | not live yet |
| `📥️drawing-import` tests, `🖊️drawing` reader | B: 18 | — |
| `2D/✏️editor/{🦀️,🕹️play-app-editor,🧵️retained-commands}` | A: 16, 17 and earlier; `99-remove-readtext` (in neither list) | — |
| `🗂️formats`, `🚫️refusal` | A: 01 | refusal live 22 Dec |
| `K/🎞️media-jobs` | A: 17 | mtime 22 17:35 |
| `K/📜️history`, `K/🏷️notice-labels`, notices fixture | A: 17 | **replaced** (labels, fixture); 22 23:19 |
| staging `🚦️actions` | A: 17 | mtime 23 05:00, within the last hour |
| `K/🔀️extension-routing`, extension runtime | B: c4a | — |
| stdio drawing DXF/DWG exporters, export `Cargo.toml` | A: 01, 01a-family | **replaced repeatedly** |
| `3D/✏️editor`, `👁️viewer` | none in A or B on these commands | `add-widget` and `generation3d/🦀️.rs` **replaced** |
| `3D/🚪️io` | A: 90-wire-*, 95 (brep-interchange, TS inferences); table file itself untouched | mtime 16 Dec |

So 3D's own export/import files are free to edit now; the framework staging/notice files and 2D's editor files are not until A is applied.
