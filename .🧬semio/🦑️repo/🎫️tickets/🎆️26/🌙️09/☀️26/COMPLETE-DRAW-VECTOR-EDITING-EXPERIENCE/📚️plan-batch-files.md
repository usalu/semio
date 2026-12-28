# 📚️ Plan: several files, one operation (`BatchNaturalFileStream`)


## Image consumer (`importImage`): bounds, bad files, what the API lacks (images session, 2026-12-23; nothing compiled or run)

`E` = draw `✳️any/✏️editor`. Consumer: `E/🎮️commands/📥️import-image/🧵️stream/🦀️.rs` (rewritten, unmounted), tests `…/🧵️stream/🧪️tests/🔬️unit/🦀️.rs`, bad-file rows `…/🧵️stream/🧫️fixtures/🔣️.json`. Settling: `E/🔀️rebase/🖼️images/{🦀️.rs,🧫️fixtures/🔣️.json,🧪️tests/🔬️unit/🦀️.rs}`.

| bound | value | why |
|---|---|---|
| files per gesture | 64 | a folder selection of photos or icons; one edit of at most 128 mutations |
| bytes per file | 64 MiB | the most the PNG and JPEG decoders admit (`8..=67108864`) |
| bytes together | 128 MiB | the source stays in paged pages until the job closes, so this is held whole; also `FILE_ACTION.maximum_bytes` |
| pixels together | 16,777,216 | the decode budget both import routes already use; checked from the header, before any decoding |
| decoded bytes together | 64 MiB (= pixels × 4) | every asset keeps its samples inline until publication |
| JPEG working storage | 512 MiB | 4:4:4 at the pixel limit needs about 320 MiB (`cols·rows·64·5 + w·h·4`) |

Memory peak (estimated, not measured): source pages (≤128 MiB) + one file (≤64 MiB; the consumer moves those bytes into the decoder, no base64 copy) + one decoder + one raster and its asset samples (2 × decoded) + the assets of earlier files. Decoding cannot start before the last byte (both decoders take the whole file); only the header decides early.

| bad file | notice code | EN / DE |
|---|---|---|
| zero length | `file-import.batch.file-empty` (framework) | |
| over 64 MiB | `file-import.batch.file-size` (framework) | |
| neither PNG nor JPEG signature (also GIF, WebP, SVG) | `drawing.import.image-unreadable` | "This file is not a PNG or JPEG picture." / "Diese Datei ist kein PNG- oder JPEG-Bild." |
| truncated, broken header, zero width or height, decoder failure or stall | `drawing.import.image-damaged` | "This picture is incomplete or damaged." / "Dieses Bild ist unvollständig oder beschädigt." |
| JPEG other than baseline or progressive, not 8 bit, not 1 or 3 components (CMYK) | `drawing.import.image-variant` | "This kind of JPEG is not supported. Save it as a standard RGB JPEG or as PNG." / "Diese JPEG-Variante wird nicht unterstützt. Speichere das Bild als gewöhnliches RGB-JPEG oder als PNG." |
| header (or files together) over the pixel limit | `drawing.import.image-pixel-limit` | "The pictures of one import may have 16,777,216 pixels together." / "Die Bilder eines Imports dürfen zusammen 16.777.216 Pixel haben." |

Edits in Phase B (with those of `🖼️large-content.md`, "Image job", steps 2 to 5; step 1 there is `semio-framework-hash` and `semio-s-artifact-draw-drawing-style`, both `{ workspace = true }`; the "Image media type" step is **no longer needed** by the stream). Its step 6 becomes these four rows in the draw fault notices:

```rust
            ("drawing.import.image-unreadable", LocalizedLabel::native("This file is not a PNG or JPEG picture.", "Diese Datei ist kein PNG- oder JPEG-Bild.")),
            ("drawing.import.image-damaged", LocalizedLabel::native("This picture is incomplete or damaged.", "Dieses Bild ist unvollständig oder beschädigt.")),
            ("drawing.import.image-variant", LocalizedLabel::native("This kind of JPEG is not supported. Save it as a standard RGB JPEG or as PNG.", "Diese JPEG-Variante wird nicht unterstützt. Speichere das Bild als gewöhnliches RGB-JPEG oder als PNG.")),
            ("drawing.import.image-pixel-limit", LocalizedLabel::native("The pictures of one import may have 16,777,216 pixels together.", "Die Bilder eines Imports dürfen zusammen 16.777.216 Pixel haben.")),
```

Settling, two exact edits in the shared `E/🔀️rebase/🦀️.rs` (**owner: colour, export and view session**). `_base` becomes `base`; replace

```rust
  "importSvg"|"importPdf"|"importImage"=>PublicationRebase::Settled(rebase_import(current,emission.mutations)),
```
by
```rust
  "importSvg"|"importPdf"=>PublicationRebase::Settled(rebase_import(current,emission.mutations)),
  "importImage"=>images::settle(base,current,emission.mutations),
```
and add above `pub fn rebase_publication`'s docstring:
```rust
#[path="🖼️images/🦀️.rs"]
pub mod images;
```

The API lacks, or must still get:
- `NaturalFileStream::dependency` is not in `📚️batch-stream/🦀️.rs` yet; it must answer `Additions`, and the replacement of one picture relies on the hook refusing (it does, above).
- A consumer cannot say how far its `finish` is: progress stands still while a picture decodes (needs a `fn progress(&self) -> (u64, u64)` or the job-progress channel).
- A consumer cannot see the cancel token inside one `finish` step; steps are bounded (4096 decoder items, 65,536 samples), so it is not needed.

Open, failures first:
- **Undo across users:** pictures named by content are shared by later imports. Undoing the import that added one while another layer shows it meets `remove-image-asset`'s fatal "still used" (`🧱️structure/🧬️schema/🧬️mutations/🗑️remove-image-asset`). That inverse has to become "remove if unused"; not written.
- **The shared test `E/🔀️rebase/🧪️tests` cannot pass as written:** its `asset()` builds `DrawingImageAsset` from `mimeType`, `data`, `width`, `height`, but the type has `width`, `height`, `samples`.
- EXIF orientation is ignored by this route and by the single-file route: a rotated phone photo arrives sideways (`encoded_orientation`/`apply_orientation` exist in `semio_framework_pixels`; applying it in steps is not written).
- Pictures added earlier by the single-file route have operation-based asset ids, so they are not deduplicated against.
- TypeScript twins of the header probe and of the image settling are not written; no third-party JPEG oracle in the tests (the `png` crate is the PNG one).
- A gesture without `insertIndex` now appends (`index: None`), so two imports stack in publication order; a single selected open group takes the images, as for PDF.

## Public API (stable)

Consumers get `push` as the bytes arrive, then `finish`, one file after the other (not: everything buffered and pushed during `finish`).

`P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`. Module: `P/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/📚️batch-stream/🦀️.rs`, re-exported as `semio_plugin::{…}`. Compiles only after `NaturalFileStream::finish(context)` and `take_selection`.

```rust
pub struct BatchLimits { pub count: usize, pub file_bytes: u64, pub total_bytes: u64 }
/// one row of the action argument `files`
pub struct BatchFileEntry { pub name: String, pub media_type: String, pub byte_length: u64 }
/// `index` = place in the list, `accepted` = place among accepted files (no gaps)
pub struct BatchFilePlace<'a> { pub index: usize, pub count: usize, pub accepted: usize, pub name: &'a str, pub media_type: &'a str, pub byte_length: u64 }
/// at most 64 KiB; the file's last piece has `last`
pub struct BatchFilePiece<'a> { pub index: usize, pub bytes: &'a [u8], pub last: bool }
/// why one file is left out: a notice code (framework or the app's `fault_notices`, without placeholders)
pub struct BatchFileFailure(pub String);
impl BatchFileFailure { pub fn new(code: &str) -> Self }
pub struct BatchFileOutput<M> { pub mutations: Vec<M>, pub select: Vec<String> }

/// the consumer of ONE file; dropped before the next one is created
pub trait BatchFile<M, B>: Send {
    fn push(&mut self, piece: BatchFilePiece<'_>, budget: &mut B) -> Result<(), BatchFileFailure>;
    /// called after the last piece, one bounded step per call, until `Some`
    fn finish(&mut self, budget: &mut B, context: &mut StepContext<'_>) -> Result<Option<BatchFileOutput<M>>, BatchFileFailure>;
}

pub struct BatchNaturalFileStream<M, B = ()> { .. }   // implements NaturalFileStream<Vec<M>>
impl<M: Send, B: Clone + Send> BatchNaturalFileStream<M, B> {
    pub fn new(args: Option<&DslValue>, source_bytes: u64, limits: BatchLimits, budget: B,
        file: impl FnMut(&BatchFilePlace<'_>, &mut B) -> Result<Box<dyn BatchFile<M, B>>, BatchFileFailure> + Send + 'static) -> Result<Self, BatchRefusal>;
    pub fn selecting(self, domain: &str, granularity: &str) -> Self;   // publishes `select` as one replace
    pub fn with_remarks(self, remarks: fn(&B, &BatchReport) -> Vec<NaturalFileNotice>) -> Self;   // said after the files left out, all in one notice
    pub fn report(&self) -> &BatchReport;
}
pub struct BatchReport { pub files: usize, pub done: usize, pub accepted: usize, pub failed: Vec<(String, String)> }  // (name, code)
pub fn batch_file_entries(args: Option<&DslValue>, source_bytes: u64, limits: BatchLimits) -> Result<Vec<BatchFileEntry>, BatchRefusal>;
pub fn batch_file_notice(report: &BatchReport) -> Option<NaturalFileNotice>;   // None when nothing was left out
pub fn batch_file_name(name: &str) -> String;                                   // at most 40 characters, extension kept

pub enum BatchRefusal { List, Count, Total, Length }   // code(); From<BatchRefusal> for MediaError
```

Refusals of the whole list (from `new`, nothing read): `file-import.batch.list` (no or malformed `files`), `file-import.batch.count`, `file-import.batch.total`, `file-import.batch.length` (lengths do not add up to `source_bytes`).
Files left out (no consumer is created, bytes skipped): `file-import.batch.file-empty`, `file-import.batch.file-size`, and any code of a consumer or factory.

Consumer contract (signatures unchanged, one behaviour better than first written): a consumer is created when its file's first byte arrives, gets `push` as bytes arrive, then `finish` steps; no byte of the next file is taken before that. One at a time, in list order. A failure drops the consumer, restores the budget to what it was before that file and discards its output; the others go on. No accepted file → empty mutations → nothing published, the batch notice is the refusal. Cancel drops the stream.

