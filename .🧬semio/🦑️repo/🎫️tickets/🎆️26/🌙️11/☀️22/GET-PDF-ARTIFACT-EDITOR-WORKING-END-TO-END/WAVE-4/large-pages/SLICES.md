# Patch 3: large bytes as several operations in one edit

## Stacking order
1. live tree
2. `../integrated/wave4.patch`
3. `1-shared-refuse-oversize-edit.patch` (v2, Note carries it in its own set)
4. `2-pdf-announce-in-batches.patch`
5. `3a-v2-pdf-large-objects-in-pieces.patch` (replaces `3a-pdf-large-objects-in-pieces.patch`; apply one of the two, never both)
6. `3b-pdf-attachments-and-samples-in-pieces.patch` (slice B, `SLICE-B.md`)
7. `3c-*.patch` (heavy pages, separate agent)

Nothing is compiled or run.

## Slice A, built: `3a-v2-pdf-large-objects-in-pieces.patch` (42 files)
Covers JPEG streams, embedded font programs and merged objects (all are stream objects).
- `append-stream-bytes {id, offset, bytes}` and `truncate-stream-bytes {id, length}`, inverses of each other (tags 62, 63; 64 kinds).
- An incomplete stream carries `/SemioPending {Length, Digest}`; the piece that completes it verifies SHA-256 and removes the entry. `offset` refuses a piece made against another state (second tab).
- `in_pieces` (mutations aggregate, 110,000 bytes per piece) rewrites `insert-object`, `remove-object` and `set-object-value` at the handle, reduce, image-import and authoring emit sites.
- `encode_pdf_with` and `encode_pdf_forgetting` drop pending objects.
- Tests written: piece vectors with a hashlib oracle (3 cases pass), 600 KiB, 1 MiB and 3 MiB insert/undo/redo/remove byte-exact with every operation plus inverse under 255 KiB, export of a torn document equals the export without it.
- Checked: parse, JSON, oracle, applies on the base. Regenerate the schema catalog after merging.

### v2 against v1
- Native (incremental) save declines while an object is pending: new cause `stdio.pdf.save-declined-incomplete`, English and German. It writes nothing, so no pending byte can reach a file; it does not write the file without the object.
- Signing: the editor's signing action refuses with `stdio.pdf.sign-incomplete`. Its file (`✏️editor/🖼️page/🔏️signatures/🖊️signing`) is mounted by no module today, so this is neither compiled nor tested; the signing module signs saved bytes, which come from the filtered encoder.
- Object removals are now emitted after every other operation of the edit, so a reference dropped in the same edit is gone before the first cut.

### Removal paths (all emitters of `remove-object` in the editor)
| Path | Law |
| --- | --- |
| object editor, empty name (`🎨️resource-edits`) | `every_removal_path_marks_before_it_cuts` |
| details pane, `/objects/<n>` removal | same law |
| replacement of a heavy object by `set-object-value` | same law |
| mixed edit with another change | `a_reference_is_dropped_before_the_object_is_cut` |

Removing an image, font or attachment does not remove any object, so no other path cuts bytes. The two raw paths delete the object the person named even while something still refers to it; the first cut marks it, so every prefix is either whole or excluded from files.

Torn state in a peer: references are written after an object's last piece, so an unfinished insert shows nothing and is not exported; it is an invisible leftover until that peer loads a full archive. No placeholder exists for it.

## Slice B, built: see `SLICE-B.md`
The inventory it was built from:
- Fields: `pending: Option<{length, digest}>` on `PdfEmbeddedFile` (`📸️snapshot/📐️model/📄️document-metadata`) and `PdfImage` (`📐️model/🖼️xobjects`). `PdfImage` also has `extra` dictionary entries; `PdfEmbeddedFile` has none.
- Hand-written mirrors: `📸️snapshot/🌱️value/🧵️canonical` (manual `Tree` impl for the embedded file), `🚪️io/🪶️sqlite/📸️snapshot` (`📇️metadata` `read_file`, `🖼️resource` image reader, writers, `🗄️.sql`, TypeScript), snapshot schema JSON, proto, GraphQL, TypeScript.
- Struct literals that must name the new field: lift, graph projection, image builders, editor attachment and image paths, several tests (search `PdfEmbeddedFile {` and `PdfImage {`).
- Mutations: append and truncate for file bytes and for image samples; splitter arms for `set-embedded-file`, `remove-embedded-file`, `set-image`, `remove-image`.
- Export, incremental save and signing exclude pending files and images; the placeholder is selectable and deletable with an English and German "content incomplete" label.

## Slice C: heavy pages (separate agent, `3c-*.patch`)
No new operation: mark with `set-page-attributes`, move content with `set-page-content` splices, unmark last; delete in reverse. Open before building: a marked page must be left out of export, printout, text, outline, search and signature, including the links that address pages by index. Until then page delete and duplicate above about 255 KiB are refused.

## Limits
8 MiB staged image media; 16 MiB canonical edit (bytes as base64, about 11 MiB); history 64 MiB; about 1 MiB unacknowledged per burst. Picked bytes reach the guest as staged media (images) or 32 KiB file-import chunks of a data URL, not as one command above 65,536 bytes.

## Slice B names (announced by the slice B agent; patch `3b-pdf-attachments-and-samples-in-pieces.patch`, built, tags 64 to 67)
Module `semio_s_artifact_stdio_pdf_mut_family_8::standards::v1_7::subsets::base::schema::mutations`.

| kind | Rust variant | payload (`PdfMutation::X(x::X {..})`) | tag |
| --- | --- | --- | --- |
| `append-attachment-data` | `AppendAttachmentData` | `id: String, offset: usize, bytes: Vec<u8>` | after 3a-v2's 63 |
| `truncate-attachment-data` | `TruncateAttachmentData` | `id: String, length: usize` | |
| `append-image-samples` | `AppendImageSamples` | `id: String, offset: usize, bytes: Vec<u8>` | |
| `truncate-image-samples` | `TruncateImageSamples` | `id: String, length: usize` | |

`id` is `PdfEmbeddedFile.id` / `PdfImage.id`. New field on both: `pending: Option<PdfPending { length: usize, digest: Vec<u8> }>` (SHA-256).
Callers do not build pieces by hand: emit the ordinary `set-embedded-file` / `set-image` with all bytes and pass the edit through
`in_pieces(snapshot: &PdfSnapshot, mutations: Vec<PdfMutation>, PDF_PIECE_BYTES) -> Vec<PdfMutation>` (110,000 bytes per piece), as 3a-v2 does for streams.

## Slice C, built: `3c-pdf-heavy-pages-in-pieces.patch` (report `SLICE-C.md`)
Replaces the plan in the section above. Stacks on 3a-v2; after 3b use `3c-after-3b-pdf-heavy-pages-in-pieces.patch` instead. Files shared with 3b: `💾️native-save/🧱️program.rs`, `🖼️page/📤️export`, `🔏️signatures/🖊️signing`, `🚪️io/📤️export/🧬️encode-and-reconcile`, `🧬️schema/📸️snapshot/🦀️.rs`, `🧬️schema/🧬️mutations/🦀️.rs` and its unit tests. Not compiled or run.

## Patch 4 (independent)
`4-shared-local-burst-is-not-refused.patch` is TypeScript only (worker and its law); apply it at any position. See `BURST.md`.
