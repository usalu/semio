# Browser test with the site test files (2026-12-24, for raster-site)

- Files: `/private/tmp/site-test-files/` (99 MiB, synthetic only; `sources/` holds helper files, do not import those).
- Expected result per file: `site-test-files-expected-2026-12-24.md` (machine-readable: `expected.json` in the files folder).
- Checker (no code of ours; standard library and `sips`): `site-test-files-check.py`. Recreate: `python3 site-test-files-generate.py <ticket folder>`.

Expected results come from reading l2's importer, not from running it. An earlier probe on an older l1 binary failed for noise images of 500² and more ("copy stock used up"); if that shows up, it is a finding, not a wrong test file.

## Order (cheap first; reload the page after any crash or hang)
1. Small accepted: `photo-500.png`, `alpha.png`, `depth16.png`, `grey.png`, `palette.png`, `photo.webp`, `photo.bmp`, `photo.tiff`, `animated.gif`, `transparent.gif`, `png-named.jpg`.
2. Refused: `empty.png`, `text-named.png`, `cut-off.png`, `cut-off.jpg`, `cmyk-no-profile.jpg`, `cmyk.jpg`, `drawing.svg`, `over-pixels.png`, `over-16mib.png`. After each: the document has no new layer and the next import still works.
3. Size steps, noting seconds and whether progress and cancel show: `noise-500.png`, `photo-1000.png`, `noise-1000.png`, the four `photo-12mp-*.jpg`, `photo-3000.png`, `noise-3000.png`.

## Image limits (build with `image-limits-on-l2-2026-12-24.patch`)
All images of one document together may take 73,400,320 stored bytes (raw RGBA as base64, about 13.8 million pixels), one image at most 66,977,792 (about 12.5 million pixels). Images add up, so use a **fresh document for every file of step 3**.
- `photo-12mp-*.jpg` (64,000,000 bytes) each import into an empty document.
- A second large photo into the same document is refused with `raster.image.too-large`: import `photo-12mp-baseline.jpg`, then `photo-12mp-progressive.jpg`. Same with `photo-3000.png`, then `noise-3000.png` (96,000,000 together). The first layer stays and the document still saves.
- Small images still import after a large one: after `near-budget-3900x3000.png` (62,400,000) add `photo-500.png` (1,333,336): both layers.
- `near-budget-3900x3000.png` and `.jpg` each import alone.
- Images above 64,512 pixels also raise a "will not sync" notice; that is not a failure.
- On a build **without** that patch (plain l2) the budget is 62,914,560: the 12 MP files are refused and nothing small fits after a near-budget image.

## What to compare
- Accepted: one new layer with the stated width and height, upright. For EXIF 6 files: portrait 3000×4000, white square top right.
- Refused: the sentence in the table, in the UI language. The size refusal is the shell's notice; a decoder refusal may arrive as the sentence itself or behind a general "could not be opened" notice. Record the exact text shown; a refusal without any visible reason is a fail. l2's picker does not offer `.svg`; try it by drag and drop.

## Checking pixels
1. Hide every other layer, export PNG (and once JPEG), save the download.
2. ```bash
   python3 site-test-files-check.py photo-500.png ~/Downloads/<export>.png --full
   ```
   First argument: the imported test file; second: the export. The image is searched at the top left and centred; otherwise add `--at X Y` (the layer's position). If the canvas is smaller than the image, samples outside it are reported.
- Tolerance: PNG export ±1 (lossy sources ±7), JPEG export ±10 (±16). Fully transparent pixels are compared by alpha only. For a JPEG export of a transparent image the background colour differs: use PNG there.
- `--full` compares every overlapping pixel; not for the rotated JPEGs, and for JPEG sources it uses the macOS decode.
