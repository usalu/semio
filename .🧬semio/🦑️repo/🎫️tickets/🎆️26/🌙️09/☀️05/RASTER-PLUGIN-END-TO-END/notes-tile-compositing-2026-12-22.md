# Tile compositing (2026-12-22)

`PX` = `🧰️framework/🔨️modules/🔲️pixels`, `SP` = `🧰️framework/🔨️modules/🗺️surface/🎨️paint`.

## Confirmed in source before changing
- `CompositeJob::render_step` advanced one pixel of one command per call, over the whole canvas, including pixels outside a layer.
- `RetainedComposite::invalidate` (`SP/🧩️compositing`) dropped the job on any revision change and the new one started from zero.
- Found on the way: the `SP` ledger stock allowed 32 MiB of capacity, so the 64 MB output of a 4000 x 4000 canvas could never be reserved ("Compositing made no progress"). Raised to 1 GiB. Found by reading, not reproduced.

## Changed
- `PX/🧩️compositing/🦀️.rs`: every command carries canvas bounds; 256 x 256 tiles; per tile only covering commands run; `render_span` handles up to one tile row per step. The work unit is still one pixel of one command, so grants and progress mean what they did. Output buffer is zeroed 4096 bytes per step instead of 64. `blend`, `source_over` and `channel` are untouched.
- `PX/🧩️compositing/🔲️tiles/` (new): tile geometry, bounds, culling, change detection (command diff, then image or mask pixel runs), view-first order, `CompositePlan`, `CompositeRefresh`, laws, fixture, schema, Sharp test, benchmark.
- `PX/🧩️compositing/🗂️layers/🦀️.rs`: `refresh`, mask coverage reuse (`seed_masks`, `masks`), access to the inner job.
- `SP/🧩️compositing/🦀️.rs`: keeps the shown picture's plan and unfinished tiles, publishes finished tiles, keeps old pixels when document bounds move by whole pixels, recycles the job canvas and mask coverage. Frame grant 65536 -> 524288, scene grant 16384 -> 262144 (not tuned by measurement).
- `SP/🖥️raster-host/🦀️.rs`: `advance_retained` passes the view rectangle. `SP/📥️image-upload/🦀️.rs`: one line calls it (that file is also being edited by someone else).
- `SP/🧪️tests/`: law "updates equal a fresh composite" with `🧫️fixtures/🧩️incremental-composite`.
- Existing laws under `PX/🧩️compositing/` called `advance` and `into_result` with old signatures; call sites updated.

## Verified
- `bun test PX/🧩️compositing/🔲️tiles/🧪️tests/🟦️.ts`: 2 pass, 0 fail (schema, Sharp source-over within 1).
- Nothing in Rust was compiled or run. No speed figure has been measured.

## To run
- `repo cargo test -p semio-framework-pixels` (new tile laws live in the crate itself).
- `repo cargo test -p semio-framework-pixels-compositing-tests`, `repo cargo test -p semio-framework-surface-paint`.
- `repo cargo test --release -p semio-framework-pixels composite_bench -- --ignored --nocapture` (4000 x 4000, 20 layers: before, after full, after one dab; needs about 0.5 GB). "Before" is a replica of the old per-pixel traversal without its ledger, so it understates the old cost.

## Limits and follow-ups
- `TS` compositor (`PX/🧩️compositing/🟦️.ts`) has no tiling.
- Plugin export (`🚪️io/🧩️composite-and-media`, not edited): `advance_stack_turn` still calls `job.advance(1, ..)`, one pixel per call, and `STACK_STOCK` has the same 32 MiB capacity limit (refuses canvases above about 8.4 megapixels, by reading).
- A change still replans, and a changed image is compared in full (in chunks). The host shares no dirty rectangle.
- Each published frame builds a new scene image over one full buffer: if an older scene still holds it, the buffer is copied, and the GPU uploads the whole picture.
- Bounds that move by a fraction of a pixel recomposite everything; the old picture stays until that finishes.
- An adjustment change damages everything below it that its mask covers, as it must.
- Cancel now leaves the tiles already replaced on screen, beside the old ones.
