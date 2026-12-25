# 🔎️ Review of the partial-images host patch and the region recomposite (2026-12-24)

Apply order on l1: `crate-splits-on-l1.patch`, `artifact-access-caller-on-split.patch`, `tiles-partial-images-host-on-l1-split-r2.patch` (replaces the original, which stays for reference), `region-recomposite-on-l1-split.patch`. Nothing here is compiled.

## Defects in the original partial-images patch, fixed in r2
1. `begin_canvas_image_key`: `ok_or_else(..into())?` leaves the error type open, so it does not compile.
2. A piece was written into the shown buffer. With held strokes that buffer carries their patches, which would become part of the picture and be laid a second time. It now writes into the picture itself (`picture_of`).
3. wgpu: a picture whose size changed kept the old canvas, so pieces outside it were refused. It now starts a new canvas when the size differs.
4. wgpu: the drawn set kept every inline batch whole as its key; it keeps length and hash.

## Checked, no change
- Tile borders: pieces are copied into one picture per image, so linear filtering has no texture borders to show seams at. A reduced piece is scaled by nearest pixel: blocky until its tile arrives, no seam.
- Device lost and restored: the pictures live in the paint host, textures are derived from them; the wgpu drawn set is cleared together with its host on retirement. Not tried on a device.

## Region recomposite
The compositor already recomposited only tiles that differ. What was whole-picture: a full image copy per piece, the narrowing to a rectangle worked for one image only (and never for a styled layer), and every styled layer was rendered again on each restart.

- Pieces restart the composite once per slice, so one copy per image and slice instead of one per piece.
- `changed_within` remembers every narrowed picture and chains successive changes; brush and retouch previews use it too.
- `StyleCache`: an unchanged layer is not restyled; a layer whose coverage changed is restyled only around the change, as far as its shadow and outline reach, and pasted into the kept planes.
- Counters `composited_pixels` and `restyled_pixels` on the host, with a shared fixture (`🧩️region-recomposite`) and a restyle test in the style crate.

React and wgpu show the composite of the same Rust host (React through the wasm session), so the one host test stands for both; no TypeScript twin was written.

## Left
- A styled layer that changed still renders its own unstyled content whole (a copy of one layer), then restyles the region.
- Comparing the kept and the new style planes still reads them whole.
