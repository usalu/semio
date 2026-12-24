# Underlays: contract for the implementation (2026-12-22)

S = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, E = `S/✏️editor`. Work only in the copy `~/.frz/underlay`; baseline `~/.frz/underlay-base`.

## 1. Records (schema first)

Two collections of `ModelSnapshot`, both optional when empty, appended after `groups`.

`underlay_files: map key -> UnderlayFile`. The key is `sha256` of the canonical content, lower hex: content is stored once and shared by reference.

    UnderlayFile { content: UnderlayContent }
    UnderlayContent =
      Drawing { unit_metres?: f64, step: f64, offset: Point2, bounds: UnderlayBox, layers: [UnderlayLayer] }
      Picture { media_type: "image/png" | "image/jpeg", width: u32, height: u32, data: base64 }
    UnderlayLayer { name, segments: u32, paths: base64 }
    UnderlayBox { min: Point2, max: Point2 }

`paths` is a byte string: per path `varint(points << 1 | closed)`, then per point two zigzag varints, the difference to the previous point of the layer in steps (the first point against 0). A point is `offset + step * integer`. `step` is a power of ten, at most 1e-7 of the larger side.
`offset` is 0 unless the file origin is farther from the drawing than ten times its size; then it is the lower left corner of the drawing. So a georeferenced file lands in view.

`underlays: map id -> Underlay`

    Underlay { name, file: key, source: file name, on: AnnotationHost, position: Point2, rotation: f64 (radians, ccw), scale: f64 (metres per file unit, or per pixel), opacity: f64 (0.05..1), visible: bool, locked: bool, order: i32, hidden_layers: [String] }

File space is y up: a picture has its lower left corner at 0,0. World = position + R(rotation) * scale * (point - offset). `on` is Storey (every plan of it) or View (plan coordinates, or u,z of a section or elevation).

Rules: `file` exists; the host exists and is no camera view; scale > 0. A file without a user is allowed between two mutations of one gesture, never left behind by a delete.

### Rust types
In `S/🧬️schema/📸️snapshot/📐️geometry-values` (next to `AnnotationHost`, same derives): `UnderlayBox { min: Point2, max: Point2 }`, `UnderlayLayer { name: String, segments: u32, paths: String }`,

    enum UnderlayContent {
        Drawing { unit_metres: Option<f64>, step: f64, offset: Point2, bounds: UnderlayBox, layers: Vec<UnderlayLayer> },
        Picture { media_type: String, width: u32, height: u32, data: String },
    }

In `S/🧬️schema/📸️snapshot/🧱️entities`: `UnderlayFile { content: UnderlayContent }` and

    struct Underlay { name: String, file: String, source: String, on: AnnotationHost, position: Point2, rotation: f64, scale: f64, opacity: f64, visible: bool, locked: bool, order: i32, hidden_layers: Vec<String> }

`UnderlayContent` JSON is externally tagged like `AnnotationHost`. Field case follows the neighbouring records.
Checksum text: `drawing` or `picture`, then each field on its own line in the order above (numbers in shortest round-trip form, an absent unit as `-`, a point as `x y`, a layer as `name`, `segments`, `paths`); `sha256_hex` of `🧰️framework/🔨️modules/🔏️hash`.

## 2. Mutations (crate `semio-s-artifact-bim-model-mut-any-193`)

| Leaf | Tag | Payload | Rule |
| --- | --- | --- | --- |
| `create-underlay-file` | 25012 | id, underlay_file | id equals the checksum of the content, else `Invariant`; present already: `DuplicateId` |
| `delete-underlay-file` | 25013 | id | refused `TargetReferenced` while an underlay uses it |
| `create-underlay` | 25014 | id, underlay | rules above, `TargetMissing` for file or host |
| `set-underlay` | 25015 | id, name?, file?, source?, position?, rotation?, scale?, opacity?, visible?, locked?, order?, hidden_layers? | on a locked underlay position, rotation and scale are refused (`Invariant`) unless the payload unlocks it; no change: `NoOp` |
| `delete-underlay` | 25016 | id | through the shared cascade |

Cascade (`🌊️cascade`): `underlay_files` before `underlays` in `removal!`; a removed storey or view takes its underlays; a file whose last user leaves goes with it. `🔙️cascade-restore` recreates both through the macro.
Import is one gesture of `create-underlay-file` (only when absent) and `create-underlay`; replace is `create-underlay-file`, `set-underlay { file, source }` and `delete-underlay-file` when the old one has no user left.

