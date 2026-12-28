# 📥️ PDF import for draw (feature 146), phase A done, phase B to apply

> Superseded on 2026-12-23 by the peers' `importDocument`: `importPdf` and `openPdf` are not mounted, and `🧾️edits/pdf-import.json` now holds only the additions listed in `📥️import-merge-dec23.md`. Sections "Two commands" and "Phase B edits" below describe the dropped plan.

## Open, unverified, limits
- Rust is **not compiled** (no rustfmt; bracket balance only). TypeScript was not run with `repo test-file` or type-checked. A hand harness under Bun (test copied to scratch with a `bun:test` shim) gave 34/34 ok. Command, admission and stdio mapper never ran.
- Insert command `importPdf` is **written** (unmounted). Its `media_clipboard` args go into the manifest together with the command itself in phase B (section 6), not before: an argument for a command that is not mounted would route files to nothing. The picker passes the 16 MiB limit, so the host refuses a larger file by name before reading it.
- A drop of several files is one job and one emission (one undo step); no tool transaction. The command still takes one `payload`: `import_pdf::files` / `pdfFiles` is the only adapter to change when the multi-file argument shape is decided. Releasing a reader between files calls the close helper from a normal `step` turn: unverified.
- The bounded reader is `build_pdf_natural_decode`, driven by `advance(cx)` in the command job (the PDF editor's page import does the same). It refuses some valid file structures (`drawing.import.pdf-structure`); there is no blocking fallback. It lifts **all** pages, not just the chosen one. Files up to 4096 bytes decode in one turn.
- Bounded per turn: 64 KiB of base64. Not bounded: one image resolve or font codec build during page mapping is one turn each, and `plan_pdf_insert` is one turn per file over at most 4000 layers. Whether the job's retained grant lets the reader allocate what it asks for is unverified.
- Limits: 16 MiB per file (the ceiling `stdio.pdf` declares, `PDF_PAGED_NATURAL_SOURCE_MAXIMUM_BYTES`); per drop 8 files, 32 MiB (one file held at a time), and the 4000 layers, 1M operators, 2M segments and 16M image pixels are shared by the list. The argument strings stay in the command until the job ends. When the adapter takes several files, `DRAWING_PDF_RAW_BYTES` must grow to about 44.8 MB.
- Unverified against stdio (the Rust byte test decides): optional content names in `properties`, Helvetica glyph outlines, `TR`/`HT`/`BG`/`UCR` arriving in `PdfExtGState.extra`.
- Approximations, all counted by kind: soft and encoded masks, tiling patterns, mesh shadings, shading extend/bbox, off-centre radial gradients, PostScript tint functions, JPX/CCITT/JBIG2, Type 3 and outline-less fonts, vertical and invisible text, text clip, annotations, knockout, overprint, OCMD, groups nested beyond 30, and every non-default rendering intent, flatness, smoothness, stroke adjustment, alpha-is-shape, transfer, halftone, black generation, undercolour removal, `Matte`, text knockout, isolated page group. DeviceCMYK uses `1 - min(1, c + k)`.

## Route chosen for large files
The natural-file action route (`file_action_stream`) avoids base64 but `NaturalFileStream::finish` gets no `StepContext`, so the controlled reader cannot run there and decoding would block. The command job gets a `StepContext`, so it keeps the `dataUrl` payload, decodes base64 in chunks, reads with the controlled reader, maps the page resumably (`PdfPageMapping`) and interprets (`PdfImportJob`). Progress stages `pdf-open`, `pdf-read`, `pdf-page`, `pdf-layers`; cancel stops between turns, publishes nothing and `close_step` retires the reader. With several files the preview says "File 2 of 3" / "Datei 2 von 3". No stdio or framework change. A later framework hook for a controlled decoder per file action could drop the base64 step.

## Two commands
`importPdf` inserts, `openPdf` replaces. A mode argument would put the destructive flag, one label and one media port on both, and a dropped file must never replace.

Insert: group `{root}` named after the document, clip mask = page box, centred on `x`,`y` (else origin), parent = `parentId`, else the single selected visible unlocked unmasked group, else root; assets first, then `CreateLayer` (shell and children above 1024 layers). One file: the pages of `pages`, side by side; without it the first. Several files: the first page of each, shifted `24·n`. All groups selected, one emission. A failed page or file is left out and named; if all fail nothing is published. `openPdf` takes `page`.

## Needed from the media route
- Dispatch `importPdf` with `{payload: dataUrl, name?, x?, y?}` (accepted today).
- For several files of one drop: one dispatch with the ordered files. Tell us the argument shape; only the adapter, its schema, `validate`, the picker args and `DRAWING_PDF_RAW_BYTES` change.

## Notices
`pdf_import_notice` and the batch return a `LocalizedLabel` (TypeScript `{en, de}`), singular and plural. `Effect::Notify` takes one string, so the admission resolves it with the view's locale and terminology; without a view it sends both languages.

## Files (all unmounted)
- `S/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/🦀️.rs` (`PdfIntoDraw`)
- `…/📄️document/`: `🦀️.rs`, `🟦️.ts`; `📜️program/`, `🎨️paint/`, `🖼️image/`, `📢️report/`, `📥️insert/`, `📚️batch/` (`🦀️.rs` + `🟦️.ts`); `🔗️stdio/🦀️.rs`; `🧬️schema/🔣️.json`; `🧪️tests/`
- `E/🎮️commands/📥️import-pdf/` (`🦀️.rs`, `🟦️.ts`, `🧵️admission/🦀️.rs`, `🧬️schema/🔣️.json`)
- `E/🎮️commands/📂️open-pdf/` (`🦀️.rs`, `🟦️.ts`, `🧬️schema/🔣️.json`)

## Phase B edits
Pages are chosen by the argument `pages` (`📄️plan-pdf-pages.md`); pictures are stored once per import and need step P1 of `📚️plan-batch-files.md` first. The exact edits are `🧾️edits/pdf-import.json` (44, after `export-route`); below only the reasons. `python3 -I -B check-all-plans.py` applies them in memory without a failed find; some need `german-spelling` and `regions` first. Nothing was compiled.

### 1. Cargo
The read crate gets the stdio PDF reader, `semio-ui-locale` for the notices and `serde` for its tests; the command crate gets the reader and `semio-framework-hash`. Assumed: `build_pdf_natural_decode` is exported through the stdio facade.

### 2. Mount
The deserializer mounts before `svg` in the import tree.

### 3. Identity kind `Pdf`
`PdfIntoDraw` commits identities of its own kind. Appended last: the binary tag (10) is the order. Identity fixtures elsewhere that close over `imageAsset` were not searched.

### 4. Dialect registration
Rows are appended at the end so `mismatches[].index` of the parity fixture keeps its meaning. Assumed: `sniffs` is true as for SVG; an import needs no capability row in `definition()`.

### 5. Commands `importPdf`, `openPdf`
Both rows go directly below the `textEditCancel` line (`🧾️edits/README.md`): row order is the binary number. `⌨️command-laws` zips its two lists with that order, so its rows go below the `TextEditCancel` entries; every plan that adds a command must do the same there, else the zip disagrees.

### 6. Manifest
`importImage` stays the first media port, so `importPdf` is declared after it. `openPdf` replaces the drawing and is therefore destructive. The page argument is a plain number; the range is refused by the command.

### 7. Fault texts
One row per refusal code, EN and DE, before `drawing.import.svg-size`.

### 8. Closed test lists
Command laws, prelude and one canvas law (`openPdf` asks for a file and publishes one load, `importPdf` adds to the drawing). Afterwards run descriptor parity, the `📄️document` tests (also `📑️pages`), the read crate, command laws and canvas laws.

## 2026-12-24: the pipeline under `importDocument` (`pdf-import-port`)

One route: `importDocument` reads a PDF through the 1.7 pipeline (`📥️import-document/🧵️admission/📖️pdf`) and adds the chosen pages to the open drawing in one edit; SVG, DXF, DWG, text and JSON replace the drawing as before. `importPdf`, `openPdf`, the paged multi-file stream and the 1.7 io deserializer are removed. The headless io route keeps the one-step 1.4 reader until `pdf-one-reader`.

Still to do when `picture-asset` lands (assets stop holding samples): `📄️document/🦀️.rs` (builds `DrawingImageAsset {width,height,samples}`) and `📥️import-document/🖼️pictures` (names by samples).

Not proven: nothing was compiled, and the 1.7 pipeline has never been compiled at all. Undo and notices in the running editor are untested. Cancellation is covered only at the batch level. Hand run under Node on a copy with both lists applied: route cases against PDF.js 9 of 9, kept text 1 of 1, pipeline unit test 41 of 41, held files 6 of 6, dialog text 1 of 1.

Read in the source: a protected file comes back as `natural-file.secret-rejected` (stepped reader) or `pdf: unsupported: …` (whole-file reader); both are shown as protected. A damaged file makes the stepped reader ask for the reference reader, so the job then reads it whole in one turn (not cancellable). A file with only an owner password opens. 

## The page question

`Import Drawing File` opens the picker at once. The host keeps a file a person picked or dropped, by reference (`heldFile`, a hidden argument the command declares), so the bytes travel once, with the first dispatch. A PDF of several pages with such a reference and no `pages` asks in the declared dialog `importPdfPages` (`Effect::OpenDialog`); its starting values are the reference, the page count and the place, never the content. Submitting checks the entry against the page count, then asks the host for the held file, which opens no picker. A call by an agent or a script carries no reference and is never asked: first page, notice naming the rest.

The reference is released: when the file is handed back, when the dialog is cancelled, when the document closes, after ten minutes, and when the same document picks another file. A released reference makes the host open the picker again. The React shell keeps the browser `File` (no bytes copied); the wgpu shell keeps one copy of the text it dispatches.

Framework, in the same list: `HeldFiles` (`🛂️manifest/🧱️app-surface/🫴️held-files`, TypeScript twin in `🛠️ShellHelpers/🫴️held-files`, shared fixture) and `{key}` in a dialog's body filled from its starting values (`dialog_text` / `dialogTextV1`). No third-party comparison for these two.

## `pdf-one-reader` (last list)

The io route (`PdfIntoDraw`, `drawing_from_file`) reads every page through the 1.7 pipeline with text kept as text. Added to the pipeline for that: editable text instead of outlines (`keeping_text`), the source font family when the catalogue has it, spaces for wide gaps.

What the old reader did differently, and stays different:
- Optional content becomes named groups inside each page group (and hidden ones stay hidden) instead of top-level layers.
- A page past the object limit, or unreadable, is left out whole instead of being cut at the limit; the notice says `pages left out` in EN and DE.
- Font text whose family the catalogue has is no longer counted as replaced.

