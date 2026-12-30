# Slice B: attachments and picture samples in pieces

Patch: `3b-pdf-attachments-and-samples-in-pieces.patch` (91 files). Stacks on live + `../integrated/wave4.patch` + 1 + 2 + 3a-v2.
No live source was edited.

## What was checked
| Check | State |
| --- | --- |
| Patch applies on a fresh copy of the live files after wave4, 1, 2, 3a-v2 | proved (`git apply`, 2026-12-25) |
| Every changed Rust file parses (49, `rustc -Zparse-crate-root-only`), TypeScript (13, Node type stripping), JSON | proved |
| `📜️content-pieces-oracle.py` (hashlib digests, splitter written again in Python) and `📜️pieces-oracle.py` | proved, both pass |
| Types, borrow checking, any Rust test, any UI | not compiled, not run |

## Design
- `pending: Option<PdfPending { length, digest }>` on `PdfEmbeddedFile` and `PdfImage`, with every mirror (canonical encoder, SQLite tables, writers, readers and admission in Rust and TypeScript, JSON, proto, GraphQL, native JSON).
- Four operations, tags 64 to 67, 68 kinds: `append-attachment-data`, `truncate-attachment-data`, `append-image-samples`, `truncate-image-samples`. Append inverts to a truncate (tiny), truncate to one append of the cut piece. The last piece checks length and SHA-256.
- `in_pieces` splits `set-embedded-file`, `set-image` and their removals above 110,000 bytes. A large item set again is cut, removed and inserted at its old position. Large removals are emitted after every other operation of the edit. An item of at most one piece travels as before.
- Pending counts as absent: `encode_pdf_with` / `encode_pdf_forgetting` drop it (export, and print through the file), native save declines (`stdio.pdf.save-declined-incomplete`), signing refuses, attachment download refuses (`stdio.pdf.content-incomplete`), image extraction skips it. The signing file is mounted by no module (as in 3a-v2).
- Visible state, English and German: "content incomplete" / "Inhalt unvollständig" on the attachment row, on the canvas over a painted incomplete picture, in the text layer, and in a new "Incomplete content" section of the Attachments window listing incomplete pictures and objects (the torn objects of 3a-v2 too) with Remove. Removal reuses `set-resource-detail` (`image.remove`, new field) and `set-indirect-object` with an empty name; no new action.

## What is stored, and the limits
- A picked PNG or JPEG is **not** stored as samples. The paged picker route (unchanged) keeps the original file in 32 KiB objects and `PdfImage.body` is a reference to them; each operation was already small. Its limits are the existing ones: file 7,680 KiB, PNG 24 MP (non-interlaced) or 262,144 px (other PNG), JPEG 64 MP.
- Raw samples in `PdfImage` come from the inline PNG route (at most 4,096 px), from opened files (DeviceGray/RGB 8-bit above 256 KiB are already references; other colour spaces and depths stay inline at any size) and from copies and merges of those. Slice B is what lets these be added, changed, renamed and deleted above about 120 KiB.
- Attachment: 8 MiB (`MAX_ATTACHMENT_BYTES`, was 16 MiB); above it the notice `stdio.pdf.attachment-too-large`.
- Edit bound (inferred from `CANONICAL_EDIT_MAXIMUM_BYTES` = 16 MiB with bytes as base64, not measured): adding or removing up to about 11 MiB of samples fits; replacing or renaming a large item, or changing one field of it (attachment description, image interpolate), rewrites its bytes and fits up to about 5.9 MiB. So the description of an attachment above about 5.9 MiB cannot be changed: refused with `mutation.too-large`. A separate `set-attachment-description` / `set-image-attributes` pair would remove that.
- Guest memory (estimate, unmeasured): an 8 MiB attachment needs the data URL (11 MiB), a few copies of the bytes and one snapshot clone per operation, well under 512 MB. The 77 clones make it quadratic in time.

## Still needed or refused
- **Attaching through the UI above about 48 KiB still fails** until the raw media route for picked files lands: the data URL reaches the guest as a command bounded at 65,536 bytes (`../large-edits/REPORT.md`). That route should emit `set-embedded-file` with all bytes and pass it through `in_pieces`.
- SVG page export and printing draw the grey placeholder box for a painted incomplete picture instead of nothing. Normal edit order never paints one (paint follows the last piece, removal of the paint precedes the cuts).
- An incomplete item made by an interrupted rewrite is not repaired automatically; delete it, or reload.

## Tests written (not run)
`🧬️schema/🧬️mutations/🧪️tests/🔬️unit`: corpus `🗂️content-pieces.json` (operation names, digests); 1 MiB and 8 MiB attachment and 3 MiB raw picture, undo, redo, removal, export bytes equal, every operation plus inverse under 255 KiB; every cut of insertion and removal (export equals the export without the item, delete and undo); wrong offset and wrong digest refused. The 8 MiB case may be slow in a debug build.
Missing: a PNG file taken through the picker route, an export oracle with a third-party PDF reader, laws for the panel, canvas and text-layer labels.

## Regenerate after merging
`repo run @semio-tech/dsl-derive-rs:generate-schema-index` (the four lines in `🗂️schema-document-index/✏️s/🔌️plugins/🗄️stdio.json` are added by hand in the patch; `check-schema-index` verifies). Also regenerate the schema catalog as for 3a-v2.