Notice: codes `file-import.batch.skipped-{1,2,3,more}` / `file-import.batch.none-{1,2,3,more}`, params `name1..3`, `reason1Notice..3Notice`, `count`, `more`. A param ending in `Notice` is worded as the notice of that code (framework change below). EN and DE texts are rows of the framework notice table (edits below).

`importImage`, ten lines:

```rust
let limits = BatchLimits { count: 16, file_bytes: MAXIMUM_IMAGE_BYTES, total_bytes: MAXIMUM_DROP_BYTES };
let (x, y) = point(args);
let stream = BatchNaturalFileStream::<DrawingMutation, ImageBudget>::new(args, source.byte_length, limits, ImageBudget::default(),
    move |place, _budget| Ok(Box::new(ImageFile::new(place.name, [x + 24.0 * place.accepted as f64, y + 24.0 * place.accepted as f64]))))?
    .selecting(DRAWING_INTERACTION_DOMAIN, DRAWING_INTERACTION_GRANULARITY);
Ok(Box::new(stream))
// ImageFile: BatchFile<DrawingMutation, ImageBudget>; push collects piece.bytes (charging the budget),
// finish decodes in steps and returns BatchFileOutput { mutations, select: vec![layer_id] }.
```
`FileActionSource { byte_length, selection, seed }`: `source.byte_length` and `source.selection` come from the new `FileActionSource` parameter of `file_action_stream` (below).

## Framework files changed

| file | what, why |
|---|---|
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs` | trait `NaturalFileStream` (`finish(context)`, `input_room`, `work`, `take_selection`), `FileActionSource`, `NaturalFileDecodeCursor::take_selection`, `StreamedNaturalDecodeCursor::advance`, mount of the batch module |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs` | `NaturalFileImportJob`: builds `FileActionSource`, keeps the selection read and seed, puts the selection into the `Emit` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🧵️reserved-tool-job/🦀️.rs` | `ArtifactReservedToolInput::NaturalPaged` carries the interaction read |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🏷️reserved-jobs/🦀️.rs` | `advance_reserved_natural_source` captures it |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs` | `ArtifactEditor::file_action_stream` takes `FileActionSource` (**after draw-paths-tools**) |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` | re-export of the new names |
| `🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs` | 15 `file-import.batch.*` rows; `fault_notice` words `…Notice` params |
| `🧰️framework/🔨️modules/🎠️kernel/🏷️notice-labels/🟦️.ts` | the TypeScript twin of both |

Tests, fixtures and implementers (same batch):

| file | what |
|---|---|
| `🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🧫️fixtures/🧫️framework-notices/🔣️.json` | the 15 rows |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🧪️tests/🔬️streamed-decode/🦀️.rs` | `Counted::finish` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧬️mutation-fixtures-surface/🫴️file-action-laws/🦀️.rs` | `SurfaceCountsStream::finish` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧬️mutation-fixtures-surface/🪟️editor-and-viewer-fixtures/🦀️.rs` | `file_action_stream` of the surface fixture |
| `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️play-app/🦀️.rs` | bim `file_action_stream` |
| `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-issues/🦀️.rs` | bim `IssueStream::finish` |
| `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📄️natural-file/🦀️.rs` | bim `IfcStream::finish`, `decode` |

The publication rebase has its own file list in `🔀️plan-import-rebase.md` (all **after draw-paths-tools** where the job-progress plan lists them). gis has no implementer (one search over `.rs` under `🧰️framework`, `✏️s`, `🌎️hub` for `NaturalFileStream|file_action_stream|StreamedNaturalDecodeCursor`; bim and the surface fixtures are all).

## Open, unverified, failures first

- **Nothing was compiled or run**: no Rust, no `bun test`. The fixture JSON was written by a Node script; its name-shortening expectations come from the same algorithm, not an oracle (no third-party check exists for this feature yet).
- **Imports are still cancelled by concurrent edits** until [`🔀️plan-import-rebase.md`](🔀️plan-import-rebase.md) is applied (summary: the check compares the whole document revision; recommended fix is a rebase step in the turn that admits the publication).
- The `reserved-jobs` edits are written but not compiled. The close lanes for `interaction` and `seed` must be checked against the retirement laws.
- Dropping a half-read PDF reader is not proven safe: `NaturalPdfDecoder` has no `Drop` that asserts, but `PagedListRetirement` (`♻️retirement/🦀️.rs:895`) and `ControlledRetirement` (`🎮️controlled/🦀️.rs:217`) assert on an unfinished drop. So streams and consumers now have `begin_close`, `close_step`, `close_demands`, `is_closed` (defaults: nothing to close), and the cursor edits below drive them.
- Whether the natural-file job's publication may carry an interaction write (lane contract of `import-natural-source`) is unverified.
- Progress is consumed bytes over all files; there is no "file 2 of 3" text in this route until the job-progress channel carries one.
- `input_room`/`work` are accepted. The `…Notice` params await the main session: one level, known codes only, else the general reason (`file-import.batch.reason`), never raw text. If refused: drop the last three kernel edits, and the `skipped-*`/`none-*` rows name only the files (`{name1}`, `{name2}`, `{name3}`), no `reason*` params.
- `importPdf`: the one notice names the files left out, then failed pages, pages left out and what was left out or approximated inside the pages. `NaturalFileNotice::then` joins them (`also1`, `also1Name`, …; edits 43 to 46), so `MAXIMUM_PARAMS` is 32.

## Limits and memory

- The whole source (at most `total_bytes`) stays in the paged pages until the job closes: `Input<PagedBytes>` has no release of consumed pages (`📥️natural-source.rs:75`, copied only by `contiguous_at`). The helper copies none of it; a consumer holds at most its own file. So the peak is `total_bytes` plus one file, plus what is decoded.
- Draw PDF: 8 files, 16 MiB each, 32 MiB together; 4000 layers, 1M operators, 2M segments, 16M image pixels for all files.

## `importPdf` on the helper

New, unmounted: `E/🎮️commands/📥️import-pdf/🧵️stream/🦀️.rs` and `🧫️fixtures/🔣️.json` (PDF-side cases; no test code reads them yet, it needs the stdio reader and a mounted crate). `stream(args, snapshot, source)` returns the batch stream with `PdfFile` as consumer: collect, `build_pdf_natural_decode` stepped with the `StepContext`, `PdfPageMapping`, `PdfImportJob` under the shared budget, `plan_pdf_insert` with `accepted` as cascade step and index offset, reader retired in steps, then the mutations and the group id.
Calls on the helper: `new`, `selecting`, `with_remarks`, `BatchFile::{push, finish, left_out}`, `BatchFilePlace::{index, accepted, count, byte_length}`, `BatchFileFailure::new`. Nothing else.

Phase B wiring:
1. `E/🚪️io-commands/🦀️.rs`: mount `#[path = "../🎮️commands/📥️import-pdf/🧵️stream/🦀️.rs"] pub mod pdf_stream;`.
2. `E/🖥️play-app`: `const FILE_ACTIONS = &[pdf_stream::FILE_ACTION];` and `file_action_stream` matching `"importPdf" => pdf_stream::stream(args, snapshot, source)`.
3. Manifest `importPdf`: hidden args `fileAccept=".pdf"`, `fileMediaType="application/pdf"`, `fileMaximumBytes=33554432`, `fileMaximumCount=8`, beside `clipboardMedia` with 16777216 per file.
4. Fault notices: the `drawing.import.pdf-*` rows are in `🧾️edits/pdf-import.json` (`pdf-first-page` is gone: pages are chosen with `pages`, `📄️plan-pdf-pages.md`; pictures are named per the rule below).

Removal of the data-URL job (wgpu gets the paged route, so nothing of it stays; `openPdf` keeps it until `open_pdf` has a paged route of its own, which this plan does not add):
- `📥️pdf-import.md` §5: register `importPdf` with no `DRAWING_PDF_TOOL_IDS` entry; keep the list at `["openPdf"]` and its publication contract only.
- `…/📥️import-pdf/🧵️admission/🦀️.rs` (unmounted, ours): delete the `Import` variant of `PdfRequest`, `inserted`, `Stage::{Next, Interpret, Release}`, `batch`, `FILE_PREVIEWS`, `fresh_root`, `lose`.
- `…/📥️import-pdf/🦀️.rs`: delete `payload`, `PdfFile`, `files`, `MAX_SOURCE_BYTES`; `ImportPdf` keeps `page`, `parent_id`, `insert_index`, `x`, `y`; its handler returns the host file request.
- `…/📄️document/📚️batch/{🦀️.rs,🟦️.ts}`: delete `PdfBatch` and its tests; keep `PDF_BATCH_FILES`, `PDF_BATCH_BYTES`.
Until wgpu has the paged route it cannot import a PDF: apply this removal in the batch that gives it one.

`importImage`: the ten lines above; its consumer replaces `replace_id`-less inserts only, the replace case stays a single-file command.

## Tests

- `📚️batch-stream/🧫️fixtures/🔣️.json` is read by `🧪️tests/🔬️unit/🦀️.rs` and `🟦️.ts`. TypeScript twin needed only for joining and listing: the test runs `sendNaturalFilesToActionV1` over every list whose files are not empty and compares bytes and `files`. No splitter exists in TypeScript.
- Add `test.bad` nowhere in product tables: the Rust test checks codes, not texts.
- Kernel: the existing framework-notice fixture test covers the 15 rows once the fixture has them; add cases for a `…Notice` param in both languages: a known framework code, a known app code, an unknown code, a missing table entry with a placeholder (all three fall back to the general reason); the raw value never appears.

## Exact edits (find text counted against the tree now)

### 1. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs` (matches: 1)
Find:
```rust
use semio_plugin_decl_emission::Emit;
```
Replace:
```rust
use semio_plugin_decl_emission::{Emit, InteractionWrite, PublicationDependency};
```

### 2. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs` (matches: 1)
Find:
```rust
    /// 🧾️ The notice of the finished or refused decode, handed out once.
    fn take_notice(&mut self) -> Option<NaturalFileNotice> { None }

```
Replace:
```rust
    /// 🧾️ The notice of the finished or refused decode, handed out once.
    fn take_notice(&mut self) -> Option<NaturalFileNotice> { None }

    /// 🎯️ What the finished decode asks to select, handed out once.
    fn take_selection(&mut self) -> Vec<InteractionWrite> { Vec::new() }

    /// 🔗️ What the finished result depends on.
    fn dependency(&self) -> PublicationDependency { PublicationDependency::Strict }

```