## 3. Drawing: bitmap tiles

Measured in the built-in browser: stroking 20,000 segments costs 85 ms a repaint, 100,000 over 1 s, a bitmap 1 to 2 ms. The canvas host repaints everything on each overlay change. So the plan and section windows never receive underlay vectors.

- The guest rasterises the drawing into 512 px tiles in FILE coordinates at power-of-two levels, found through a spatial grid, encoded as 4 bit PNG with alpha. Tiles are keyed by file, hidden layers, level, column and row. Moving, turning and fading reuse them.
- Level: 1.2 to 2.4 tile pixels per screen pixel. The visible area plus one tile on each side is sent; the camera is known 120 ms after it rests.
- A picture is one image record with its own bytes.
- Fading is one compositing group per underlay. Records come first, below all linework, by (order, id).
- During a drag the overlay lane replaces the records by id with the new transform.

## 4. Snapping
New kinds: `TraceEnd` (after Face, before Underlay) and `TraceLine` (after TraceEnd). The existing `Underlay` kind means the storey below and keeps its name. An index per (file, hidden layers) in file coordinates, built once and kept across model revisions; a move transforms the pointer into file space and queries it. Works in section windows too. Model geometry wins over a trace.

## 5. Sheets and exports
Sheet window: the same tiles, opacity 1:1. SVG: one path per layer, or an image element. PDF: vectors in grey blended toward white by opacity; pictures decoded and blended the same way. IFC, glTF, gbXML and quantities leave underlays out; the IFC export says so in a notice with the count.

## 6. Commands
`importUnderlay` (file action: dxf, pdf, png, jpg; page argument for PDF), `replaceUnderlay`, `calibrateUnderlay` (tool: two points, then a typed distance; the first point stays), `moveUnderlay` (tool; drag, Q turns), `setUnderlayOpacity`, `toggleUnderlayVisible`, `toggleUnderlayLocked`, `raiseUnderlay`, `lowerUnderlay`, delete through the usual delete. All texts EN and DE.
## 7. AMENDMENT: content in chunks (overrides sections 1 and 2 where they differ)

Reason, read in the code: one operation carries at most 262,144 bytes of diff plus inverse (`🔗️causal` `DOCUMENT_BACKBONE_BATCH_MAXIMUM_PAYLOAD_BYTES`), one gesture at most 8 MiB in parts (`🧭️edit-lane` `EDIT_GROUP_MAXIMUM_BYTES`), a document archive at most 16 MiB with its history. A drawing in one record would be refused, and so would the delete of a storey whose undo has to carry it.

Third collection, first in order: `underlay_chunks: map key -> UnderlayChunk { data: String }`, base64, at most 131,072 characters; key = `sha256_hex` of the text.
`UnderlayLayer { name, segments: u32, chunks: [key] }` (no `paths`); `Picture { media_type, width, height, chunks: [key] }` (no `data`; the bytes are the concatenated decoded chunks, each chunk 98,304 bytes but the last).
Each chunk of a layer decodes on its own: its first point is taken against 0. A path too long for a chunk is cut into open paths that share the cut point; a closed one gets its closing segment as a last point.
File key: the checksum text of section 1 with the chunk keys, joined by a space, in place of `paths` and `data`.

Mutations: also `create-underlay-chunk` (tag 25017; id = checksum, else `Invariant`; present: `DuplicateId`; over the limit: `Invariant`) and `delete-underlay-chunk` (25018; `TargetReferenced` while a file names it). `create-underlay-file` refuses (`TargetMissing`) when a chunk is absent.

The cascade removes underlays with their storey or view and files whose last user leaves (small rows). It NEVER removes chunks. The editor commands add `delete-underlay-chunk` rows for chunks no file names any more, in the same gesture, so undo restores them piece by piece. A chunk without a file is allowed.

Limits: one file 3.5 MiB of chunk text (a replacement carries the old and the new one in a gesture of at most 8 MiB), all chunks of a model 6 MiB. A larger picture is reduced at import and the notice says so; a larger drawing is refused.
Order of an import gesture: chunks, file, underlay.
## 8. AMENDMENT 2: large files (overrides sections 1, 2 and 7 where they differ)

