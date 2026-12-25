# 🚰️ Large import: the patches in order (raster-colour, 2026-12-24)

Apply on l3 in this order (`patch -p1`; the four applied in sequence without rejects on a copy of the touched files):

| # | Patch | sha256 (start) | What |
| --- | --- | --- | --- |
| 1 | `l3-large-import-stage1.patch` | 1662aad6 | admission from the header, format limit on tiled paths, 64 MiB files (`notes-large-import-stage1-…`) |
| 2 | `l3-large-import-rotation.patch` | 3121c421 | rotated JPEG: coefficients released before the upright copy; rotated 24 MP 4:2:0 needs 276 MB instead of 375 |
| 3 | `l3-jpeg-rows.patch` | 5c8f8d41 | the row decoder crate (`notes-jpeg-rows-…`); replaces the version of sha cf2420ec |
| 4 | `l3-jpeg-rows-import.patch` | ba316fae | unrotated single-scan baseline JPEG goes to the tile store as rows |

**All Rust uncompiled** (parses). Patches 1 and 4 add dependencies to the ingress, editor and diff `Cargo.toml`s; `Cargo.lock` is not touched. TypeScript: admission fixture and row decoder checked under plain `node`; the `bun` test files were not run.

## Needs on the row path (fixture, MB)
24 MP 4:2:0 or 4:4:4: 112. 50 MP 4:2:0: 232. Progressive, rotated, multi-scan: unchanged (patches 1 and 2).

## Why not 5 MB, as my design said
`TileImport` keeps every encoded tile until the whole picture decoded ("nothing is handed to the store before"). For a photo that is close to 4 B/px, so the row path saves coefficients and samples, not the picture. Handing tiles out while decoding would remove it; it changes the import's all-or-nothing order and is a change of its own.

## PNG rows: not done, on purpose
For the same reason `TileImport::png` would not lower the peak: the PNG path today already gives the pixel buffer up while tiles are made, so both sit at about 4 B/px (50 MP PNG: 206 MB, admitted). Rows would need text metadata and the profile read outside `PngDecodeJob`. Worth it together with tiles leaving during decode, not before.

## Check on the first build, patch 4
`ColourTransform` is `Send`; a truncated JPEG shows a readable notice (it now surfaces from the tile import); cancel during the row phase; same tile hashes as the whole path for one baseline file.

## After content's review (same day, 16:00)
Patches 1, 2 and 4 are regenerated on the current l3; the four apply in sequence without rejects.
1. l3 had gained `image_storage::admit_header` as the first line of the import step (after I copied the file), which refused every large picture first. `PngIngress::admit_header` now replaces it: PNG and JPEG go to the measured admission, every other format still to the old 16 MiPx check.
2. Missing dependencies added (ingress: tiles, row decoder, tile import; editor and diff: tiles); the fault is `semio_framework_diagnostic::Fault`. A script found no `semio_*::` crate used by a changed file without a dependency entry. It does not replace a build.
3. `raster.import.extent` says 16,777,216 again; the tile format limit has its own code `raster.import.tiles-extent`.
Also noted by content, not changed: a probe that refuses has still grown the wasm memory (the allocator can reuse it, the tab does not give it back); whether the import's caller lends 96 MB in one turn is not shown anywhere.

## Second review (rows-import)
Content's blocker: a row import never closed, because `empty()` asked `foreign()`, which stays true on the row path. `empty()` now lists its owners, and a close-to-empty law covers both cases (rows taken by the store, or not). The decoder is now built under `admit_original_construction_settled`; a source the store never took gives its file back to the retirement. The band buffers are allocated on the first decoding step (crate change, both twins; TS byte comparison repeated). The new law is Rust and has not run. Rows the store has taken are dropped with the store job, without paying release, as PSD sources are.
