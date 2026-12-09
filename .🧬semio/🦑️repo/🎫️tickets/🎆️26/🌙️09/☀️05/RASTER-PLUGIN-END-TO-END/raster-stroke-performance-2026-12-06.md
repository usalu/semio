# Raster Stroke Performance, 2026-12-06

Status: implemented, NOT yet compiled or measured. The implementation edits are written, but `repo cargo` currently fails in its own tooling before compiling any crate.

## Blockers (current)

- Verified so far with `repo cargo`: `semio-framework-pixels` compiles and passes (7 tests); `semio-s-artifact-raster-raster-mutations-pixels` compiles (its own lib has no tests).
- The host crate's TEST configuration exceeds the 256 KiB / 32-file source boundary of the cargo admission (`maxSourceBytes: 262144`). The closure with tests is about 285 KB; a non-test build is about 223 KB. The new `🧭️navigation` module (18.7 KB, another agent) alone tips it over. I shrank the host production code by about 5 KB (moved `fingerprint`, `span_coverage`, `selection_coverage`, `PreviewSeed` into the mutations crate and `StrokeSweep::begin`, `stroke_points` into framework-pixels) and moved the new stroke tests into a separate integration-test target `stroke_performance` (`[[test]]` in the host Cargo.toml), but `--lib` tests of the host still cannot be admitted until the boundary is respected by the crate as a whole.
- The last run of `-p semio-s-artifact-raster-raster-host --test stroke_performance` failed in the repo tooling before cargo started: `SyntaxError: Export named 'killJournalNotesV1' not found` in `🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/🪦️death-note/🟦️.ts` (another agent's edit).
- Runs of `semio-s-artifact-raster-raster-mutations-pixels-tests` (holds the paint-stroke fixtures and the new long-stroke diff test) were cancelled by the coordinator's launcher link and have not completed.

## Implemented

- framework-pixels editing: `StrokeSweep` (windowed, resumable, row-culled sweep), `stroke_bounds_from`, `paint_stroke_region` (tight changed rectangle with before/after samples).
- host: incremental pixel-identical preview (`RasterPreviewSeed`, preview substitute source, in-place stroke sweep over only the new segments' bounds, fingerprint key instead of SHA-256 for previews; commits keep the full hash); span-based selection coverage (no dense mask).
- mutations paint-stroke: `diff`/`inverse` use a bounded `WritePixelRegion` path (`canvas_view` shares the `Arc` image) and fall back to whole-image `paint()` only when no image exists or spans are unsorted.
- editor work machine: rollover past 2048 points into a continued leaf (no dropped sample), shared transaction on commit.
- Not done: tool-machine `gesture` (production raster path does not use `drive_gesture`), the sync `handle_in_window` path still caps at 2048, the per-tick 32 KB stroke copy remains, the full-canvas hash on commit remains (content addressing), and the oracle is `PixelEditJob`/`paint_stroke_in_place` rather than the `image` crate.

## Tests added (not yet run)

- host integration target `stroke_performance` (`🧪️tests/stroke-performance.rs`): long-stroke commit equals whole-image rasterizer (256², 2000 points); incremental preview ticks equal the whole-stroke preview; ignored timing test `stroke_timing_2000_points_on_2048_squared` (prints `TIMING` and `LEGACY-REFERENCE` lines).
- mutations paint-stroke: `a_long_stroke_diff_is_the_bounded_region_and_its_inverse_is_exact` (one region inside the bbox, equals oracle, exact undo).
- editor work `🧵️work/🧪️tests`: below-limit single leaf; rollover with no dropped sample; already-full stroke rolls at first new sample.
- `pixel-work.rs` adapted to `take()` returning `Option` for `before`.

Commands: `repo cargo --store=shared --configuration=prototype -- test -p <semio-framework-pixels | semio-s-artifact-raster-raster-host | ...-mutations-pixels | ...-editor-commands | ...-editor> ` and for timing `-p semio-s-artifact-raster-raster-host --lib -- --ignored --nocapture stroke_timing`.

## Measurements

Pending: no number exists yet. Fill in `TIMING` (after) and `LEGACY-REFERENCE` (before) once the toolchain compiles.

## Findings from the read

- **Finding 13, gesture side, already exists.** `rollover_stroke` and `STROKE_POINT_CAP` are in `🗺️surface/🎨️paint/⌨️keyboard`, and `✍️gesture` calls `rollover()`. The client buffer restarts at the last sample.
- **Finding 13, plugin side, still truncates.** In `PaintStrokeWork::append` (`🧵️work/🦀️.rs`, stage 8) a point is added only `if points.len()<RASTER_STROKE_MAXIMUM_POINTS`, so later samples are dropped silently. `invariant_fields` also rejects more than 2048 points.
  - Fix: when the open stroke is full, emit it as a committed `PaintStroke` row under its transaction.
  - Open a new stroke leaf with a fresh transaction, seeded with the last point.
  - Skip the preview for that one tick. The next tick rebases on the committed document.
- **Cold diff and inverse are already regions.** `repainted_diff` and `repainted_inverse` in `🧬️mutations/🖌️paint-stroke` emit one `WritePixelRegion`, and the inverse uses `base`'s samples of the changed rectangle. Their costs are the full `canvas` clone in `paint()`, the dense `selection_mask`, and a full `changed_region` scan. `paint()` runs twice, once for `diff` and once for `inverse`.
  - Fix: share a memoized `Painted` between `diff` and `inverse`.
  - Compute `changed_region` inside `paint_stroke_in_place`'s `PixelRect` only.
  - Look up selection coverage from spans, not a dense mask.
- **Host commit is still O(canvas).** The costly phases are these:
  - `RasterPixelComputeWork` runs `PixelEditJob`, which walks every pixel and allocates a full output buffer.
  - `RasterPixelResultWork::Compare` compares the whole image.
  - `Image` copies the image.
  - `Hash` runs SHA-256 over the whole image.
  - The history inverse already aliases the previous asset through `Arc`. It is not a copy.
- **Hashing stays full-canvas.** The asset key is the content hash, so only a tile scheme removes it.
- **Preview cost per tick.** Each tick runs `RasterOneItemApply::for_preview()` with the whole accumulated stroke. That is a snapshot clone plus the full compute, compare and hash above.

## Design to implement once the toolchain works

1. **Bounded stroke job.** Add a resumable `PixelStrokeJob` next to `paint_stroke_in_place` in `🧰️framework/🔨️modules/🔲️pixels/✍️editing`.
   - It paints in place over `stroke_bounds` only.
   - It sets a `changed` flag while painting.
   - `RasterPixelComputeWork` uses it for `PaintStroke` in place of `AdmitEdit`, `Scratch`, `Edit` and `EndEdit`. This drops the output buffer, the full-image pass and the `Compare` phase.
   - The compute reports its `PixelRect`.
2. **No dense selection for strokes.** Copy the span list into a `Vec<RasterSelectionSpan>` in budgeted phases (like `ReservePoints` and `Points`). Look coverage up by `partition_point`.
3. **Incremental preview.** Carry a seed `{previous preview image, points already painted}` through `for_preview`, the candidate, publication and compute.
   - Copy the previous preview pixels, then repaint only the dirty rect: the new segments' bounds widened by the radius.
   - In that rect, recompute each pixel from the base pixels. Use the max coverage over all segments, as `stroke_pixel` does.
   - This is pixel-identical and needs no retained coverage buffer. Incremental compositing of segments would not be identical, because source-over of the max coverage differs from repeated source-over.
   - Preview publication skips SHA-256 and uses a derived key.
   - The seed is valid only while `preview_revision` equals the base revision.
4. **Tick state without O(N) copies.** The stage-7 `copy_old` re-copies every earlier point on each tick, and the retained state is compared with `PartialEq`. Keep points in a shared append-only chunk list plus a revision counter. The tool-machine gesture state compares revisions instead of values.
5. **Regression tests.** Use the `image` crate as oracle for the pixels. Add language-neutral JSON fixtures under the `🧪️tests/🧫️fixtures/🧬️mutations/🖌️paint-stroke` folders:
   - a 2000-point stroke on a large canvas is pixel-identical to the whole-image `PixelEditJob`;
   - the diff region equals the stroke's bounds clipped to the canvas;
   - apply, inverse and re-apply restore the exact image;
   - a stroke of more than 2048 samples keeps every sample across the rollover.
6. **Timing.** Time a 2000-point stroke on 2048 by 2048, from the first preview tick to commit, before and after. No numbers exist yet.