Target: a 30 MB DXF and a 20 MB vector PDF. Measured with `sizes.py` (synthetic geometry, all bytes of the file are geometry): 30 MB DXF is 165,000 to 740,000 segments and 1.4 to 2.7 MB stored; 20 MB PDF is 1.5 to 3.5 million segments and 4.9 to 10.5 MB stored. The original file is never stored.

Stored form
- `UnderlayChunk { data: bytes }` (binary in pack, base64 in JSON; `#[value(with = "semio_framework_value::bytes")]` like the raster plugin), at most 98,304 bytes; key = sha256 of the bytes.
- `UnderlayContent::Drawing { unit_metres?, step, offset, bounds, layers: [{ name, segments }], segments: u32, chunks: [key] }`; `Picture { media_type, width, height, chunks: [key] }`.
- A drawing chunk is raw DEFLATE over sections and decodes on its own; it inflates to at most 1 MiB. Section: `varint kind`, then
  - 0 paths: `varint block` (0 none, else index + 1), `varint layer` (0 = the layer of the insert, else index + 1), `varint count`, then the paths of section 1 with the delta origin at 0 for each section;
  - 1 inserts: `varint count`, each `varint block`, `varint layer` (index + 1), six little-endian f64 `a b c d e f`.
- A point is `step * integer` in file coordinates; `offset` is only the placement origin. Repeated blocks are stored once with their inserts; nested blocks are expanded inside the block that holds them.
- `step`: 0.1 mm when the file states a unit, rounded down to a power of ten file units; PDF 0.01 user units; else a power of ten at most 1e-6 of the size of the first 50,000 points. So encoding can run while parsing.

Import streams: parsed paths go into chunks as they arrive; neither all paths nor the operator list of a PDF page is ever held whole.
Limits (provisional until the archive is measured): 8 MiB of chunk bytes per file, 10 MiB per model, 5,000,000 drawn segments after expanding blocks, 2,000 layers, source file 64 MiB. Each has its own refusal that names the number.
Framework limits that remain: a document archive holds 16 MiB with its history; one edit of a hub-connected document 1 MiB (`DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES`), the original-media route 2 MiB (`ATOMIC_BACKBONE_MAXIMUM_BYTES`). `edit-lane` describes 8 MiB in parts but no sender uses it.

API of `underlay-kit`
    paths::{Path, Insert { block: u32, layer: u32, matrix: [f64; 6] }, Section { Paths { block: Option<u32>, layer: Option<u32>, paths }, Inserts(Vec<Insert>) }}
    ChunkWriter::new(step); .paths(block, layer, &[Path]) -> Vec<Vec<u8>>; .insert(Insert) -> Vec<Vec<u8>>; .finish() -> Vec<Vec<u8>>; .segments(layer) counts
    decode_chunk(&[u8], step) -> Result<Vec<Section>, PathError>
    Traced::builder(step, layer_names, hidden) ; .chunk(&[u8]) ; .finish() -> Traced      (one chunk per call, so a decode can be spread over turns)
    expand(chunks, step, hidden, visit: FnMut(layer, &Path))                                 (for exports)
## 9. AMENDMENT 3: what one edit may carry (overrides the limits of section 8)

`create-underlay-chunk` and `create-underlay-file` are `sync_bounded`: the store refuses an operation over 258,048 bytes and an edit whose operations exceed 983,040 bytes together (`ARTIFACT_STORE_*_MAXIMUM_BYTES`, 512 bytes a row included), before recording it, in EVERY document: the check does not ask whether the document is connected. So the importer refuses first, with both numbers. Raising the limit later is one constant.
Within one document one edit is one undo step; several edits cannot be joined, so chunks cannot travel as separate messages inside one step.
Send path, read in code: any opened or saved browser document, local ones included, is bound to the worker port (`🔸️open-document` `attach` -> `bindDocumentBackbone`); there an ordinary message over 262,144 bytes is refused (`📤️atomic-actor-send.rs:48`). A document never opened or saved has no port. Edits between 262,144 and 983,040 bytes pass the store's check and would then fail at the port: to be tested with `make-test-dxf.py`.

## 10. AMENDMENT 4: chunks leave with their file (overrides sections 7 to 9 where they differ)

