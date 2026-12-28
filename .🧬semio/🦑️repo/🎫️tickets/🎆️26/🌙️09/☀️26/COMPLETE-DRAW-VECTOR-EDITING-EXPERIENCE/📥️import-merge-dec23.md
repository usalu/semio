# 📥️ Document import and export routes: theirs, ours, result (2026-12-23)

"Theirs" is what g1-m21 and g1-m17 mounted in the tree. "Ours" is what our unapplied lists wanted to add. Theirs stays; ours sits on it as list edits. Nothing was compiled or run, and the tree was only changed in four unmounted serializers of ours.

## Check

`check-all-plans.py`: no miss for `eps-export`, `export-route`, `pdf-import` or their dependants (`colour-interface`, `notices-5-9`, `stream-mount`, `view-features`), no duplicate `pdf` mount, fixtures parse, German texts pass.

Misses left in the joint check belong to other sources: the `split-crates` script (`no mount of import_svg`), `list-operations`, `multi-user-wide`, `blob-reference-type`, `picture-original`, `blob-hub-checks`, `blob-byte-transfer`.

## Import

| format | theirs | ours | result |
|---|---|---|---|
| SVG | `importDocument`, stepped job, replaces the drawing | `importSvg` (since replaced by theirs) | theirs |
| JSON | `importDocument` | none | theirs |
| DXF, DWG, text | `importDocument`, one step, through the semio drawing hub | none | theirs; not registered on the io route |
| PDF | `importDocument`, PDF 1.4 dialect, stdio 1.7 decoder, one step, all pages stacked, optional content as layers | `importPdf` (insert) and `openPdf` (replace), 1.7 dialect, resumable job | theirs; plus an "encrypted" notice and the io route registration |

## Export

| format | theirs | ours | result |
|---|---|---|---|
| SVG, PDF, PNG, JSON | owned job; borrowed route runs it to completion (`export_inline`) | same job | theirs, unchanged |
| DXF, DWG, TXT | owned job, loss warnings per kind (`📉️losses`) | none | theirs, unchanged |
| EPS | none | writer and serializer | ours added to their job, `export_inline` and losses |
| JPEG, WebP, GIF | none | codecs, several scales as one ZIP, quality, dithering, panel section | ours added to their job, `export_inline` and losses |

## `pdf-import`: 44 edits replaced by 7

Dropped (superseded or without a user): Cargo rows of the read and command crates, the 1.7 `pdf` mount, identity kind `Pdf`, commands `importPdf` and `openPdf` with job factory, proofs, manifest rows, argument helpers, `drawing.import.pdf-*` notices, command laws, prelude and canvas law.

Merged into their design:
1. A protected file answers `drawing.import.encrypted` (EN, DE) instead of "unreadable".
2. Their `PdfIntoDraw` is registered on the io route (Rust registry, `🟦️.ts`, parity fixture; the fixture's "unsupported" PDF row goes).
3. The dead `importPdf` arm of `🔀️rebase` goes.

What theirs still lacks compared with ours:
- Insert into the open drawing (page box as clip mask, position, parent, one undo step); theirs replaces the drawing and is not an undoable edit.
- Page choice (`pages`), several files per drop.
- Images, gradients and shadings, tiling patterns, clipping paths and soft masks (theirs counts them as left out).
- Text as glyph outlines; theirs keeps text and falls back to the Anta font.
- Limits for operators, segments, pixels and layers per import; theirs has 16 MB and 65536 nodes.
- Streaming and resumable decoding with progress and cancellation; every non-SVG format runs in one blocking step, against the repository rules.
- Password entry; notices per kind with singular and plural, and io diagnostics with a code per kind.

Ours stays unmounted: `🧩️deserializers/…/📖️pdf/🔖️1.7` (with `📄️document`), `🎮️commands/📥️import-pdf`, `🎮️commands/📂️open-pdf`. The way to close the gaps is to move that pipeline under their 1.4 `pdf` module and `importDocument`, which is a port and not a list edit. Other lists still edit these unmounted files; that changes no build.

## `eps-export`: re-anchored and extended

- `scope_geometry` mounts beside their `mod writer_work`.
- The manifest now builds the format options from `DRAWING_EXPORT_STDIO_KINDS`. The tree names that constant and defines it nowhere (also not in `HEAD`), so draw does not compile there today. The list defines it in the model schema; `export-route` adds its three formats. Labels are the upper-case format names, so "EPS (PostScript)" and "WebP (lossless)" are gone.
- EPS gets the document title (owned and borrowed), the `document-identity` loss and text output in `export_inline`.
- TypeScript registry row moved to the end of the list and added to the parity fixture, which the old edits missed.

## `export-route`: re-anchored and extended

- Field and constructor anchors follow their borrowed or owned producer (`'a`, `read`).
- Loss warnings cover JPEG, WebP and GIF.
- Registry rows and parity fixture rows appended at the end.
- Format options come from the constant above.

Still open there, unchanged: WebP and GIF above 4,194,304 pixels and PNG and JPEG above 67,108,864 pixels need the painter's bands.

## Unmounted modules changed

The EPS, JPEG, WebP and GIF serializers called `crate::owned_only_refusal`, which their export crate does not have. They now call `export_inline` like their PNG and PDF serializers.

## Seen in their tree, not changed

- `🚪️io/🧪️tests/🔬️unit` (`declared_export_rows_run_only_through_owned_factories`) expects the borrowed PDF, SVG and PNG routes to refuse; their serializers now produce bytes.

## Blob lists

- Failure: theirs is half built. `👷️worker/🫧️blob-transfer` and `📁️folder/🫧️images` import `📡️replication/🎮️mutation/🔗️stored-link/🟦️.ts`, which is not in this tree.
- Failure: our one-level byte tree (`🗃️byte-reference`, `ByteTreeJob`, `ByteReference::chunks`, `root_hex`, `from_root_hex`) is superseded by theirs (`🧱️byte-reference`) but still used by draw fonts, `picture-original`, `shipped-roots`, the on-demand font and import-image tests and MCP `📒️audit/🖼️pictures`. Their Rust no longer compiles after the lists (`protocol::ByteTreeJob` is not exported), and their roots differ for every file. Theirs has no TypeScript writer. The folder stays until they are ported.
- Theirs: `StoredReference`, `ByteReference`, document `BlobReference {root, byteSize, mediaType}`, line codec, `references()`, multi-level byte tree, causal codecs, browser upload and fetch of byte files.
- Theirs lacks: limits, ledger and visibility on the hub; hub admission of byte files (they pass unchecked today); byte files in the Rust engine and the native actor.
- `blob-reference-type`: type, codec, wiring edits dropped. Left: mount limits (now `🧯️blob-limits`, from `🫧️blob-reference`), its export and schema index, 100 megapixel tile bound.
- `blob-hub-checks`: re-anchored on their hub file and types; byte files walked with `byte_links`.
- `blob-byte-transfer`: browser edits dropped; Rust engine and actor re-anchored with `StoredLink`, the twin their TypeScript names.
- `picture-original` 3, `picture-asset` 6 and 10: re-anchored on `StoredReference`. `shipped-roots`: applies, open note added.