### 3. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs` (matches: 1)
Note: the module path attribute: add `#[path = "📚️batch-stream/🦀️.rs"]` above `mod batch_stream;`.
Find:
```rust
/// 📎️ An import action that reads a picked file through the paged natural source instead of its arguments.
```
Replace:
```rust
/// 🧭️ What the host knows of a file action's source when it starts: its length, the selection then, and a seed no other operation has.
pub struct FileActionSource<'a> {
    pub byte_length: u64,
    pub selection: &'a protocol::InteractionState,
    pub seed: &'a str,
}

mod batch_stream;
pub use batch_stream::*;

/// 📎️ An import action that reads a picked file through the paged natural source instead of its arguments.
```

### 4. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs` (matches: 1)
Find:
```rust
    fn finish(&mut self) -> Result<Option<T>, MediaError>;
    /// 🧾️ The one notice of this file
```
Replace:
```rust
    fn finish(&mut self, context: &mut semio_framework_job::StepContext<'_>) -> Result<Option<T>, MediaError>;
    /// 📏️ The most bytes the next `push` may carry; at zero `work` runs before more input.
    fn input_room(&self) -> usize {
        usize::MAX
    }
    /// ⏭️ One bounded step between two inputs.
    fn work(&mut self, _context: &mut semio_framework_job::StepContext<'_>) -> Result<(), MediaError> {
        Ok(())
    }
    /// 🔗️ What the result depends on: see the publication contract.
    fn dependency(&self) -> PublicationDependency {
        PublicationDependency::Strict
    }
    /// 🎯️ What the finished result asks to select, asked once after the last `finish`.
    fn take_selection(&mut self) -> Vec<InteractionWrite> {
        Vec::new()
    }
    /// 🧾️ The one notice of this file
```

### 5. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs` (matches: 1)
Find:
```rust
    notice: Option<NaturalFileNotice>,
    length: usize,
```
Replace:
```rust
    notice: Option<NaturalFileNotice>,
    selection: Vec<InteractionWrite>,
    dependency: PublicationDependency,
    length: usize,
```

### 6. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs` (matches: 1)
Find:
```rust
retirement: None, notice: None, length, offset: 0
```
Replace:
```rust
retirement: None, notice: None, selection: Vec::new(), dependency: PublicationDependency::Strict, length, offset: 0
```

### 7. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs` (matches: 1)
Find:
```rust
            let end = self.offset + (self.length - self.offset).min(self.maximum_work_units_per_step);
            while self.offset < end {
```
Replace:
```rust
            let room = stream.input_room();
            if room == 0 {
                context.consume_fuel(1);
                self.steps += 1;
                if let Err(error) = stream.work(context) {
                    self.notice = stream.take_notice();
                    return Err(error.into());
                }
                continue;
            }
            let end = self.offset + (self.length - self.offset).min(self.maximum_work_units_per_step).min(room);
            while self.offset < end {
```

### 8. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs` (matches: 1)
Find:
```rust
let finished = stream.finish();
```
Replace:
```rust
let finished = stream.finish(context);
```

### 9. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs` (matches: 1)
Find:
```rust
            if let Some(snapshot) = finished? {
                self.stream = None;
```
Replace:
```rust
            if let Some(snapshot) = finished? {
                self.selection = stream.take_selection();
                self.dependency = stream.dependency();
                self.stream = None;
```

### 10. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs` (matches: 1)
Note: assumed: `selection` is empty whenever the cursor is closed; if a job is cancelled between completion and publication the small vector is dropped with the box.
Find:
```rust
    fn take_notice(&mut self) -> Option<NaturalFileNotice> {
        self.notice.take()
    }

    fn begin_close(&mut self) {
```
Replace:
```rust
    fn take_notice(&mut self) -> Option<NaturalFileNotice> {
        self.notice.take()
    }

    fn take_selection(&mut self) -> Vec<InteractionWrite> {
        std::mem::take(&mut self.selection)
    }

    fn dependency(&self) -> PublicationDependency {
        self.dependency.clone()
    }

    fn begin_close(&mut self) {
```

### 11. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs` (matches: 1)
Find:
```rust
    pending_paged: Option<NaturalFilePagedSource>,
    pending_media_value
```
Replace:
```rust
    pending_paged: Option<NaturalFilePagedSource>,
    interaction: Option<store::os_store::snapshot_read::SnapshotRead<protocol::InteractionState>>,
    seed: String,
    pending_media_value
```

### 12. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs` (matches: 1)
Find:
```rust
ArtifactReservedToolInput::NaturalPaged { port, source, args, notice } => (port, None, None, Some(source), args, Some(notice)),
```
Replace:
```rust
ArtifactReservedToolInput::NaturalPaged { port, source, args, notice, interaction: selected } => { interaction = selected; (port, None, None, Some(source), args, Some(notice)) }
```

### 13. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs` (matches: 1)
Find:
```rust
let (port, media, pending_bytes, pending_paged, action_args, notice) = match
```
Replace:
```rust
let mut interaction = None;
            let (port, media, pending_bytes, pending_paged, action_args, notice) = match
```

### 14. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs` (matches: 1)
Note: `seed` is a String the job owns; give it a close lane like `port` (`pending_port` pattern) and count it in `terminal_is_empty`.
Find:
```rust
pending_genesis: None, publication_work: 0, pending_bytes, pending_paged,
```
Replace:
```rust
pending_genesis: None, publication_work: 0, pending_bytes, pending_paged, interaction, seed: request.authoring_seed.clone(),
```

### 15. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs` (matches: 1)
Note: `job.pending_paged` still holds the source here, so `byte_length` is the sealed length.
Find:
```rust
match args.and_then(|args| E::file_action_stream(&job.port, args.as_ref(), &request.snapshot).map_err(
```
Replace:
```rust
let started = job.interaction.as_ref().ok_or_else(|| invariant("natural-file action lost its selection"))?;
            let source = semio_plugin_decl_app::FileActionSource { byte_length: job.byte_length as u64, selection: started.get(), seed: &job.seed };
            match args.and_then(|args| E::file_action_stream(&job.port, args.as_ref(), &request.snapshot, &source).map_err(
```

### 16. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs` (matches: 1)
Find:
```rust
self.emit = Some(Ok(Emit { artifact_mutations: mutations, ui_scope: UiDirtyScope::Full, ..Default::default() }));
```
Replace:
```rust
self.emit = Some(Ok(Emit { artifact_mutations: mutations, interaction_writes: self.take_decoder_selection(), depends: self.decoder_dependency(), ui_scope: UiDirtyScope::Full, ..Default::default() }));
```

### 17. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs` (matches: 1)
Find:
```rust
    fn checkpoint(&mut self) {

```
Replace:
```rust
    fn decoder_dependency(&self) -> semio_plugin_decl_emission::PublicationDependency {
        match self.action_decoder.as_ref() {
            Some(NaturalFileDecodeOwner::Controlled(cursor)) => cursor.dependency(),
            _ => Default::default(),
        }
    }

    fn take_decoder_selection(&mut self) -> Vec<semio_plugin_decl_emission::InteractionWrite> {
        match self.action_decoder.as_mut() {
            Some(NaturalFileDecodeOwner::Controlled(cursor)) => cursor.take_selection(),
            _ => Vec::new(),
        }
    }

    fn checkpoint(&mut self) {

```

### 18. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs` (matches: 1)
Find:
```rust
if self.pending_bytes.is_some(){return Ok(RetirementDemand{capacity_bytes:owned_retirement_birth_bytes::<Vec<u8>>(),depth:1,..Default::default()});}
```
Replace:
```rust
if self.pending_bytes.is_some(){return Ok(RetirementDemand{capacity_bytes:owned_retirement_birth_bytes::<Vec<u8>>(),depth:1,..Default::default()});}
        if self.interaction.is_some(){return Ok(RetirementDemand{capacity_bytes:owned_retirement_birth_bytes::<store::os_store::snapshot_read::SnapshotRead<protocol::InteractionState>>(),depth:1,..Default::default()});}
```

### 19. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs` (matches: 1)
Find:
```rust
if self.pending_bytes.is_some(){return admit(&mut self.pending_bytes,&mut self.retirement,effect)}
```
Replace:
```rust
if self.pending_bytes.is_some(){return admit(&mut self.pending_bytes,&mut self.retirement,effect)}
        if self.interaction.is_some(){return admit(&mut self.interaction,&mut self.retirement,effect)}
```

### 20. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs` (matches: 1)
Find:
```rust
&&self.pending_paged.is_none()&&self.pending_media_value.is_none()
```
Replace:
```rust
&&self.pending_paged.is_none()&&self.interaction.is_none()&&self.seed.capacity()==0&&self.pending_media_value.is_none()
```

### 21. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🧵️reserved-tool-job/🦀️.rs` (matches: 1)
Find:
```rust
notice: semio_plugin_decl_media::original_media::natural_source::NaturalFileNoticeSlot },
```
Replace:
```rust
notice: semio_plugin_decl_media::original_media::natural_source::NaturalFileNoticeSlot, interaction: store::os_store::snapshot_read::SnapshotRead<protocol::InteractionState> },
```

### 22. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🏷️reserved-jobs/🦀️.rs` (matches: 1)
Note: the funding check comes first, so the read is only taken when the donation goes through. The read is captured by the next edit.
Find:
```rust
            if source.is_none(){return Ok(false)}
            Self::donate_paged(owner,cx,|| {
                let (port,args)=match action{Some((id,args))=>(id.clone(),Some(args.clone())),None=>(semio_framework::NATURAL_FILE_PORT_ID.into(),None)};
                ArtifactReservedToolInput::NaturalPaged{port,source:source.take().unwrap(),args,notice:notice.clone()}
            })
```
Replace:
```rust
            if source.is_none()||owner.interaction_read.is_none(){return Ok(false)}
            if !Self::media_donation_funded(cx){return Ok(false)}
            let taken=owner.interaction_read.take();
            Self::donate_paged(owner,cx,|| {
                let (port,args)=match action{Some((id,args))=>(id.clone(),Some(args.clone())),None=>(semio_framework::NATURAL_FILE_PORT_ID.into(),None)};
                ArtifactReservedToolInput::NaturalPaged{port,source:source.take().unwrap(),args,notice:notice.clone(),interaction:taken.unwrap()}
            })
```

