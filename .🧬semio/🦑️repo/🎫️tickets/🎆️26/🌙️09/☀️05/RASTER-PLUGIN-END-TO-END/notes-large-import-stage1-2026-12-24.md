# 📏️ Large import, stage 1 (`l3-large-import-stage1.patch`, raster-colour, 2026-12-24)

`patch -p1` on `/private/tmp/l3`, dry run clean. **Rust uncompiled** (all ten files parse with rustfmt). The TypeScript twin passes its fixture under plain `node`; the `bun` test file (with the sharp comparison) was not run.
sha256 starts `1662aad6` (regenerated after content's review; see `notes-large-import-rows-2026-12-24.md`)

## What it does
- `📏️admission` (Rust and TS, shared `fixture.json`): from the PNG or JPEG header, lists every block the decode holds (JPEG: 4 B per coefficient and 1 B per sample of each component block, RGBA picture, upright copy if rotated, one 128 px tile row), then reserves all of them plus 80 MiB at once and frees them. No estimate of "free": the allocator answers. Refusals `raster.import.memory` (size and MB, EN/DE) and `raster.import.format-limit`.
- `PngIngress::admit_header`, called by the two import ways before a decoder exists. Only an admitted picture gets the 64 MiPx decoder limit; paste and BMP/TIFF/WebP/GIF keep 16 MiPx and their old message.
- Format limit (64 MiPx) where the path is tiled: tile import, stored tile reference (reopen), blank tile value.
- Per-turn capacity ceiling 64 → 256 MiB (`raster_mounted_owner_policy`, fixture and law). It is a ceiling on one allocation, not a reservation; without it anything above 16 MiPx is "exceeds the capacity of any turn".
- File limit 16 → 64 MiB, notices and notice fixture.

## Limits at the line (bytes, from the fixture; 420 MiB free assumed)
| Picture | Needs | In |
| --- | --- | --- |
| 24 MP 4:2:0 | 279 MB | yes |
| 24 MP 4:2:0 rotated | 375 MB | **no** |
| 24 MP 4:4:4 | 459 MB | no |
| 50 MP 4:2:0 | 583 MB | no |
| 50 MP PNG | 206 MB | yes |
How much is really free in a running document is not measured. **A portrait phone photo (rotated 24 MP) is on the edge**: it needs about 440 MiB with the margin. The cheap fix is to retire the JPEG job (coefficients) before the upright copy is made: peak falls to 279 MB. Not in this patch.

## Whole-image paths, unchanged, still 16 MiPx
Selections (select pixels, transform selection, mask from selection, coverage builder, flood), resize and transform image, clipboard copy and paste, `image:out` and the document bridges, `🏠️host/🧰️owned/🔲️pixel-source`, composite of non-tiled assets, text and shape layer bounds (`MAX_CONTENT_PIXELS`: **not** the document canvas, as my design note wrongly said), PSD/ORA layers, `Paint2dHost` selection code, retained-command output budgets (not inflated). Layer canvases in the browser are full size (96 MB at 24 MP).

## Not verified, check on the first build
1. A 24 MP layer can be painted, exported, saved and reopened. I changed the checks I found on those ways; `pixel-source` still has the 16 MiPx check and I did not trace whether a stroke passes it.
2. The fault raised inside the import step reaches the notice with its parameters.
3. The caller's per-turn capacity is at least the largest single buffer (RGBA of the picture).
4. The release build keeps the probe's allocations (`black_box` is there for that).
