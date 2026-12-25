# PSD import: the reader (2026-12-24)

Patch `feature-psd-import-on-l1.patch` (apply with `patch -p1` from the repo root). Built in `/private/tmp/f1`.
It applies cleanly to the four manifests of `/private/tmp/l1` as they were, and adds the rest as new files.

**The Rust is uncompiled** (no cargo, on request). `rustfmt` parses it. `Cargo.lock` has no entry for the new crate.
**It is not connected** to the import command: no user can import a PSD yet.

## What is in it

Crate `semio-framework-pixels-psd` in `🧰️framework/🔨️modules/🔲️pixels/🗃️psd/📥️decode`, TypeScript twin
`@semio-tech/framework-pixels-ts/psd/decode`, schema in `🧬️schema` (JSON Schema, GraphQL, proto, TS).
Dependencies are first-party only: `semio-framework-deflate` (resumable inflater) and `semio-framework-pixels-colour`.
The four manifest edits are added lines: workspace member, `📋️build-owners.json`, package export, and the strict and
test roots of the pixels task.

## Covered

- PSD version 1, RGB and greyscale, 8 bits. Raw, PackBits, zip, zip with prediction, for layers and for the flattened picture.
- Pixel layers, groups, Unicode names (MacRoman fallback), visibility, opacity, offsets outside the canvas, raster masks
  (outside value, disabled, inverted), clipping, the 16 blend modes, transparency lock and full lock.
- A file without layers gives one opaque layer `Background`.
- An embedded RGB matrix or grey ICC profile is applied to the pixel rows (not to masks). Do not apply it a second time.
- Findings with stable `psd.*` codes, treatment `pixels` / `mapped` / `skipped`, English and German, all known before any
  pixel is read. Refusals have codes and both sentences too.
- Bounded steps (`step(units)`: one header, resource, record or layer), rows by byte budget, progress, cancel. The file is held
  once; per open layer one row per channel (and a 32 KiB window per zip channel).
- Limits: side 30000 and `2^28` pixels for the canvas, coordinates ±1 000 000, 1024 layers and groups, depth 32.
- A layer or mask above the editor's limit (16 384 per side, 16 Mpx; `PsdReader::with_layer_limit`) is cropped to the canvas
  and listed (`psd.cropped`, detail = stored size). If the canvas is above the limit too, the file is refused (`psd.extent`).
  Nothing is scaled.
- Pass-through groups become normal groups and are listed: `psd.pass-through-plain` (full opacity, no mask, only Normal
  inside: looks the same) or `psd.pass-through` (can look different). The third condition is added to the decision of
  2026-12-24: `BevelButtonRound.psd` has full-opacity, unmasked groups with Screen layers that do look different.

Not read, and not all of it reported: resolution, slices, layer links, the global layer mask, protection of position alone,
open/closed state of groups, the "mask is relative to layer" flag (rectangles are taken as document coordinates).

## Connecting it to the import command

1. Recognise the file by `8BPS`. Make `PsdReader::with_maximum_pixels(bytes, …)` and call `step(1)` per job turn until
   `done`, with `progress()` as the bar and closing the job as cancel (drop the reader).
2. Show `document().findings` before committing: `code.text()` (en/de), `code.treatment()`, the layer `name`, `detail`
   (blend key, adjustment key, channel count, fill value). Nothing is stored yet at this point.
3. On commit walk `document().layers` in order. It is pre-order, bottom layer first, which is the child order of the layer
   model; `parent` indexes into the same list. `blend_mode` is the wire name for `RasterBlendMode::from_str`.
4. Pixels: `reader.open(i, PsdPlane::Pixels)?` gives `PsdRows`, which owns what it needs and mirrors `PngScanlineDecoder`
   (`Pending` / `Row` / `Done`). `TileImport` (in `/private/tmp/r6`) takes a whole buffer (`pixels`) or a PNG; add a third source
   so only one tile row is held:

```rust
Source::Rows { rows: Box<PsdRows> }
// in `fill`, beside the PNG arm:
Source::Rows { rows } => {
    let count = TILE_SIDE.min(height - self.written);
    match rows.step(DECODE_STEP)? {
        PsdRowStep::Pending => return Ok(()),
        PsdRowStep::Done => return Err(TileImportError::Decode("psd: fewer rows than the header states".into())),
        PsdRowStep::Row { rgba, .. } => self.band.extend_from_slice(&rgba),
    }
    if self.band.len() < count as usize * row { return Ok(()); }
    (self.written, count)
}
// in `Phase::Verify`: a PsdRows must answer `Done`.
```

   `PsdRefusal::code()` goes into `TileImportError` and the fault notices.
5. Placement, with a canvas `{x, y, width, height}` of the document's size. The compositor places a pixel layer by its centre:
   `transform = (canvas.x + left + width/2, canvas.y + top + height/2)`, `width`/`height` of the layer set. Groups: identity.
6. A layer of size 0×0 becomes a pixel layer without an image.
7. Masks: `open(i, PsdPlane::Mask)` gives grey RGBA rows, which `mask_coverage` reads as the mask value. The compositor covers
   nothing outside a mask image, so with `outside == 255` store `255 - v` and flip `invert`; with `outside == 0` store as is.
   A linked mask of a pixel layer is placed relative to the layer's centre:
   `(mask.left + mask.width/2 - left - width/2, …top…)`; a group mask in document coordinates like a layer. An empty mask
   rectangle: if `outside` xor `invert` is 0, use `invert = true` without an image (the compositor hides the layer), else no mask.
   `enabled` maps to `enabled`.
8. A layered file easily passes the edit cap: tiled import and one edit per layer, as said in the notes on larger features.

## Test results

TypeScript (`bun test …/🗃️psd/📥️decode/🧪️tests/🟦️.test.ts`): **73 pass, 2 skip, 0 fail**. Strict `tsc` clean, also with the
ES2022 flags the pixels task uses. 24 fixture files, 23 refused files, a truncation and bit-flip sweep.
The fixtures are written by `generate.ts` from stated planes; expected values come from the statement, not from the reader.

Independent readers, and how far they reach:

- `sips` (ImageIO) reads only the flattened picture. It agrees exactly on the raw and PackBits flat fixtures, and within 2 on
  the ICC one. It opens every layered fixture at the right size, which says nothing about their layers.
- The 2 skips: ImageIO does not decode a zip-compressed flattened picture.
- One disagreement: a file without layers that has a fourth channel. ImageIO shows it as transparency; the reader treats it
  as a saved alpha channel (`psd.extra-channels`), because Photoshop marks transparency by a negative layer count. Only the
  size is compared there.