### 23. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs` (matches: 1)
Note: after draw-paths-tools.
Find:
```rust
fn file_action_stream(_action: &str, _args: Option<&semio_framework_value::DslValue>, _snapshot: &Self::Snapshot) ->
```
Replace:
```rust
fn file_action_stream(_action: &str, _args: Option<&semio_framework_value::DslValue>, _snapshot: &Self::Snapshot, _source: &semio_plugin_decl_app::FileActionSource<'_>) ->
```

### 24. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` (matches: 1)
Find:
```rust
    NaturalFileStream,
    NaturalFileNotice,
```
Replace:
```rust
    NaturalFileStream,
    FileActionSource,
    BatchFile,
    BatchFileEntry,
    BatchFileFailure,
    BatchFileOutput,
    BatchFilePiece,
    BatchFilePlace,
    BatchLimits,
    BatchNaturalFileStream,
    BatchRefusal,
    BatchReport,
    batch_file_entries,
    batch_file_name,
    batch_file_notice,
    NaturalFileNotice,
```

### 25. `🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs` (matches: 1)
Note: re-read the length before editing; others add rows.
Find:
```rust
pub const FRAMEWORK_FAULT_NOTICE_LABELS: [(&str, &str, &str); 124] = [
```
Replace:
```rust
pub const FRAMEWORK_FAULT_NOTICE_LABELS: [(&str, &str, &str); 139] = [
```

### 26. `🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs` (matches: 1)
Find:
```rust
Der Inhalt der Zwischenablage ließ sich hier nicht einfügen. Kopiere ihn erneut."),
];
```
Replace:
```rust
Der Inhalt der Zwischenablage ließ sich hier nicht einfügen. Kopiere ihn erneut."),
    ("file-import.batch.reason", "It could not be imported.", "Sie ließ sich nicht importieren."),
    ("file-import.batch.list", "The files of this import were not listed correctly. Start the import again.", "Die Dateien dieses Imports waren nicht richtig aufgelistet. Starte den Import erneut."),
    ("file-import.batch.count", "Too many files at once. Import fewer files at a time.", "Zu viele Dateien auf einmal. Importiere weniger Dateien zugleich."),
    ("file-import.batch.total", "The files are too large together. Import fewer files at a time.", "Die Dateien sind zusammen zu groß. Importiere weniger Dateien zugleich."),
    ("file-import.batch.length", "The files arrived incomplete. Pick them again.", "Die Dateien sind unvollständig angekommen. Wähle sie erneut aus."),
    ("file-import.batch.file-empty", "The file is empty.", "Die Datei ist leer."),
    ("file-import.batch.file-size", "The file is too large for this import.", "Die Datei ist für diesen Import zu groß."),
    ("file-import.batch.skipped-1", "1 file was left out. {name1}: {reason1Notice}", "1 Datei wurde ausgelassen. {name1}: {reason1Notice}"),
    ("file-import.batch.skipped-2", "2 files were left out. {name1}: {reason1Notice} {name2}: {reason2Notice}", "2 Dateien wurden ausgelassen. {name1}: {reason1Notice} {name2}: {reason2Notice}"),
    ("file-import.batch.skipped-3", "3 files were left out. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice}", "3 Dateien wurden ausgelassen. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice}"),
    ("file-import.batch.skipped-more", "{count} files were left out. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice} And {more} more.", "{count} Dateien wurden ausgelassen. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice} Und {more} weitere."),
    ("file-import.batch.none-1", "The file was not imported. {name1}: {reason1Notice}", "Die Datei wurde nicht importiert. {name1}: {reason1Notice}"),
    ("file-import.batch.none-2", "Neither of the 2 files was imported. {name1}: {reason1Notice} {name2}: {reason2Notice}", "Keine der 2 Dateien wurde importiert. {name1}: {reason1Notice} {name2}: {reason2Notice}"),
    ("file-import.batch.none-3", "None of the 3 files was imported. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice}", "Keine der 3 Dateien wurde importiert. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice}"),
    ("file-import.batch.none-more", "None of the {count} files was imported. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice} And {more} more.", "Keine der {count} Dateien wurde importiert. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice} Und {more} weitere."),
];
```

### 27. `🧰️framework/🔨️modules/🎠️kernel/🏷️notice-labels/🟦️.ts` (matches: 1)
Find:
```ts
Der Inhalt der Zwischenablage ließ sich hier nicht einfügen. Kopiere ihn erneut." },
] as const;
```
Replace:
```ts
Der Inhalt der Zwischenablage ließ sich hier nicht einfügen. Kopiere ihn erneut." },
  { code: "file-import.batch.reason", en: "It could not be imported.", de: "Sie ließ sich nicht importieren." },
  { code: "file-import.batch.list", en: "The files of this import were not listed correctly. Start the import again.", de: "Die Dateien dieses Imports waren nicht richtig aufgelistet. Starte den Import erneut." },
  { code: "file-import.batch.count", en: "Too many files at once. Import fewer files at a time.", de: "Zu viele Dateien auf einmal. Importiere weniger Dateien zugleich." },
  { code: "file-import.batch.total", en: "The files are too large together. Import fewer files at a time.", de: "Die Dateien sind zusammen zu groß. Importiere weniger Dateien zugleich." },
  { code: "file-import.batch.length", en: "The files arrived incomplete. Pick them again.", de: "Die Dateien sind unvollständig angekommen. Wähle sie erneut aus." },
  { code: "file-import.batch.file-empty", en: "The file is empty.", de: "Die Datei ist leer." },
  { code: "file-import.batch.file-size", en: "The file is too large for this import.", de: "Die Datei ist für diesen Import zu groß." },
  { code: "file-import.batch.skipped-1", en: "1 file was left out. {name1}: {reason1Notice}", de: "1 Datei wurde ausgelassen. {name1}: {reason1Notice}" },
  { code: "file-import.batch.skipped-2", en: "2 files were left out. {name1}: {reason1Notice} {name2}: {reason2Notice}", de: "2 Dateien wurden ausgelassen. {name1}: {reason1Notice} {name2}: {reason2Notice}" },
  { code: "file-import.batch.skipped-3", en: "3 files were left out. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice}", de: "3 Dateien wurden ausgelassen. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice}" },
  { code: "file-import.batch.skipped-more", en: "{count} files were left out. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice} And {more} more.", de: "{count} Dateien wurden ausgelassen. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice} Und {more} weitere." },
  { code: "file-import.batch.none-1", en: "The file was not imported. {name1}: {reason1Notice}", de: "Die Datei wurde nicht importiert. {name1}: {reason1Notice}" },
  { code: "file-import.batch.none-2", en: "Neither of the 2 files was imported. {name1}: {reason1Notice} {name2}: {reason2Notice}", de: "Keine der 2 Dateien wurde importiert. {name1}: {reason1Notice} {name2}: {reason2Notice}" },
  { code: "file-import.batch.none-3", en: "None of the 3 files was imported. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice}", de: "Keine der 3 Dateien wurde importiert. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice}" },
  { code: "file-import.batch.none-more", en: "None of the {count} files was imported. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice} And {more} more.", de: "Keine der {count} Dateien wurde importiert. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice} Und {more} weitere." },
] as const;
```

### 28. `🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🧫️fixtures/🧫️framework-notices/🔣️.json` (matches: 1)
Find:
```json
Der Inhalt der Zwischenablage ließ sich hier nicht einfügen. Kopiere ihn erneut."
    }
  ]
```
Replace:
```json
Der Inhalt der Zwischenablage ließ sich hier nicht einfügen. Kopiere ihn erneut."
    },
    {"code": "file-import.batch.reason", "en": "It could not be imported.", "de": "Sie ließ sich nicht importieren."},
    {"code": "file-import.batch.list", "en": "The files of this import were not listed correctly. Start the import again.", "de": "Die Dateien dieses Imports waren nicht richtig aufgelistet. Starte den Import erneut."},
    {"code": "file-import.batch.count", "en": "Too many files at once. Import fewer files at a time.", "de": "Zu viele Dateien auf einmal. Importiere weniger Dateien zugleich."},
    {"code": "file-import.batch.total", "en": "The files are too large together. Import fewer files at a time.", "de": "Die Dateien sind zusammen zu groß. Importiere weniger Dateien zugleich."},
    {"code": "file-import.batch.length", "en": "The files arrived incomplete. Pick them again.", "de": "Die Dateien sind unvollständig angekommen. Wähle sie erneut aus."},
    {"code": "file-import.batch.file-empty", "en": "The file is empty.", "de": "Die Datei ist leer."},
    {"code": "file-import.batch.file-size", "en": "The file is too large for this import.", "de": "Die Datei ist für diesen Import zu groß."},
    {"code": "file-import.batch.skipped-1", "en": "1 file was left out. {name1}: {reason1Notice}", "de": "1 Datei wurde ausgelassen. {name1}: {reason1Notice}"},
    {"code": "file-import.batch.skipped-2", "en": "2 files were left out. {name1}: {reason1Notice} {name2}: {reason2Notice}", "de": "2 Dateien wurden ausgelassen. {name1}: {reason1Notice} {name2}: {reason2Notice}"},
    {"code": "file-import.batch.skipped-3", "en": "3 files were left out. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice}", "de": "3 Dateien wurden ausgelassen. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice}"},
    {"code": "file-import.batch.skipped-more", "en": "{count} files were left out. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice} And {more} more.", "de": "{count} Dateien wurden ausgelassen. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice} Und {more} weitere."},
    {"code": "file-import.batch.none-1", "en": "The file was not imported. {name1}: {reason1Notice}", "de": "Die Datei wurde nicht importiert. {name1}: {reason1Notice}"},
    {"code": "file-import.batch.none-2", "en": "Neither of the 2 files was imported. {name1}: {reason1Notice} {name2}: {reason2Notice}", "de": "Keine der 2 Dateien wurde importiert. {name1}: {reason1Notice} {name2}: {reason2Notice}"},
    {"code": "file-import.batch.none-3", "en": "None of the 3 files was imported. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice}", "de": "Keine der 3 Dateien wurde importiert. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice}"},
    {"code": "file-import.batch.none-more", "en": "None of the {count} files was imported. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice} And {more} more.", "de": "Keine der {count} Dateien wurde importiert. {name1}: {reason1Notice} {name2}: {reason2Notice} {name3}: {reason3Notice} Und {more} weitere."}
  ]
```

