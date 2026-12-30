# 🧩️ Raster features D, 2026-12-27: sample all layers

**State: one patch, uncompiled, live source not edited.** `port-rust-core`, `features-a`, `features-c`, `features-d` apply in that order with `-F0` to copies of the live files; the resulting `.rs` files parse with `rustfmt` and the JSON parses. No cargo, bun or browser run.

- Patch: `features-d-2026-12-27.patch` (16 files). Shadow: `~/raster-features-d/{base,new}`.
- Land after `features-c`:

```sh
cd /Users/ueli/Documents/semio && patch -p1 --no-backup-if-mismatch < ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/features-d-2026-12-27.patch"
```

## Done: the magic wand

- Session setting `sampleAllLayers` (default off), a toggle in the wand's tool options, "Sample all layers" / "Alle Ebenen aufnehmen". Both hosts render tool options and send the wand through the guest, so both get it.
- Two new phases in the selection job (`E/🎮️commands/🎯️select-pixels`): `selection-composite` drives the existing tiled `RasterCompositeWork` one granted turn at a time and closes it; `selection-sample` reads the canvas pixel under each pixel of the selected layer's grid, at most 8,192 per step, through the layer's and its groups' transforms. Contiguous and global matching then run unchanged.
- Cancel and close cover the compositor, the canvas copy and the sampled image.
- Applies to the pixels target only; a mask selection ignores it. Pixels of the layer that lie off the canvas sample as transparent. Sampling is nearest-pixel.
- Tests: composite wand cases with a close after every turn count (`sample-all-layers.json`), set-paint-tool, tool-option fixture.

## Risks to check at first compile and run

- The compositor is now driven from inside a command step (`with_original_effect`, `receive_original_retained_work`), following the export and flatten jobs. Its grant demands come from the compositor itself; this is the part most likely to need adjustment.
- Memory: the canvas composite (up to 4 bytes per canvas pixel) is held while the selection runs.
- The command-factory contract of `selectPixels` (decoded items, output bytes, work per step) was not re-derived for the extra phases.

## Not done: the eyedropper

The eyedropper reads pixels inside each host (`Paint2dHost` `sampleLayer`, wgpu `sample_color_screen`) from the selected layer's image; neither has the composited pixels. It needs either a composite read in both hosts or a guest `sampleColor` command running this same composite phase. The toggle is therefore on the wand only.

## Quick mask (features-e): not delivered, no patch

It cannot be layered on the existing pieces without touching every paint route: the paint target is a two-value choice (pixels, layer mask) in the guest, the surface and both hosts; every stroke, fill and gradient publishes a document mutation, while quick mask must publish session coverage; and the overlay draws selection outlines, not a coverage plane. A proper version needs, in this order: a third target `quickMask` holding a coverage plane in the session; the paint, fill and gradient jobs publishing into that plane through the same kernels; a coverage overlay in both hosts; enter and exit commands (exit converts the plane to selection spans as one config edit, so one undo step). That is its own piece of work and was not started, to avoid handing over a half-wired mode.

SVG import: skipped as instructed until `port-ui` has landed.

## Stacking with features-b

`port-rust-core`, `features-a`, `features-c`, `features-d`, `features-b` in that order also apply with `-F0` to copies of the live files and pass the same `rustfmt` parse. The three of mine share some files with `features-b`; the meaning of the combined result was not reviewed.