- zip layer streams in the fixtures are compressed by zlib, a third party.
- Real Photoshop files: the 22 distinct `.psd` files under `/System/Library` (Apple's, not copied; script was temporary) all
  read without a refusal. The reference is the flattened picture Photoshop stored in each file (colour matted on white),
  against the reader's layers flattened by a throwaway compositor: **20 files differ by at most 3 of 255 in any pixel**. The
  other two: `PageGradient.psd` (effects and fill opacity, listed) and `BevelButtonRound.psd` (mean 6.5, max 39: its Linear
  Dodge is mapped to Screen, listed).
- The differences of up to 127 seen earlier in two `PullDownButton` files came from `sips`, not from the reader: the stored
  composite there equals the flattened layers within 1. Do not use `sips` output to judge partly transparent pixels.

`🧪️testing/🧭️ownership/🧪️tests` of pixels: 10 pass, 1 fails when run directly with `bun test` ("Original parent Script
process invocation required"); it needs `repo`. Not run through `repo`.

## Open

- Compile and run the Rust tests (`🧪️tests/🦀️.rs`, same fixtures).
- No third-party reader of PSD *layers* is on the machine (`ag-psd`, `psd-tools` absent). Add one as a test dependency.
- No zip layer written by Photoshop was available (8-bit Photoshop files normally use PackBits).
- Pass-through groups: the layer model has no such mode, so non-normal layers inside look different. It is reported.
- Unlike the TIFF job, the Rust reader has plain `step` calls, no funded turns (`DecodeControl`, retained grants), and
  allocates rows and records without `try_reserve`.
- PSB, 16 and 32 bit, CMYK, Lab, indexed: refused with a code.

---

# PSD export: the writer (added 2026-12-24)

Patch `feature-psd-export-on-l1.patch`. **Apply order: `feature-export-profile-on-l1.patch`, `feature-psd-import-on-l1.patch`,
this one** (the writer embeds `SRGB_PROFILE` of the colour crate from the first and uses types of the second). The three
applied in that order to a copy of `l1`'s files without rejects. **The Rust is uncompiled**, `Cargo.lock` has no entry, and
**nothing is connected** to an export command.

## What it writes

Crate `semio-framework-pixels-psd-encode` in `🗃️psd/📤️encode`, TypeScript twin `@semio-tech/framework-pixels-ts/psd/encode`.

- PSD, 8-bit RGB: layers, groups (as normal, isolated groups), Unicode names, visibility, opacity, offsets also outside the
  canvas, raster masks (disabled stays disabled, an inverted mask is written inverted), clipping, the 16 blend modes,
  transparency lock and full lock.
- The flattened picture (PackBits, colour matted on white with a transparency plane as Photoshop stores it), the sRGB
  profile, the resolution in pixels per inch, the version record that says the flattened picture is real.
- Layer and mask planes PackBits or zip (no prediction). Zip is a small compressor of its own (`🗜️compress`: runs and the
  row above, fixed Huffman) because the framework has no resumable compressor with a TypeScript twin; a candidate to move
  into `🗜️deflate`.
- `findings` before any pixel is asked for: `psd.write.text` / `shape` / `style` / `transform` / `group` (written as pixels),
  `psd.write.adjustment` (not written as a layer), `psd.write.clipping-base-skipped`. English and German. Refusals have codes.
- Push interface: `step()` hands out the next bytes or names one row it needs (`layer` or the flattened picture, plane, `y`);
  `row(bytes)` answers. The file is produced front to back, never seeking. Held: the layer records, the row lengths
  (2 bytes per row and channel), one row and the compressor state. `progress()`, `cancel()`.
- **Each row is asked for twice**: once to measure, once to write. While one channel streams out, the other channels of
  the same layer are compressed into a buffer whose exact size is known from the first pass (`bufferBytes`, default 64 MiB,
  `heldBytes()`). If a layer's channels do not fit, its rows are read again (never with the default for a layer the editor
  can hold). Pixels that differ between the passes are refused (`psd.write.rows`) where a length shows it; a change that
  keeps every compressed length is not noticed, so the source must be a snapshot.

### Memory at 4000×4000 with 20 layers

Measured in the TypeScript writer on single layers of this size (peak of the buffer; it does not grow with the number of
layers, because one layer is buffered at a time): **46 MiB (PackBits) and 48 MiB (zip) for pure noise, the worst case**;
2.7 MiB for smooth content. Beside it: the row lengths of all layers (2 bytes per row and channel: 0.64 MB for 20 layers,
with the flattened picture), one input row (16 kB), one compressor state per channel. The file itself is handed out in
pieces and not held. The rows of each of the 21 pictures are read twice. A caller that wants less memory passes a smaller
`bufferBytes` and pays with more reads.

## Connecting it (when import is on tiles)

1. Build `PsdExport` from one snapshot of the document: layers in pre-order bottom first, `left`/`top` in canvas pixels
   (inverse of the import's placement), `resolution` from the document or 72.
2. What is not an axis-aligned, unscaled pixel layer is rendered by the existing compositor into its own rectangle and named
   in `baked`: `text`, `shape`, `style` (layer style; render the mask into the pixels too and give no mask), `transform`.
   A group with a layer style is handed over as one pixel layer with `group`.
3. Masks: one coverage byte per pixel, `outside` 0 or 255 (`linked` has no counterpart and is lost).
4. The caller composes the flattened picture (straight alpha RGBA rows of the canvas).
5. Show `findings()` with `code.text()` before starting; drive `step`/`row` in job turns; write the chunks to the export.

## Checks and their results

TypeScript (`bun test …/📤️encode/🧪️tests/🟦️.test.ts`): **68 pass, 0 fail**; import suite **73 pass, 2 skip, 0 fail**; strict
`tsc` clean for both.

- Round trip through our reader: layers and masks bit identical (opacity in steps of 1/255), both compressions.
- A structure walk sharing no code with reader or writer checks that every length is consumed exactly, padding, order of
  resources, blocks and channels, and the group dividers. The same rules run on 11 of Photoshop's files under
  `/System/Library` in the test, and pass.
- `sips` opens every written file; where the picture is opaque it equals the given one exactly. It decodes every PackBits
  layer plane exactly (re-wrapped as a flat file). For pictures with transparency only the size is compared with `sips` (it
  converts them unreliably); the walk checks the matted planes itself.
- zip planes are inflated by zlib; 400 random rows sets for both compressors.
- The 22 real files were read, written and read again with both compressions: 44 of 44 identical in layers and masks, no
  layout fault (throwaway script).

Not checked:

- **No program that reads PSD layers opened a written file** (none on this machine). Photoshop, GIMP or `psd-tools` should
  open one before release.
- `sips` does not read PSD resolution (72 dpi for any file, also a real one patched to 300); only the record's layout is checked.
- Not written although Photoshop's files have them: thumbnail (1036), global layer mask and global blocks, and the per-layer
  blocks `clbl`, `infx`, `knko`, `lclr`, `shmd`, `fxrp`. All are optional in the format as published.

## Open

- Compile and run the Rust tests; the Rust writer must give the fixture files byte for byte (not yet verified).
- The fixtures' expected files come from the TypeScript writer; they pin the twins to each other, not to an outside truth.
- PSB, greyscale output, 16 bit are not written. A file over 2 GB is refused before the first byte.

---

# OpenRaster (`.ora`) import and export (added 2026-12-24)

Patch `feature-ora-on-l1.patch`. **Apply order: `feature-export-profile-on-l1.patch`, `feature-psd-import-on-l1.patch`,
`feature-psd-export-on-l1.patch`, `feature-ora-on-l1.patch`.** The four apply in this order to a copy of `l1`'s files
without rejects. (The TypeScript writer here uses the row compressor of the PSD writer.) **Rust uncompiled**, `Cargo.lock`
has no entry, **not connected**.

Crate `semio-framework-pixels-ora` in `🧰️framework/🔨️modules/🔲️pixels/🎒️ora`, TypeScript `@semio-tech/framework-pixels-ts/ora`.

- **Import**: `OraReader` (`step`, `document()`, `rows(layer)`): layers, groups, names, visibility, opacity, offsets (group
  offsets added to the children), the blend operators, resolution. Stored and deflated entries; PNG of any kind the repo's
  decoder reads, except interlaced. An embedded profile is converted. Editor limit and cropping as for PSD. Findings
  `ora.*` with English and German before any row.
- **Export**: `OraWriter` with the same push interface as the PSD writer, **each row asked once**. Writes `mimetype`,
  `stack.xml`, one PNG per layer, `mergedimage.png`, `Thumbnails/thumbnail.png` (at most 256, made by the writer).
  Groups are written `isolation="isolate"`.
- The format has **no masks, no clipping, no locks, no exclusion**: an enabled mask is multiplied into the layer's alpha by
  the writer (`ora.write.mask`); clipping and locks are listed as not written unless the caller bakes clipping into the
  pixels (`baked: "clipping"`, `clipping: false`); a group mask is not written; exclusion becomes difference.
- Reused: the repo's zip reader, inflater, PNG scanline decoder, PNG row encoder (Rust), PNG decode job (TypeScript). Not
  reused: the repo's zip *writer* (it deflates every entry, but `mimetype` must be stored, and it holds the whole archive),
  and there is no XML reader in the framework, so `📰️xml` is a small one (no document types, bounded).
- Memory: export holds one compressed picture (at most about the layer's raw size) and the thumbnail sums; import holds the
  file and one layer's PNG; the decoders keep about one picture each while its rows are read. Inflating a deflated entry
  is one call, not stepped.

Connecting: the same scene as for PSD, with `locked` (any lock) and no `alphaLocked`; `rows()` mirrors `PsdRows`.
An empty layer is written as a 1×1 transparent PNG and comes back as such.

Test results (TypeScript): **27 pass, 0 fail**, strict `tsc` clean. Files to import are made by `sharp` (PNG) and Python's
`zipfile` (archive). Written files are checked with `zipfile` (CRC, stored entries), Python's XML parser, `sharp` (every
PNG), `unzip -t` and a read back. The 22 real PSD files, imported and written as `.ora` and read again, gave identical
layers (411) with masks applied (throwaway script). No program that understands OpenRaster layers was available.

---

# Please check by hand: three files (nobody here has Photoshop or GIMP)

Folder: `🗑️generated/psd-ora-samples/` in this ticket. All are 400 × 300 pixels at 300 ppi, sRGB. Do not judge partly
transparent colours in Finder or Preview: the macOS converter shows them differently, also for Photoshop's own files.

## 1. `1-ebenen.psd`: Photoshop (or GIMP)

It must open without a warning or repair message. Picture: light blue to white background; dark red square at the top left;
a half transparent group with a yellow circle whose lower half is striped; a green bar fading to the right; a light blue
square cut off at the top right corner; a small black square at the bottom left.

Layer panel, top to bottom: `Gesperrt` (lock icon) · `Über den Rand 🌿 (Negativ multiplizieren)` (mode Screen, name with the
leaf) · `Ausgeblendet (Magenta)` (eye off; switching it on covers everything below it with magenta) · `Grün mit Maske` (mask
thumbnail, white left to black right) · group `Gruppe 組 (50 %)` (mode **Normal**, not Pass Through, opacity 50 %) containing
`Streifen (Schnittmaske)` (**clipped** to the circle: indented with an arrow) above `Gelber Kreis` · `Rot (Multiplizieren)`
(mode Multiply) · `Hintergrund`.
Also: Image Size says 300 ppi; the colour profile is sRGB. **Most important:** switch the eye of any layer off and on again.
The program then draws from the layers, so the picture must stay the same as on opening.

## 2. `2-transparent-zip.psd`: Photoshop (or GIMP)

Zip-compressed layers and a transparent background (checkerboard). Picture: a red disc (layer opacity 60 %) and a blue disc
(half transparent pixels) overlapping to violet, with smooth edges and **no white or dark fringe**; a black rectangle at the
top left; an orange frame with a rectangular hole at the bottom right.
Layers, top to bottom: `Maske mit Loch` (the mask cuts the hole) · `Maske deaktiviert` (mask shown crossed out; enabling it
halves the black rectangle) · `Kreis blau halbtransparent` · `Kreis rot 60 %`. No background layer. Toggle an eye as above.

## 3. `3-ebenen.ora`: GIMP (2.10 or newer) or Krita

Same picture as file 1. Layers as in file 1 with these differences, all expected: the green layer has no mask (the fade is in
its pixels), the stripes are not a clipping layer (already cut to the circle), `Gesperrt` is not locked. The group must show
opacity 50 %, `Rot` Multiply, `Über den Rand` Screen at its place beyond the corner (the layer boundary extends outside the
canvas).

Please note for each file: whether it opens (with any message), what differs in the layer panel or the picture, and whether
the picture changes after toggling an eye.