Settled 2026-12-22 (Round 14 of `pre-compile-review-1222.md`): only forward operations count toward the sync limits, 258,048 bytes an operation and 983,040 an edit. Undo travels as ids.
So chunks need no removal rows: `delete-underlay-file` and the cascade take the chunks only that file names, and the inverse creates chunks, file, underlay. There is no sweep, no budget and no orphan. `delete-underlay-chunk` remains as the inverse of `create-underlay-chunk`.
A model holds at most 6 MiB of chunks, so the undo of one delete stays under the 8 MiB result bound (`INVOCATION_RESULT_PACK_MAXIMUM_BYTES`).
Size check: the shared `admitted` in `gestures::session`; the importer only stops reading early once its chunks alone pass the store's bound.
Tags: `copy-elements-to-storeys` took 25012, `create-underlay-file` is 25019.

## 11. AMENDMENT 5 (2026-12-23): texts, curves, dimensions, colours, line types, layer states, code pages

Overrides earlier sections where they differ. Verified in the parser before this change: TEXT, MTEXT, SPLINE, ELLIPSE, DIMENSION, HATCH were counted as skipped; layer states, group code 67, colours, line types and `$DWGCODEPAGE` were not read.

### Records
    UnderlayContent::Drawing { unit_metres?, step, offset, bounds, styles: [UnderlayStyle], layers: [UnderlayLayer], segments, chunks }
    UnderlayStyle { colour?: "#rrggbb" (absent = the ink of the drawing), pattern: [f64] (file units: >0 dash, <0 gap, 0 dot; empty = continuous) }
    UnderlayLayer { name, segments, style: u32 (index into styles) }
At most 1,024 styles and 16 numbers a pattern. File key text of section 1: after `bounds` one line per style (`colour or -`, then the pattern numbers, joined by spaces); a layer line is `name`, `segments`, `style`.

### Chunk sections (raw DEFLATE as before)
`varint style` is 0 = the style of the layer, 1 = the style of the insert, else index + 2.
- kind 0 paths: block, layer, STYLE, count, paths
- kind 1 inserts: count, each block, layer, STYLE, six f64
- kind 2 texts: block, layer, style, count, each: x, y (zigzag steps, difference to the previous text of the section, first against 0), four f32 a b c d, u8 anchor, f32 fit, varint byte length, UTF-8 text

### Text
    Text { matrix: [f64; 6], anchor: u8, fit: f32, text: String }
Text space: capital height 1, baseline on y = 0, x to the right; `matrix` maps it to file (or block) coordinates and carries height, width factor, oblique, rotation and mirroring. Lines split at `\n`, distance 5/3. `anchor` = horizontal (0 left, 1 centre, 2 right) + 4 * vertical (0 baseline of the first line, 1 bottom, 2 middle, 3 top). `fit` > 0: the line is stretched in x to this length (text space).
The strings are stored, not their strokes. `underlay-kit` holds a single-stroke font (`stroke-font`): ASCII, Latin-1 and Latin Extended-A letters composed from base strokes and diacritics, degree, plus-minus, diameter, superscript 2 and 3, euro, dashes, quotes. Any other character is an empty box. Strokes are made while a drawing is decoded, count toward the segment limit and are never snapped to.

### Styles when drawn
Windows: 8 bit palette PNG when a tile has a colour other than ink, else the 4 bit one. Colours of a tile above 24 are merged to the nearest one. Light colours (yellow, cyan) are darkened to a relative luminance of at most 0.45 on light paper; stored colours stay as in the file. Patterns run along a path across its corners; a pattern whose period is below 4 tile pixels is drawn solid. Snapping ignores patterns. SVG `stroke-dasharray`, PDF operator `d`; opacity blends the colour toward white.
Entity colour: 420 true colour, else 62 (0 by block, 256 by layer, 7 and 255 and pure black or white = ink), else by layer. Line type: 6 (`BYBLOCK`, `BYLAYER`, `CONTINUOUS`), scale `$LTSCALE` * code 48. Shapes and letters inside complex line types are left out.

### What is left out on purpose
- Layers that are off (62 negative) or frozen (70 bit 1): their objects are not stored, so the advice "switch off layers" works. An insert on a frozen layer leaves out the whole block; on an off layer only what lies on layer 0. Code 60 = 1 (invisible) is left out.
- Paper space (67 = 1). A file whose model space is empty but whose layout is not gets its own refusal `bim.underlay.only-layout`.
- The notice counts them apart from skipped kinds.