### 29. `🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs` (matches: 1)
Note: `FaultParams` is `pub struct FaultParams(pub Vec<(String, String)>)` (`⚠️diagnostic/🦀️.rs:389`); the nested text is looked up without params, so it is one level only.
Find:
```rust
    let params = fault.params.as_deref();
    let framework = |code: &str| history_notice(code).or_else(|| framework_fault_notice(code));
```
Replace:
```rust
    let framework = |code: &str| history_notice(code).or_else(|| framework_fault_notice(code));
    let worded = fault.params.as_deref().map(|params| {
        let mut worded = params.clone();
        for (_, value) in worded.0.iter_mut().filter(|(name, _)| name.ends_with("Notice")) {
            let text = match framework(value) {
                Some((en, de)) => Some(semio_ui_locale::LocalizedLabel::native(en, de).resolve(terminology, locale).to_string()),
                None => fault_notice_text(notices, value, None, terminology, locale),
            };
            let general = || framework("file-import.batch.reason").map(|(en, de)| semio_ui_locale::LocalizedLabel::native(en, de).resolve(terminology, locale).to_string());
            *value = text.filter(|text| !text.contains('{')).or_else(general).unwrap_or_default();
        }
        worded
    });
    let params = worded.as_ref();
```

### 30. `🧰️framework/🔨️modules/🎠️kernel/🏷️notice-labels/🟦️.ts` (matches: 1)
Find:
```ts
  const framework = frameworkNotice(code);
  const text = framework === undefined ? faultNoticeText(notices, code, fault.params, terminology, locale) : fillFaultNotice(framework[locale], fault.params);
```
Replace:
```ts
  const params = fault.params && Object.fromEntries(Object.entries(fault.params).map(([name, value]) => [name, name.endsWith("Notice") ? (frameworkNotice(value)?.[locale] ?? faultNoticeText(notices, value, undefined, terminology, locale) ?? frameworkNotice("file-import.batch.reason")![locale]) : value]));
  const framework = frameworkNotice(code);
  const text = framework === undefined ? faultNoticeText(notices, code, params, terminology, locale) : fillFaultNotice(framework[locale], params);
```

### 31. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🧪️tests/🔬️streamed-decode/🦀️.rs` (matches: 1)
Find:
```rust
fn finish(&mut self) -> Result<Option<usize>, MediaError> {
```
Replace:
```rust
fn finish(&mut self, _context: &mut semio_framework_job::StepContext<'_>) -> Result<Option<usize>, MediaError> {
```

### 32. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧬️mutation-fixtures-surface/🫴️file-action-laws/🦀️.rs` (matches: 1)
Find:
```rust
fn finish(&mut self) -> Result<Option<Vec<SurfaceMutation>>, semio_framework::MediaError> {
```
Replace:
```rust
fn finish(&mut self, _context: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Vec<SurfaceMutation>>, semio_framework::MediaError> {
```

### 33. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧬️mutation-fixtures-surface/🪟️editor-and-viewer-fixtures/🦀️.rs` (matches: 1)
Find:
```rust
_snapshot: &Self::Snapshot) -> Result<Box<dyn crate::app_contract::NaturalFileStream<Vec<Self::Mutation>>>, semio_framework::MediaError> {
```
Replace:
```rust
_snapshot: &Self::Snapshot, _source: &crate::app_contract::FileActionSource<'_>) -> Result<Box<dyn crate::app_contract::NaturalFileStream<Vec<Self::Mutation>>>, semio_framework::MediaError> {
```

### 34. `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️play-app/🦀️.rs` (matches: 1)
Note: re-read right before editing (other machines).
Find:
```rust
fn file_action_stream(action: &str, _args: Option<&DslValue>, snapshot: &Self::Snapshot) ->
```
Replace:
```rust
fn file_action_stream(action: &str, _args: Option<&DslValue>, snapshot: &Self::Snapshot, _source: &semio_plugin::FileActionSource<'_>) ->
```

### 35. `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-issues/🦀️.rs` (matches: 1)
Note: re-read right before editing; the crate needs `semio-framework-job` (not checked).
Find:
```rust
fn finish(&mut self) -> Result<Option<Vec<ModelMutation>>, MediaError> {
```
Replace:
```rust
fn finish(&mut self, _context: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Vec<ModelMutation>>, MediaError> {
```

### 36. `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📄️natural-file/🦀️.rs` (matches: 1)
Note: re-read right before editing.
Find:
```rust
fn finish(&mut self) -> Result<Option<ModelSnapshot>, MediaError> {
        Ok(self.0.finish_step().map_err(refused)?.map(|(mut model, notes)| {
            report(&mut model, &notes);
            model
        }))
    }
```
Replace:
```rust
fn finish(&mut self, _context: &mut semio_framework_job::StepContext<'_>) -> Result<Option<ModelSnapshot>, MediaError> {
        self.step()
    }
```

### 37. `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📄️natural-file/🦀️.rs` (matches: 1)
Find:
```rust
/// 📥️ The model of the bytes
```
Replace:
```rust
impl IfcStream {
    fn step(&mut self) -> Result<Option<ModelSnapshot>, MediaError> {
        Ok(self.0.finish_step().map_err(refused)?.map(|(mut model, notes)| {
            report(&mut model, &notes);
            model
        }))
    }
}

/// 📥️ The model of the bytes
```

### 38. `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📄️natural-file/🦀️.rs` (matches: 1)
Find:
```rust
if let Some(model) = stream.finish()? {
```
Replace:
```rust
if let Some(model) = stream.step()? {
```

### 39. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🏷️reserved-jobs/🦀️.rs` (matches: 1)
Find:
```rust
        if !owner.stage_header(1,cx)?{return Ok(false)}
        if owner.input.is_none()&&!donate(owner,cx)?{return Ok(false)}
```
Replace:
```rust
        if !owner.stage_header(1,cx)?{return Ok(false)}
        if verb==semio_plugin_decl_app::tool_contract::NATURAL_SOURCE_TOOL_ID&&!self.prepare_reserved_interaction_read(cx)?{return Ok(false)}
        let owner=self.pending.reserved_preparation.as_mut().ok_or_else(||semio_framework_value::ValueError::invariant("paged reserved input requires its preparation"))?;
        if owner.input.is_none()&&!donate(owner,cx)?{return Ok(false)}
```

### 40. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs` (matches: 1)
Note: apply after the trait edit above, which adds the other methods before this docstring.
Find:
```rust
    /// 🧾️ The one notice of this file, asked once
```
Replace:
```rust
    /// 🧹️ Cancel: what must not be dropped as it is retires through these.
    fn begin_close(&mut self) {}
    fn close_step(&mut self, _effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, ValueError> {
        Ok(PluginLifecycleStep::Complete(Default::default()))
    }
    fn close_demands(&self, _body: usize) -> Result<RetirementDemand, ValueError> {
        Ok(RetirementDemand::default())
    }
    fn is_closed(&self) -> bool {
        true
    }
    /// 🧾️ The one notice of this file, asked once
```

### 41. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs` (matches: 1)
Find:
```rust
        self.stream = None;
        if let Some(source) = self.paged.as_mut() {
```
Replace:
```rust
        if let Some(stream) = self.stream.as_mut() {
            stream.begin_close();
            if !stream.is_closed() {
                return stream.close_step(effect);
            }
        }
        self.stream = None;
        if let Some(source) = self.paged.as_mut() {
```

### 42. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs` (matches: 1)
Find:
```rust
        if let Some(owner) = self.retirement.as_ref() { return store::os_store::snapshot_read::artifact_retirement_box_demands(owner, body); }
        if let Some(source) = self.paged.as_ref() { return source.next_demand(body); }
```
Replace:
```rust
        if let Some(owner) = self.retirement.as_ref() { return store::os_store::snapshot_read::artifact_retirement_box_demands(owner, body); }
        if let Some(stream) = self.stream.as_ref().filter(|stream| !stream.is_closed()) { return stream.close_demands(body); }
        if let Some(source) = self.paged.as_ref() { return source.next_demand(body); }
```

## One publication path for `importImage` (publication-path session, 2026-12-23; read and prepared, nothing compiled or run)

`E` = draw `✳️any/✏️editor`, `I` = `E/🎮️commands/📥️import-image`, `P` = framework `🔌️plugin`, `ST` = `🏪️store`.

### Failures first

- **The paged route is dead code and could not compile.** `I/🎟️reserved-image.rs` is mounted nowhere; draw has no `build_original_picker_job` (the trait default refuses, `P/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs:233`); it calls `ImagePublicationInput`, `ImagePublicationOperation`, `new_original`, `advance_original`, `take_result_original`, none of which exists; `🎞️original-png.rs` and `🎞️original-jpeg.rs` are empty. The request side (`E/🧾️bounded-commands/🦀️.rs` `picker_step`) runs only with `picker_custody`, which needs a `picker_custody_receipt`; no Rust under `✏️s/🔌️plugins` declares one.
- **The live route is the data-URL job** (`I/🧵️admission/🦀️.rs:67`). It already emits plain mutations; it lacks `depends: Additions`, and names assets by operation, not content.
- The edits below need R1 to R3 of `🔀️plan-import-rebase.md` (`PublicationDependency`, `Emit.depends`) and the `🧱️place` mount. `images::settle` is still to be wired (edit above, "Settling").

### Why the dead route paged (not pixel size, not funding, not one item per turn)

`P/…/📬️typed-operation-unit/🦀️.rs` (about `:500`): an edit of an original-picker mount must have empty `artifact_mutations`, and goes to `admit_original_media_batch_with_pages`. That store admission (`ST/⚙️engine/🧱️store-components/📥️lifted/🏪️store/🖱️store-cursor-operations/🦀️.rs:267,292-299`) requires non-empty pages, the local actor and a causal wire issuer, to mint the canonical media transaction. Pages hold whole mutations (two here: `reserved-image.rs:36`), so they bound nothing about pixels; one move per turn (`:49`) is only how they were filled.

**Nothing is needed from the hook.** Should the picker route return (for another app, or for files too large for a data URL), the framework should settle plain mutations first and page the settled list itself, one move per turn, between `rebase_publication` and the media admission, and on `Superseded` reclaim as for plain batches. The app then never sees pages and `PublicationEmission.mutations` stays a slice.

### New: `I/🧱️place` (unmounted)

