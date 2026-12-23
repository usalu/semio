# Package P1: materializer gaps (2026-12-23)

`P` = `🧰️framework/🔨️modules/🔲️pixels`, `M` = `P/🪄️materialize`. **No Rust was compiled or run** (raster-build owns the build lane). Only files below `M` and this ticket changed.

## Which mutation maps to which action

| Mutation / command | Action of `M` | Notes |
| --- | --- | --- |
| paint-stroke brush, eraser, pencil on pixels | `Operation(Stroke)` | now 1 to 131,072 points (was at most 2,048) |
| paint-stroke on a mask | `Operation(AlphaStroke)` | input must be a normalised mask |
| paint-stroke, later part of a split stroke (`split.opens == false`) | `StrokePart { operation, original }` | new, tag 7 |
| paint-stroke, opening part (`split.opens == true`) | `Operation(..)` | its input value is the `original` of the later parts |
| fill-region, pixels and mask | `Flood` with `Fill` / `AlphaFill` | alpha flood on a normalised or blank mask now in the fixture |
| fill-selection | `Operation(Fill / AlphaFill)` | unchanged |
| apply-filter | `Operation(..)` or `Effect(..)` | unchanged |
| gradient-fill, pixels | `Effect(Gradient)` | unchanged |
| gradient-fill, mask | `MaskGradient(Effect::Gradient)` | new, tag 9; other effects refused |
| retouch-stroke clone, heal, smudge, dodge, burn | `Retouch` | unchanged |
| transform-image rotate, flip, crop | `Operation` | unchanged |
| transform-image resize | `Resize` | `PixelOperation::Resize` stays `Unsupported`; bilinear differs from today's kernel (accepted in the plan, not byte-identical) |
| write-pixel-region | `Write(PixelWrite { x, y, width, height, runs, samples })` | new, tag 10; at most 65,536 sample bytes |
| mask creation / import (today `canvas()` rewrites masks) | `NormaliseMask` | new, tag 8; whole image, no selection |
| layer or mask without an image | `LayerImage::Stored(blank_image(w, h, pixel).0)` | pixel `[0;4]`, mask `[255;4]` |

## What changed

- `M/🖌️stroke/🦀️.rs` (new): every stroke is painted per tile and per 2,048-point chunk (one unit each, cancellable between them), over the same original, keeping the farthest painting. This is raster's `stroke_region` + `keep_strongest`. `original` of a mask stroke is read normalised, as `kept_pixel` does.
- `M/🫥️blank/🦀️.rs` (new): `blank_image` is pure (usable in a fold); its only blob is the root. A job whose input or `original` root is `[0;4]` or `[255;4]` blank and missing makes it again itself. An edit that changes nothing on a blank returns the blank reference without storing it: the author must store the blobs of `blank_image` with the edit.
- `M/⚙️job/🦀️.rs`: the chain is now the dependency order of input and `original`, so a derived `original` is materialized first; `NormaliseMask`, `MaskGradient`, `Write`.
- `M/🌿️value/🦀️.rs`: identity bytes and refusals of the new actions. Existing ids are unchanged.
- `M/🧬️schema/{🦀️.rs,🟦️.ts,🔣️.json,🔗️.graphql,🛰️.proto}`, `M/🦀️.rs`.
- `M/🧪️tests/{🦀️.rs,🟦️.ts,🔮️oracle/🟦️.ts,🧫️fixtures/🔣️.json}`: `gaps` / `expectedGaps` (19 steps). Old fixture sections are byte-for-byte equal as JSON values. Regenerate with `materialize-gaps-fixture.ts`.
- Deleted `M/🌊️flood/🦀️.rs` (and its then empty folder), on the coordinator's request. It had reappeared, nothing mounted or referenced it, and a diff against `P/✍️editing/🪣️flood/🧱️tiled` shows the same algorithm; its only extra was reading pixels and selection, which `⚙️job` does for `TiledFlood`.

## Verified

- Bun 1.4.2: materialize, editing, adjust and tiles TypeScript tests together, 116 pass, 0 fail.
- `tsc --strict` on the materialize test and schema: exit 0.
- Third-party checks inside the oracle: `@noble/hashes` (ids), `sharp` (blank layer exact; mask coverage within 1 against `recomb`; opaque linear mask gradient within 2 against an SVG gradient; opaque write exact inside its rectangle).
- Split parts equal the unsplit stroke (brush, eraser, mask) in the TypeScript oracle.
- `rustfmt` parses every non-test and test root file below `M/*/` (parse only, nothing written).
- Non-test sources: 1,752 lines, 82 KB, within admission limits. No new dependency, no lock change.

## Not verified

- Rust: nothing compiled, nothing run. That includes the new tests (fixture ids and roots, blank restore, 5,000-point stroke against one `StrokeSweep`, cancel of a split stroke, refusals) and the hard-coded progress total of 13 in the long-stroke test (counted by hand).
- The TypeScript side has no twin of the materializer; it checks the expected values on whole images.
- The oracle's long stroke and mask gradient are written after raster's Rust (`stroke_region`, `shade_mask`), not compared against raster output.
- `sharp` does not check flood, long strokes, radial or dithered gradients, or partial writes.
- Time and memory of long strokes over large images were not measured.

## Compile and test later

```
".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/check-raster-crates.sh" check materialize-gaps semio-framework-pixels-materialize
".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/check-raster-crates.sh" test materialize-gaps semio-framework-pixels-materialize
```

## Needed outside `M`

No edit is needed in `🧱️tiles`, `🎛️adjust`, `🔁️resample` or `✍️editing` (the blank helper the plan put in `tiles` lives in `M`).

For the raster switch (S2, S3):
1. `references()` must list the `original` of `StrokePart`, mask blobs and the blobs of a blank input.
2. A `Write` of 65,536 sample bytes does not fit an 8,192-byte log line. Raster has to bound the mutation lower, split it, or drop it as the plan suggests.
3. Masks must be normalised where they are created or imported, or a mask edit must be preceded by `NormaliseMask`.
4. `keep_strongest` and `shade_mask` now exist in `M` and in raster; the raster copies go with `kernel-job` and `repaint-canvas`.