### Entities now read
TEXT, MTEXT (codes stripped, `\P` breaks a line, wrapped at code 41), ATTRIB, SPLINE (NURBS, fit points when there are no control points), ELLIPSE, DIMENSION and its variants (their `*D` block), LEADER, TRACE, 3DFACE, HATCH (boundaries as lines, no filling or pattern). Curves are flattened to at most 5 degrees or 1/500 of their size.

### Code pages
Before AC1021 `$DWGCODEPAGE` (default ANSI_1252), from AC1021 UTF-8. Single byte: 874, 1250 to 1258. `\U+XXXX` in every version. The double byte pages 932, 936, 949, 950 are not decoded: ASCII stays right, the other characters become boxes and the notice says so.

### Crates
`semio-s-artifact-bim-model-underlay-commands` (`E/🎮️commands/🖇️underlays/📦️packages/🦀️rust`) takes the underlay commands and everything the `-bim` crate only forwards. Limits without tests: 262,144 source bytes and 32 files a crate.

## 12. AMENDMENT 6 (2026-12-23): a large import is stored in parts and undone in one step (overrides section 9)

Read in the code: undo reverts one edit (`undo_lane_position`), a file action publishes one emit, one emit is one edit of at most 983,040 bytes. A streamed tool transaction gives one undo step but is announced to the hub as one batch, so it has the same limit. The history fold and the hub already accept a `Revert` or `Reinstate` that names operations of several edits.
So a separate framework patch (`4-edit-parts`), which does not touch `edit-lane`, the atomic group or the blob code:
1. `NaturalFileStream::in_parts(&self) -> bool` (default false). When true, the emit of the file action is published as consecutive edits, each within the operation and edit bounds, cut only between operations, in order. The next part waits until the one before is recorded and the outbound queue has room for it.
2. Every part has its own `TransactionRef`: same tool, id `<group>/<index>`, so no two parts share a batch, not even when the whole history is announced again. A helper on `TransactionRef` names the group of a part.
3. Undo and redo take all adjacent own document edits of one group in one `Revert` or `Reinstate`.
4. Parts are published only after the whole file was read and accepted. A failure or cancel between two parts reverts the parts already recorded, as one step.
The importer orders its rows chunks, file, underlay, so nothing is drawn before the last part. One operation stays at most 258,048 bytes. The limits left are those of the model: 6 MiB of chunks.

## 13. AMENDMENT 7 (2026-12-23, 06:20): one import is one edit again (overrides section 12)

The live framework now allows 64 MiB an edit (`EDIT_MAXIMUM_BYTES`), one operation stays at 262,144 bytes. An import is one edit of chunks of at most 98,304 bytes each and one undo step, without a framework change. The patches written for section 12 are in `superseded/` and must not be applied.
Limits that stay: 6 MiB of chunks a file and a model, 64 MiB source file, 5,000,000 segments, 2,000 layers. 6 MiB was chosen for the old 8 MiB undo bound; it can rise after the size of a saved document is measured.

## 14. AMENDMENT 8 (2026-12-23): one edit in both states, and a document that can always be saved

Sections 12 and its patches are dropped: one import is one edit in the sealed state and in live.

Largest import: `IMPORT_LIMIT = min(store edit, payload of one backbone batch) - 16 KiB`, from framework constants, 245,760 bytes in the sealed state. The narrowest stage there is the port and the replay after a reload (262,144); the hub log segment holds 507,904. In live the constants give the larger value without a change here. A larger drawing is refused with its size, the limit and what helps; a picture is reduced until it fits.

A saved document holds the model it BEGAN with (`parent_pack`) and the whole history (`parent_spr`), nothing compressed. An import counts once, in the history. Undo, redo and delete add ids only. Reload and checkpoints drop nothing.
Guard before an import: model + history + members + new rows (1 KiB a row for headers) <= maximum - 1/8, maximum = min(archive, command into a guest) = 8 MiB in the sealed state, because a document of 8 to 16 MiB is saved but not opened again there. The eighth is for later edits, undo and redo. The framework measures the document with the real encoders and hands it to the file action stream (`NaturalFileStream::measured`).
From 75 % the success notice and the saving shell say how full the document is. A folder or local document that is too large stays open with a lasting notice.
Only exporting to IFC and opening that file drops the history, and the underlays with it. The texts say so.

Content stored once by digest: not in the sealed state. It needs a second archive version in which the history names long byte strings by digest, with both encoders, the paged reader, the folder mirror, the hub and Check In reading it. Live goes this way with its payload references and an archive of 80 MiB.
