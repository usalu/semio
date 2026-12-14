# Paged GIF decoder

The GIF owner accepts its existing Vec input and an owned PagedBytes input through admit_paged, validating the exact original donor before transfer. Its 17 KiB of eager LZW and palette arrays have been replaced by a staged funded PagedList and palette offsets into the immutable source. GIF raster initialization is capped at 48 bytes per turn. Paged birth charges eight work units. Decoder and fixture are unmounted; common ImageDecodeJob was not changed.

Changed files under 🧰️framework/🔨️modules/🔲️pixels/🎞️gif/📥️decode: 🦀️.rs, 🧪️tests.rs and cross-page.json. The 4,646-byte neutral source inserts 18 valid comment subblocks before the existing two-pixel image. macOS sips independently decoded this fixture as a 2-by-1 bitmap with black and white pixels, matching the existing PNG reference. The Rust owner fixture asserts donor refusal and transfer, <=64 work per turn, paged and contiguous output equality, and funded owner retirement.

Rustfmt parsed both Rust files but --check exits 1 on formatting; the test and Cargo have not run because the dependency image is absent. Existing contiguous raster Vec allocation may exceed its quoted capacity, and errors can retain partial backing; last_turn_progress exposes the latter but the common ImageDecodeJob currently does not propagate it. Bounded release of large raster Vec allocations, full GIF compatibility, and funded allocation/failure behavior require verification before mounting.

## Raster allocation accounting

The raster Vec birth now uses actual observed capacity, reports it in the effect allocation slot and last_turn_progress, and rejects capacity exceeding the remaining grant as CapacityExceeded with both quantities while keeping the Vec in the decoder. A pre-existing allocation in the same effect yields without allocating. Table reservation errors now retain copied-byte and allocated-byte progress. The test fixture covers denied allocation, actual capacity on a successful owner turn, and typed oversized refusal while verifying retained pointer and capacity. The refusal test injects an already allocated Vec into the accounting helper; it does not force the platform allocator to over-allocate. Python independently verified the fixture extent arithmetic. Rustfmt parsed the changes but --check reports formatting differences; Rust tests remain unrun.

The common image decoder must propagate last_turn_progress and the capacity refusal before routing GIF. A large contiguous raster can still require a release grant as large as its allocation; the current change does not solve bounded release.

## Common image route

ImageDecodeJob now admits the owned paged GIF donor through its normal GIF advancement and raster handoff, with a nine-unit admission quote and exact donor retention on denial. Its common typed error preserves GIF CapacityExceeded values; last_turn_progress carries the accumulated current-turn receipt including the failing GIF child. The caller must consume that receipt on error.

Changes: 🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🦀️.rs and its 🧪️tests/🦀️.rs. The new owner fixture uses the same independently decoded cross-page source and PNG reference; it checks denied donor transfer, 64-unit turns, source transfer, raster output and typed capacity mapping. Rustfmt parsed the changes but --check reports formatting differences; the owner fixture and Cargo are unrun. Large contiguous raster release still requires an appropriate grant and is a mounting blocker.

## Paged output and common format surface

Paged GIF sources now construct PagedGifRaster with independently retired PagedBytes output. Backing reservation is separated from background filling; filling appends up to 48 bytes per turn to already funded storage, charging 16 plus the byte count in work. Existing contiguous GIF callers retain their original RasterImage result. The common image owner exposes PagedRasterFormat for PNG/JPEG/GIF source admission, preserves current-turn GIF failure receipts, resets stale receipts before both public advance preflights, and offers has_paged_gif_result, paged_gif_result_copy_demand and take_paged_gif_result.

The neutral fixture adds a 32-by-2 logical canvas with a two-pixel image and background; its owner test checks batching under 64 work. A separate 16 KiB paged raster retirement fixture uses a maximum 8 KiB release and 64-work turns. These Rust tests and Cargo have not run. The operating-system sips decoder independently verified the original two-pixel frame, but returned the image frame extent for the altered logical canvas and therefore did not independently verify its composite background. Rustfmt parsed the files but --check reports formatting differences. Output and retirement remain unverified until the real fixtures compile and pass.
