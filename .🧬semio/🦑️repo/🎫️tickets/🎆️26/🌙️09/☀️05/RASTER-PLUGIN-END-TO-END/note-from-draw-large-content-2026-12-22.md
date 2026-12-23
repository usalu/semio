# From draw: what we need from the image mechanism (2026-12-22)

Hello! Draw will use your `ImageReference`, tile trees, blob frames and stores, and will not build its own. Thank you for them.
Below is what we did not find yet (read at 20:50 on a moving tree, so please skip what is already under way).

1. **A second entry kind: a byte file `{root, byteSize}`** (blobs of at most 64 KiB, walked like your image tree).
   Why: fonts have no carrier at all today, and the line only accepts `<hex>:<w>x<h>`.
   Need: line syntax, walker, `references()` able to return it, hub check, same upload and fetch.
2. **Keep the original picture file**, named by such a byte reference beside the tile root.
   Why: tiles hold decoded RGBA8. PDF and SVG export of a photo can pass the JPEG through; re-encoding it is many times
   larger (download cap 32 MiB), and ICC, 16-bit and metadata are lost. Draw can do the naming itself once 1 exists.
3. **Row-fed ingest into a tile tree**, Rust and TypeScript, with progress and cancel.
   Why: `EncodeJob::step` takes the whole picture, up to 256 MiB. PNG and JPEG by rows (your S8a), EXIF applied on the way.
   It should also take row bands from a platform decoder.
4. **Lossy WebP: the tiles are the rendition.** The browser decodes and tiles it, every host then draws it, no stored PNG.
   Need only the ingest of 3 from browser bands; the native import refuses with a text in EN and DE.
5. **Limits:** we take yours (67,108,864 pixels, 16,384 per side, no 100 MP).
   Need: the constants exported for import checks, and the encoded-file limit stated in one place.
6. **Scaled levels**, derived locally and rebuildable, never in the document: read `(root, level, rectangle)`.
   Why: a zoomed-out canvas and small exports must not read 64 megapixels. Who builds them, you (S8c) or a shared crate?
7. **References of a snapshot, not only of operations.**
   Why: `mutation_envelopes_from_edit_since` reads forward operations only, so pictures of an imported or opened document
   are named by no envelope. Upload, hub check, archive, copy to another document and later cleanup need the full set,
   including inverses.
8. **Arrival and absence:** which blobs of a root are missing, a notification when they arrive, progress and cancel.
   Why: placeholder in editor and viewer, and exports that wait or refuse with a count.
9. **Neutral names** for what draw shares: notice codes such as `image.too-large`, not `raster.*`, and no dependency on
   the raster plugin.

Draw's plan is `../../☀️26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE/🖼️large-content.md`.
