# Lane PXL result (wave 12/11)

## Done
- Root cause of `unresolved import component::PagedRaster`: a stale-author overwrite (files stamped 16:20-16:23, no author active) had reverted the pixels paged-raster lane in 8 files while the rest of the lane (png paged encode/uri/work, retirement/image `PagedRasterLease`/`RasterSourceLease`, codecs re-exports, draw plugin asset consumers) stayed. Restored from HEAD, byte-identical: `🔲️pixels/🦀️.rs` (PagedRaster), `♻️retirement/🦀️.rs`, `🎨️sampling/↗️affine/🦀️.rs`, `🧩️compositing/🦀️.rs`, `🧩️compositing/🗂️layers/🦀️.rs`, `🧩️compositing/🧪️tests/🦀️.rs`, `📦️packages/🦀️rust/🦀️.rs`, `📷️png/✍️encode/🟦️.ts`.
- Not restored: `🧪️tests/🥣️companion/🦀️.rs` keeps the working-tree state without `mod paged_source_laws` (HEAD mounts `🎨paged-sources/🦀️.rs`, which exists nowhere, so mounting it would not compile).
- Surface paint compositing (`🗺️surface/🎨️paint/🧩️compositing/🦀️.rs`) fed `RasterLease` where the lane's `CompositeJob` takes `RasterSourceLease`; wrapped in `RasterSourceLease::Contiguous(..)`.
- tiled-map tests (3 stale): layer-visibility test now asserts an absent key stays absent and is visible via `layer_visible`; vector-cache pan test steps the camera until the tile revision changes instead of a fixed 0.017; overlay caption test zooms onto Zürich until the span is <= 2 deg and installs the runtime assets (`canvas::testkit::install_repository_assets()`); added dev-dependency `canvas` with feature `testkit` to the tiled-map `Cargo.toml`.

## Verified-by
`repo cargo --store=shared --configuration=prototype -- test --manifest-path <crate Cargo.toml> -p <crate> --lib`: surface-paint 87 passed, surface-tiled-map 76 passed, pixels-codecs 4 passed.

## Not done
- No new paged-source law test written (the missing `🎨paged-sources` file is the lane's lost test). pixels `--tests` (companion) and the draw plugin consuming `PagedRaster` not run.