`🦀️.rs` (`AssetName`, `layer_identity`, `Destination`, `resolve`, `Placement`, `place`), `🧫️fixtures/🔣️.json`, `🧪️tests/🔬️unit/{🦀️.rs,🟦️.ts}` (TS = `node:crypto` oracle of the fixture). No Cargo change.

### P1. `I/🦀️.rs`

Add beside the `publication` mount, and delete that mount (`#[path="🧵️publication/🦀️.rs"] pub mod publication;`):
```rust
#[path="🧱️place/🦀️.rs"]
pub mod place;
```
Replace everything from `#[cfg(any(test, feature = "testkit"))]` through the closing brace of `pub fn publish` by:
```rust
/// 📤️ The one edit of a single-file `importImage`: additive, so it settles with whatever the drawing is by then.
pub fn emission(snapshot:&DrawingSnapshot,operation:&semio_plugin::AppOperationContext,input:&ImportImage,pixels:&mut Option<DrawingImageAsset>,asset:String)->Result<Emit<DrawingMutation,NoConfigMutation>,Fault>{
 let destination=place::resolve(snapshot,input.parent_id.clone(),input.insert_index,input.replace_id.as_deref()).map_err(Fault::from)?;
 let Some(size)=pixels.as_ref().map(|pixels|[pixels.width,pixels.height]) else{return Err(Fault::from("drawing.import.image-choose"));};
 let held=(0..snapshot.assets.len()).filter_map(|at|snapshot.assets.entry_at(at)).any(|(key,_)|key.eq_str(&asset));
 let mut seed=operation.canonical_base_revision.to_vec();
 seed.extend_from_slice(&operation.app_instance_id.to_be_bytes());
 seed.extend_from_slice(&operation.operation_id.to_be_bytes());
 seed.extend_from_slice(&operation.generation.to_be_bytes());
 seed.extend_from_slice(operation.authoring_seed.as_bytes());
 let placed=place::place(&destination,(!held).then(||pixels.take()).flatten(),place::Placement{layer:place::layer_identity(&seed,0),name:input.name.as_deref().unwrap_or(""),asset,size,point:input.x.zip(input.y).map(|(x,y)|[x,y]),left:None,shift:0});
 let mut emit=Emit::default();
 emit.artifact_mutations=placed.mutations;
 emit.interaction_writes=vec![semio_plugin::InteractionWrite::replace(semio_s_artifact_draw_drawing_editor_interaction::DRAWING_INTERACTION_DOMAIN,semio_s_artifact_draw_drawing_editor_interaction::DRAWING_INTERACTION_GRANULARITY,vec![placed.selected])];
 emit.depends=semio_plugin::PublicationDependency::Additions;
 Ok(emit)
}
#[cfg(any(test, feature = "testkit"))]
pub fn publish(snapshot:&DrawingSnapshot,operation:&semio_plugin::AppOperationContext,input:&ImportImage,asset:DrawingImageAsset)->Result<Emit<DrawingMutation,NoConfigMutation>,Fault>{
 let mut name=place::AssetName::new(asset.width,asset.height);
 while !name.turn(&asset,place::NAME_STEP){}
 emission(snapshot,operation,input,&mut Some(asset),name.finish())
}
```

### P2. `I/🧵️admission/🦀️.rs`

1. Line 6: `use …import_image::publication::DrawingImagePublicationJob;` → `use semio_s_artifact_draw_drawing_editor_commands::import_image::place::{AssetName,NAME_STEP};`
2. Beside `PICKER_BYTES` add:
```rust
/// 🧱️ Funding of the one turn that turns the named asset into its edit.
const PLACE_BYTES:usize=16_384;
fn naming_bytes(maximum_copy_bytes:usize)->usize{NAME_STEP.min(maximum_copy_bytes/4).max(1)*4}
```
3. `Workspace` and `Work`:
```rust
struct Workspace {job:Option<DrawingImageAdmissionJob>,asset:Option<DrawingImageAsset>}
pub struct Work {workspace:Option<ControlledRetirement<Workspace>>,naming:Option<AssetName>,name:Option<String>,identity:Option<usize>,complete:bool,closing:bool}
impl Work {pub fn new()->Self {Self {workspace:None,naming:None,name:None,identity:None,complete:false,closing:false}}}
```
and `Workspace{job:None,publication:None}` (in `step`) → `Workspace{job:None,asset:None}`.

4. In `work_demands`, replace from `if let Some(publication)=&workspace.publication{` up to (not including) `Ok(RetirementDemand{copy_bytes:job.next_copy_byte_demand()` by:
```rust
  if workspace.asset.is_some(){return Ok(if self.name.is_some(){RetirementDemand{copy_bytes:PLACE_BYTES,capacity_bytes:PLACE_BYTES,depth:2,..Default::default()}}else{RetirementDemand{copy_bytes:naming_bytes(_maximum_copy_bytes),depth:1,..Default::default()}});}
  let job=workspace.job.as_ref().unwrap();if job.progress().done{return Ok(RetirementDemand{copy_bytes:size_of::<Option<DrawingImageAsset>>(),depth:1,..Default::default()});}
```
5. In `step`, replace from `if let Some(publication)=&mut workspace.publication{` through the line starting `if workspace.job.as_ref().unwrap().progress().done{` by:
```rust
   if let Some(asset)=workspace.asset.as_ref(){
    let fault=|error:semio_framework_value::ValueError|semio_s_artifact_draw_drawing_model::drawing_fault(error.into_message());
    if self.name.is_none(){
     let naming=self.naming.get_or_insert_with(||AssetName::new(asset.width,asset.height));
     if naming.turn(asset,demand.copy_bytes/4){self.name=self.naming.take().map(AssetName::finish);}
     cx.consume_retained(semio_framework_value::retained_clone::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}).map_err(fault)?;cx.set_stage("image-naming");cx.consume_fuel(1);continue;
    }
    let emit=import_image::emission(input.snapshot,input.operation,payload,&mut workspace.asset,self.name.take().unwrap())?;
    cx.consume_retained(semio_framework_value::retained_clone::RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Emit<DrawingMutation,NoConfigMutation>>(),retained_capacity_bytes:emit.artifact_mutations.capacity()*size_of::<DrawingMutation>(),..Default::default()}).map_err(fault)?;
    cx.consume_fuel(1);self.complete=true;return Ok(ArtifactCommandWorkStep::Complete(emit));
   }
   if workspace.job.as_ref().unwrap().progress().done{let Some((asset,receipt))=workspace.job.as_mut().unwrap().take_result(grant).map_err(|_|Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Image asset handoff refused"))?else{break;};workspace.asset=Some(asset);cx.consume_retained(receipt).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error.into_message()))?;cx.consume_fuel(1);continue;}
```

### P3. `I/🧵️stream/🦀️.rs` (same builder)

1. Imports: add `use semio_s_artifact_draw_drawing_editor_commands::import_image::place::{layer_identity, place, resolve, AssetName, Destination, Placement};`; drop `image_crop::DrawingImageCrop`; reduce the model import to `{DrawingImageAsset, DrawingLayerNode}` (`DrawingLayerNode` only if still used by tests).
2. Delete `struct Replacement`, `impl Target`, `fn find`, `fn locate`. `Target` becomes:
```rust
/// 📍️ Where the images go, as it was when the import began.
#[derive(Clone)]
struct Target {
    seed: Vec<u8>,
    destination: Destination,
    point: Option<[f64; 2]>,
}
```
3. `Fill`: field `hash: semio_framework_hash::Sha256` → `name: AssetName`; `new` is:
```rust
    fn new(image: RasterImage) -> Self {
        let name = AssetName::new(image.width, image.height);
        let asset = DrawingImageAsset { width: image.width, height: image.height, samples: Default::default() };
        Self { image, asset, name }
    }
```
and `self.hash.update(run)` → `self.name.update(run)`.

4. `ImageFile::place` becomes:
```rust
    fn place(&self, fill: Fill, budget: &mut Budget) -> BatchFileOutput<DrawingMutation> {
        let asset = fill.name.finish();
        let size = [fill.asset.width, fill.asset.height];
        let pixels = budget.assets.insert(asset.clone()).then_some(fill.asset);
        let placed = place(&self.target.destination, pixels, Placement { layer: layer_identity(&self.target.seed, self.index), name: &self.name, asset, size, point: self.target.point, left: budget.right.map(|right| right + GAP), shift: self.accepted });
        budget.right = placed.right.or(budget.right);
        BatchFileOutput { mutations: placed.mutations, select: vec![placed.selected] }
    }
```
5. In `stream`, replace from `let extent = match parent.as_deref() {` through the `let target = …;` line by:
```rust
    let index = get("insertIndex").and_then(DslValue::as_u64).and_then(|index| usize::try_from(index).ok());
    let replace = text("replaceId");
    if replace.is_some() && !get("files").and_then(DslValue::as_array).is_some_and(|files| files.len() == 1) {
        return Err(refusal("drawing.import.replace-target"));
    }
    let destination = resolve(snapshot, parent, index, replace.as_deref()).map_err(refusal)?;
    let target = Target { seed: source.seed.as_bytes().to_vec(), destination, point };
```

### P4. Delete the dead route

- `I/🎟️reserved-image.rs`, `I/🎞️original-png.rs`, `I/🎞️original-jpeg.rs`, `I/🧪️tests/🦀️page-original-emission.rs`, `I/🧵️admission/📥️original-picker/` (mounted nowhere).
- `I/🧵️publication/` (Rust, TS twin, tests, `🎟️close`): replaced by `🧱️place`.
- `E/📦️packages`-level test command: draw `📦️packages/🟦️typescript/📜️script.ts:91` (`image-import`): replace `join(imported,"🧵️publication/🧪️tests/🟦️.ts")` by `join(imported,"🧱️place/🧪️tests/🔬️unit/🟦️.ts")`, and the typecheck list by `[join(imported,"🧱️place/🧪️tests/🔬️unit/🟦️.ts")]`.
- `E/🧾️bounded-commands/🦀️.rs` (shared; owner to be asked): remove field `picker_custody`, `fn picker_step`, the `if self.picker_custody` branch of `step`; `work_demands` returns `RetirementDemand{depth:1,..}`; `new(tool_id)`; at `:389` `|_| DrawingWindowCommandWork::new(tool_id)`.
- Not prepared: `🚪️io/🖼️image/🧬️blob` `draw_original_png`, `draw_original_jpeg` and `DrawBlobFlow` then have no user (io owner).

### Behaviour that changes, and tests

