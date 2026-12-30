# 📂️ b6: shared file in/out (`semio_plugin::file_transfer`)

`b6-file-transfer.patch`, `patch -p1 -F0` at the root. Stack B: after stack A, `99-remove-readtext` (`-E`) and the other B patches. Not listed in `apply-b.sh` (entry: `2d:b6-file-transfer`). **Nothing compiled or run.**

## API for 3D (`use semio_plugin::file_transfer::…`)

```rust
pub struct FileFormat { pub id: &'static str, pub mime: &'static str, pub filename: &'static str, pub label: [&'static str; 2] } // Copy
pub fn format_options<'a>(rows: impl IntoIterator<Item = &'a FileFormat>) -> Vec<ActionArgOption>;
pub struct DownloadFile { pub data: String, pub encoding: Option<&'static str> }
pub fn download(format: &FileFormat, file: DownloadFile, notices: &[Notice]) -> Vec<Effect>;
pub fn open_request(request: u64, accept: &str, import_action: &str) -> Effect; // one file, dataUrl, no args

pub const ONE_REQUEST_COMMAND_BYTES: usize;  // factory and producer raw bytes
pub const ONE_REQUEST_IMPORT_BYTES: usize;   // import_maximum_bytes(action)
pub fn one_request_import_contract(decoded_items: usize, work_items: u64) -> ToolExecutionContract;
pub fn size_refusal(code: &str, offered: usize, limit: usize) -> Fault; // en+de, KiB, params offered/maximum

pub enum ImportStep<A: ArtifactApp> { Reading { done: usize, total: usize }, Landed(Noticed<Emit<A::Mutation, A::ConfigMutation, A::DraftMutation>>) }
pub trait SteppedFileImport<A: ArtifactApp>: Send + 'static {
    const TOOL_ID: &'static str;
    fn extent(&self) -> Option<usize>;
    fn step(&mut self, input: &ArtifactCommandInputs<'_, A>) -> Result<ImportStep<A>, Fault>;
    fn release(&mut self);
}
pub struct FileImportWork<R>;               // FileImportWork::new(route): ArtifactCommandWork<A>
pub fn import_progress(done: usize, total: usize) -> &'static [u8]; // en/de preview JSON
```

`semio_framework_diagnostic::notice::bilingual_line(&[Notice]) -> Option<String>` (moved from the drawing refusal module).

A route: implement `SteppedFileImport`, box `FileImportWork::new(route)` in `build_tool_job`, keep your own factory and proofs, return `ONE_REQUEST_IMPORT_BYTES` / `ONE_REQUEST_COMMAND_BYTES`. Example: 2D `📥️drawing-import/🦀️.rs`.

## Differences from the design sketch
- One trait with one `step` that returns the finished edit, instead of reader and route traits: the 2D reader lives in a crate that cannot implement a foreign trait for it.
- `open_request` has no `args`; progress wording is fixed and generic.

## 2D behaviour changes
- `ExportFormat` is `{ file: FileFormat, kind, writer }`; `ExportedFile` is now `DownloadFile`.
- Missing shapes are a notice (`export.shapesOmitted`) in the one bilingual message, no longer a second one.
- Import stage is `fileImport`, previews say "file", not "drawing".

## Verification
- Applies with `-F0 -E` to a scratch copy of stack A + 99 + the B list + b2, b4. No file overlap with `generation3d-next/300`–`302` as of 05:50.
- Changed Rust parses (rustfmt); JSON parses. TS and Rust tests not run.
- `300`/`301` already call `format_options`, `download`, `DownloadFile`, `FileFormat` and `size_refusal` with these signatures. They need b6 first.

## Open
- No test drives `FileImportWork` itself (needs a mounted app); the fixture covers progress, bounds, refusals, download and picker.
- `300` calls `size_refusal` from the brep extension; that crate already depends on `semio-plugin`.
- The schema index line was added by hand. The plugin crate's source-boundary limit was not checked.

## Review and rebase (Dec 23, second reader)
The sections above are superseded where they differ.

- **Order:** b6 is now written on top of the new `2d:b4-length-unit` (05:54). In `apply-b.sh` it needs `2d:18-dxf-import`, `2d:b4-length-unit`, …, `2d:b3-scene-cache-receipt`, `2d:b6-file-transfer`, then `3d:302`, `301`, `300`, `303`, `2d:b5`. Without b4 it is rejected (formats, svg serializer, drawing-import tests). `apply-b.sh` lists neither b4 nor b6 (nor b2); not edited.
- **Fixed compile errors:** the SVG serializer and the export-steps law still named the removed `ExportedFile`; the steps law kept `format.id` in the lines b4 added. `ExportFormat.writer` keeps b4's `fn(LengthUnit)`; the import route keeps b4's document unit.
- **Added law:** `✏️editor/📥️drawing-import/🧪️tests/` drives `FileImportWork` over 300 shapes: progress previews rising over several turns, one edit, reader released once; and cancel between turns (`Pending`, nothing lands, release on close). This closes the "no test drives `FileImportWork`" item. Unrun; the assumption that a cancelled fixture turn still enters the step is unproven.
- **Checked by reading:** exports and visibility (`pub mod file_transfer`, root re-exports, crate dependencies of 2D io, commands, editor, brep, 3D io/commands), no remaining caller of a removed 2D item, plugin crate source boundary (10 of 32 files, about 219 of 256 KiB, 3126 of 4000 lines), schema index entry order.
- **3D 300/301:** `format_options`, `FileFormat`, `DownloadFile`, `download` (viewer and editor) and `size_refusal` (brep, import-document twice) match the final signatures. 3D does not use `SteppedFileImport`/`FileImportWork`.
- **Verified:** scratch copy of the live tree with the list in the order above plus b2: b6, 302, 301, 300, 303, b5 apply with `-F0 -E`; changed Rust parses (rustfmt), JSON loads. No cargo, bun or fleet run.
- **Not b6, seen on the way:** `2d:c1b-content-crate` is rejected on today's `Cargo.toml` (changed 05:56), and its header says not to apply before approval although `apply-b.sh` lists it.