Picture ids are content names (re-picking the same file adds no asset); a single import without `insertIndex` appends with `index: None`; a too large index is clamped, not refused; destination refusals use the stream's notice codes; a replacement selects the replaced layer.

Edit `I/🧪️tests/🔬️unit/🦀️.rs` `replacing_an_image_keeps_the_layer_size_and_rescales_its_crop`: the second import takes `serde_json::from_value(fixture["cases"][4]["expected"].clone())` (another picture; the same one would keep `image_key`), and `assert!(second.interaction_writes.is_empty())` → `assert_eq!(second.interaction_writes.len(),1)`. Add `assert_eq!(emit.depends,semio_plugin::PublicationDependency::Additions)` to the completion arm of `I/🧵️admission/🧪️tests/🔬️unit/🦀️.rs`.

To run (not run): `I/🧱️place/🧪️tests/🔬️unit/{🦀️.rs,🟦️.ts}`, `I/🧪️tests/🔬️unit/{🦀️.rs,🟦️.ts}`, `I/🧵️admission/🧪️tests/🔬️unit/🦀️.rs`, `I/🧵️stream/🧪️tests/🔬️unit/🦀️.rs`, `E/🔀️rebase/🖼️images/🧪️tests/🔬️unit/🦀️.rs`.

## Assets under undo, EXIF orientation, dead code, route order (prepare-only session, 2026-12-23; nothing compiled or run)

`S` = draw `✳️any`, `E` = `S/✏️editor`, `I` = `E/🎮️commands/📥️import-image`, `ST` = `S/../🧱️structure/🧬️schema/🧬️mutations`, `SY` = `S/../🎨️style/🧬️schema/🧬️mutations`, `O` = `🧰️framework/🔨️modules/🔲️pixels/🖼️image`.

### Failures first

- **Today's undo corrupts a shared drawing.** Undo is a `Revert` transition: the store replays the log without the edit (`⚙️engine/📥️lifted/🏪️store/↩️supersede-undo-redo-and-backbone-pump/🦀️.rs`, `undo_lane_position`). Inverses are not applied, so `remove-image-asset`'s "still used" check never runs. B's import leaves the picture out when the drawing already holds it (`E/🔀️rebase/🦀️.rs:95`, `I/🧵️stream` `budget.assets`); after A's undo B's layer names a picture that is gone, and no diff checks that.
- **Two concurrent imports of one picture** (neither saw the other): the second `import-image-asset` is fatal "occupied" on replay.
- **Atomic groups do not exist yet and are capped** (answer of the multi-user agent, not checked by me): 2 MiB per group, 256 KiB per original message, today one edit per row. Inline samples pass that above roughly 0.5 megapixels (group) and 65,536 pixels (row). Importing photos into a shared drawing needs content references; nothing below fixes it. One emission = one edit = one group, no marker of ours.

### 1. Rule

1. Every edit that makes a layer show a picture **carries the picture** (within one edit, once). Edits are then self-contained: replay without any other edit still has the asset. No asset is removed by undo itself; replay simply no longer adds it when no remaining edit carries it. This is equal for all participants because it is a function of the log.
2. `import-image-asset` is **idempotent**: same id and content = no change (no message: a `Vigilant` merge policy rejects warnings and would drop the whole edit). Same id, other content stays fatal.
3. `remove-image-asset` is **remove if unused**: missing or shown by a layer = no change. Its inverse restores exactly what it removed (nothing if it removed nothing). `import`'s inverse stays: remove, only if the asset was absent at base.
4. `create-layer` and `update-image` refuse (`mutation.target-missing`) a layer whose picture is absent, so a copy of a withdrawn picture is dropped, never dangling.

Known limit, pinned in the fixture: applying **domain inverses** of both imports, owner first, leaves one unused asset. Undo (replay) does not.

Tests (new, language-agnostic, TDD: fail until the edits are in): `S/🧬️schema/🧬️mutations/🧪️tests/🔬️asset-replay/{🧫️fixtures/🔣️.json,🦀️.rs,🟦️.ts}`: 46 replay cases (every log order × withdrawn set, with copy and replacement), 8 inverse orders, 3 remove cases. TS covers the two asset twins only (`create-layer` has no TS twin; no third-party oracle for replay semantics).

Mount in `S/🧬️schema/🧬️mutations/🦀️.rs` after `mod tests;` (:321):
```rust
#[cfg(test)]
#[path = "🧪️tests/🔬️asset-replay/🦀️.rs"]
mod asset_replay_tests;
```

**R-a** `ST/📥️import-image-asset/🦠️mutation/🦀️.rs`, in `fn diff` replace `base.assets.get(&self.asset_id).is_some() || ` with nothing and, after the `if … {return …fatal…}` statement, add:
```rust
        match base.assets.get(&self.asset_id) {
            Some(held) if *held==self.asset => return protocol::MutationOutcome::empty(),
            Some(_) => return protocol::MutationOutcome::fatal("mutation.invariant","Image asset identity already names another picture",[self.asset_id.to_string_owner()]),
            None => {}
        }
```
**R-b** `ST/🗑️remove-image-asset/🦠️mutation/🦀️.rs`: replace the two `if` lines of `fn diff` and the `fn inverse` line; add the helper above the `MutationKind` impl:
```rust
/// 🔎️ Whether the asset is there and no layer shows it.
fn unused(base:&DrawingSnapshot,asset:&semio_framework_value::paged::PagedUtf8<{usize::MAX}>)->bool {
    base.assets.get(asset).is_some() && !semio_s_artifact_draw_drawing_model::flatten_drawing_layers(&base.layers).iter().any(|layer|semio_s_artifact_draw_drawing_model::layer_assets(layer).any(|key|*key==*asset))
}
```
```rust
        if !unused(base,&self.asset_id) {return protocol::MutationOutcome::empty();}
```
```rust
    fn inverse(&self,base:&DrawingSnapshot)->Result<Vec<Op>,semio_framework_value::ValueError> {Ok(base.assets.get(&self.asset_id).filter(|_|unused(base,&self.asset_id)).map(|asset|import_image_asset(self.asset_id.to_string_owner(),asset.clone())).into_iter().collect())}
```
**R-c** `ST/➕️create-layer/🔺️diff/🦀️.rs`: add beside `append_index`, and call before `let index = …`:
```rust
/// 🖼️ Whether the drawing holds every picture the new layer and its children show.
fn pictured(base: &DrawingSnapshot, node: &DrawingLayerNode) -> bool {
    semio_s_artifact_draw_drawing_model::layer_assets(node).all(|key| base.assets.get(key).is_some())
        && match node { DrawingLayerNode::Group(group) => (0..group.children.len()).filter_map(|at| group.children.get(at)).all(|child| pictured(base, child)), _ => true }
}
```
```rust
    if !pictured(base, &payload.layer) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("The picture of layer \"{}\" is not in the drawing.", new_id), [new_id.to_string()]);
    }
```
**R-d** `SY/🖼️update-image/🔺️diff/🦀️.rs`, after the finite-dimensions line:
```rust
    if base.assets.get(payload.image_key.as_str()).is_none() {return protocol::MutationOutcome::error("mutation.target-missing","The new picture is not in the drawing",[payload.layer_id.to_string_owner()]);}
```
(if `image_key` is paged, pass `&payload.image_key` as the other sites do). Check existing create-layer/update-image fixtures for image layers without an asset.

**R-e** TypeScript twins, same batch. `ST/📥️import-image-asset/🦠️mutation/🟦️.ts`: drop `Object.hasOwn(snapshot.assets,assetId)||` from the refusal and add after it:
```ts
  if(Object.hasOwn(snapshot.assets,assetId)){const held=snapshot.assets[assetId]!;if(held.width===asset.width&&held.height===asset.height&&held.samples.every((sample,at)=>sample.every((value,channel)=>value===asset.samples[at]![channel])))return {entries:{}};throw new Error("Image asset identity already names another picture / Bildkennung bezeichnet bereits ein anderes Bild");}
```
(return type `{entries:Record<string,DrawingImageAsset>}` already admits it). `ST/🗑️remove-image-asset/🦠️mutation/🟦️.ts`:
```ts
export function removeImageAssetDiff(snapshot:AssetDocument,mutation:RemoveImageAsset):{entries:Record<string,null>} {
  if(!Object.hasOwn(snapshot.assets,mutation.assetId))return {entries:{}};
  const pending=[...snapshot.layers];while(pending.length){const layer=pending.pop()!;if((layer.kind==="image"&&layer.imageKey===mutation.assetId)||(layer.kind==="trace"&&layer.sourceKey===mutation.assetId))return {entries:{}};if(layer.kind==="group")pending.push(...layer.children);}
  return {entries:{[mutation.assetId]:null}};
}
export function removeImageAssetInverse(snapshot:AssetDocument,mutation:RemoveImageAsset):ImportImageAsset|undefined {
  return Object.hasOwn(removeImageAssetDiff(snapshot,mutation).entries,mutation.assetId)?{assetId:mutation.assetId,asset:structuredClone(snapshot.assets[mutation.assetId]!)}:undefined;
}
```
`E/📋️clipboard/🧪️tests/🔬️unit/🟦️.ts`: :101 `inverse` → `inverse!` in `importImageAssetDiff(before,…)`; :102 the first `expect(()=>…).toThrow()` → `expect(importImageAssetDiff(actual,{assetId:"bitmap",asset}).entries).toEqual({});`.

**R-f** Stop leaving carried pictures out:
- `E/🔀️rebase/🦀️.rs`: delete the arm `DrawingMutation::ImportImageAsset(ImportImageAsset{asset_id,asset}) if current.assets.get(asset_id)==Some(asset)=>{}`, the then unused `ImportImageAsset` import, and in the docstring "an asset that is there with the same content is left out for this round, ". Shared fixture `E/🔀️rebase/🧫️fixtures/🔣️.json` rows `asset-same`, `asset-same-then-deleted`: `"skip"` → `"keep"` (owner: colour, export and view session).
- `E/🔀️rebase/🖼️images/🧪️tests/🔬️unit/🦀️.rs`, `apply`: replace the `assert!(…,"an asset is added once")` line and the insert by `match document.assets.get(&import.asset_id){Some(held)=>assert_eq!(held,&import.asset),None=>{document.assets.cold_insert(import.asset_id.clone(),import.asset.clone());}}`.
- P1 above (`I/🦀️.rs` `emission`): delete the `let held=…` line and pass `pixels.take()` instead of `(!held).then(||pixels.take()).flatten()`.
- P3 above (`I/🧵️stream`): in `stream`, delete the `let assets = …` line and write `let budget = Budget::default();` (the set only dedupes within the one edit). In `place/🦀️.rs` the docstring of `place` becomes "`pixels` is the asset to add, `None` when this import already carries it."
- The clipboard job and both PDF routes already push their assets; after R-a they stay correct.

### 5. Order (replaces "P-steps any time")

One batch: R-a to R-f **together with** P1 to P4 and the Settling edit. P2 (single-file route: `depends: Additions`, content names) must not go in before R-a: content names make equal pictures collide ("occupied") and R-f/undo would dangle.

### 2. EXIF orientation: rotate the samples at import

Judgement: lossless (decoded RGBA only is stored), one header walk plus an index mapping inside the copy loop that exists already, no extra raster, **no persisted field, no schema change**. Layer size, canvas and every export then agree. PDF import stays as is (PDF ignores EXIF). Once original files are kept (content refs), exports that embed the original derive the matrix from its bytes: still no field.

New: `O/🧭️orientation/🟦️.ts` with `🧪️tests/{🟦️.ts,🧫️fixtures/🔣️.json}` (all eight, broken rows, `sharp` oracle for JPEG and PNG eXIf); `I/🧪️tests/🔬️orientation/🟦️.ts` (TS admission against `sharp`; fails until X4). Existing Rust already has parsing, all eight and the `image` oracle.

**X1** `O/🧭️orientation/🦀️.rs` (also fixes a `usize` overflow that panics on wasm32 debug for a directory offset near `u32::MAX`):
- `let bytes: [u8; 2] = block.get(at..at + 2)?` → `block.get(at..at.checked_add(2)?)?`; the 4-byte twin likewise.
- in the PNG walk `let Some(header) = bytes.get(at..at + 8)` → `let Some(header) = at.checked_add(8).and_then(|stop| bytes.get(at..stop))`.
- add, and use both inside `apply_orientation` (its `(out_width, out_height)` and `(source_x, source_y)` matches go away):
```rust
/// 📐️ The upright extent of a stored `width` by `height` picture.
pub fn oriented_size(width: u32, height: u32, orientation: Orientation) -> (u32, u32) {
    match orientation {
        Orientation::Rotate90 | Orientation::Rotate270 | Orientation::Rotate90FlipHorizontal | Orientation::Rotate270FlipHorizontal => (height, width),
        _ => (width, height),
    }
}

/// 🎯️ The stored pixel shown at the upright pixel `(x, y)` of a stored `width` by `height` picture.
pub fn oriented_source(width: usize, height: usize, orientation: Orientation, x: usize, y: usize) -> (usize, usize) {
    match orientation {
        Orientation::NoTransforms => (x, y),
        Orientation::FlipHorizontal => (width - 1 - x, y),
        Orientation::Rotate180 => (width - 1 - x, height - 1 - y),
        Orientation::FlipVertical => (x, height - 1 - y),
        Orientation::Rotate90 => (y, height - 1 - x),
        Orientation::Rotate270 => (width - 1 - y, x),
        Orientation::Rotate90FlipHorizontal => (y, x),
        Orientation::Rotate270FlipHorizontal => (width - 1 - y, height - 1 - x),
    }
}
```
**X2** Re-export `oriented_size,oriented_source` beside `apply_orientation` in `O/🧱️raster/🦀️.rs`, `O/📥️decode/📦️packages/🦀️rust/🦀️.rs`, `🔲️pixels/🎞️codecs/📦️packages/🦀️rust/🦀️.rs`, `🔲️pixels/📦️packages/🦀️rust/🦀️.rs`.

**X3** `O/📥️decode/🦀️.rs` (each find text matches once):
- struct: `cancelled:bool,#[doc(hidden)] pub failed` → `cancelled:bool,exif:u8,#[doc(hidden)] pub failed`; constructor `cancelled:false,failed:None})` → `cancelled:false,exif:1,failed:None})`.
- `"decoder"=>{record(effect,1)?;` → `"decoder"=>{record(effect,1)?;self.exif=encoded_orientation(&self.bytes) as u8+1;`
- beside `pub fn cancel`:
```rust
 /// 🧭️ The orientation the source declares, known once the decoder has its bytes.
 pub fn orientation(&self)->Orientation{Orientation::from_exif(u16::from(self.exif)).unwrap_or_default()}
```
- TS twin `O/📥️decode/🟦️.ts`: `private exif:Orientation=1;`, in the `"decoder"` branch `this.exif=encodedOrientation(data);`, and `orientation():Orientation{return this.exif;}` (import from `../🧭️orientation/🟦️.ts`).
- Rust test to add in `O/📥️decode/🧪️tests/🦀️.rs`: for 1..=8, `ImageDecodeJob` over `png_with_orientation`/`jpeg_with_orientation` ends with `job.orientation()==Orientation::from_exif(exif)`; and every `broken` row of the new fixture gives `encoded_orientation == NoTransforms`.

**X4** Single-file admission `S/🚪️io/🖼️image/🦀️.rs` (imports `Orientation,oriented_size,oriented_source`): in phase 1, `let(width,height)=oriented_size(image.width,image.height,self.decoder.orientation());self.asset=Some(DrawingImageAsset{width,height,samples:Default::default()});`; in phase 2 keep `let at=self.samples*4;if at==image.pixels.len(){…}` and replace the source of the push by
```rust
  let width=asset.width as usize;let(x,y)=oriented_source(image.width as usize,image.height as usize,self.decoder.orientation(),self.samples%width,self.samples/width);let from=(y*image.width as usize+x)*4;
  asset.samples.push_reserved(image.pixels[from..from+4].try_into().unwrap())
```
TS `S/🚪️io/🖼️image/🟦️.ts`: the same with `orientedSize`/`orientedSource` and `this.decoder.orientation()`.

**X5** Stream consumer `I/🧵️stream/🦀️.rs`: `ImageFile` gets `orientation: Orientation`; set `self.orientation = encoded_orientation(&self.bytes);` before `Decoder::new(…)`; `Fill::new(image, self.orientation)`:
```rust
    fn new(image: RasterImage, orientation: Orientation) -> Self {
        let (width, height) = oriented_size(image.width, image.height, orientation);
        let name = AssetName::new(width, height);
        let asset = DrawingImageAsset { width, height, samples: Default::default() };
        Self { image, asset, name, orientation }
    }

    fn turn(&mut self) -> Result<bool, &'static str> {
        let (width, total) = (self.asset.width as usize, self.image.pixels.len() / 4);
        let from = self.asset.samples.len();
        let mut run = Vec::with_capacity(STEP_SAMPLES.min(total - from) * 4);
        for at in from..total.min(from + STEP_SAMPLES) {
            let (x, y) = oriented_source(self.image.width as usize, self.image.height as usize, self.orientation, at % width, at / width);
            let source = (y * self.image.width as usize + x) * 4;
            let sample: [u8; 4] = [self.image.pixels[source], self.image.pixels[source + 1], self.image.pixels[source + 2], self.image.pixels[source + 3]];
            self.asset.samples.try_push(sample).map_err(|_| DAMAGED)?;
            run.extend_from_slice(&sample);
        }
        self.name.update(&run);
        Ok(self.asset.samples.len() == total)
    }
```
The pixel limit needs no change (same count). Add to `I/🧵️stream/🧪️tests` one case: a 4×2 PNG tagged 6 places a 2×4 layer.

### 4. Dead code: delete in the same edit that brings the new path (P4, complete)

Mounted nowhere (checked by `#[path]`/`mod` search):

| Remove | What |
|---|---|
| `I/🎟️reserved-image.rs` | job, host-port flow, `DrawReservedImage` |
| `I/🎞️original-png.rs`, `I/🎞️original-jpeg.rs` | empty files |
| `I/🧪️tests/🦀️page-original-emission.rs` | its test, and the data it reads |
| `I/🧵️admission/📥️original-picker/` | `🦀️.rs`, `encoded-fixture.json` |
| `S/🚪️io/🖼️image/🧬️blob/` | whole folder: `🦀️.rs` (`draw_original_png`, `draw_original_jpeg`), `blob_flow`, `blob_owner`, `buffer`, `chain`, `compact_asset`, `cursor`, `page_retirement`, `page_transfer`, `port_close`, `receipt`, `root_text`. `S/🚪️io` has no `mod` for it |

Mounted, replaced by `🧱️place` (remove with P1 to P3):

| Remove | What |
|---|---|
| `I/🧵️publication/` | Rust, `🟦️.ts`, `🎟️close/`, `🧪️tests/` with fixtures |
| `I/🦀️.rs` | the `publication` mount and the old `publish` |
| `S/📦️packages/🟦️typescript/📜️script.ts:91` | publication test and typecheck entries → `🧱️place/🧪️tests/🔬️unit/🟦️.ts` |

`E/🧾️bounded-commands/🦀️.rs` (shared owner): struct field `picker_custody`; `new(tool_id,picker_custody)` → `new(tool_id)`; whole `impl … { fn picker_step }`; in `work_demands` keep only the `else` value; in `step` drop `if self.picker_custody{…}`; :389 `|_| DrawingWindowCommandWork::new(tool_id)`.

Keep: `S/🧬️schema/🖼️raster-blob` (the mounted scene raster cache reads it), `PICKER_BYTES` and `request_replacement` (live replacement picker), `I/🧪️tests/🧫️fixtures`.

## Rule for pictures of a PDF import (for `importPdf`; nothing compiled or run)

The same picture is stored once. The function is `import_image::place::AssetName` (`I/🧱️place/🦀️.rs`, mounted by P1):
`let mut name = AssetName::new(asset.width, asset.height); while !name.turn(&asset, NAME_STEP) {}` and `name.finish()` → `image-asset-<hex>`.
In a job, call `turn` once per step instead of the loop.

- **Within one import (safe now):** name every entry of `result.assets`; point each layer's `image_key` at the content name; emit one
  `ImportImageAsset` per distinct name. Ten pages with the same logo give one asset.
- **Across imports (only with or after R-a to R-f):** until "remove if unused" exists, two imports must not share a name, or undo and concurrent
  imports break. Until then suffix the content name with the import's own seed (`<name>-<seed>`), which keeps the rule above; after R-a to R-f
  drop the suffix and do not emit an asset the drawing already holds.

The name uses SHA-256 and is not a content-store digest; it goes away when assets become content references.
