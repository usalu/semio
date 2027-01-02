# SVG image-pattern opacity oracle

Run from the shared repository root:

```sh
repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/pattern-opacity-oracle.ts'
```

This default mode now asserts the faithful result after the codec fix. Add `--expect-gap` to reproduce the former gap assertion against a prior revision. The fixture `pattern-opacity-oracle.json` contains a single shared PNG tile with alpha values 255 and 128, pattern fill opacity 0.25, pattern stroke opacity 0.75, element opacity 0.6 and enclosing group opacity 0.8. The runner imports through the actual Draw `SvgImportJob`, decodes its asset through `AssetPixelsJob`, constructs a borrowed scene projection from the returned authored paths, exports through the actual `SvgWriteJob`, and asks Sharp/librsvg to rasterize both SVGs independently. It preserves and asserts the element/group opacities and the shared image key. The scene projection is assembled in this harness, so this is not yet a test of the production scene preparation or mounted browser renderer.

Run 20270101T063826372Z-18972-5uh7ok passed the current-gap assertions: the importer reports `style: 2`, both returned pattern records lack opacity, while the stroke fallback color retains alpha 0.75. SVG export writes `fill-opacity="1"` and no `stroke-opacity` on its pattern references. Sharp observed 400 of 1024 pixels differing by more than two channel levels, maximum difference 92. A fill sample had source/draw alpha 30/122; a stroke sample using the translucent pixel had 46/62; the transparent background remained transparent. These are measurements of this fixture and rasterizer, not a general error bound.

The default mode asserts fill opacity 0.25, stroke opacity 0.75, no style loss, and every Sharp channel within 2. Before the codec fix it failed at the missing fill opacity (run 20270101T063831719Z-26526-pimos6); faithful mode passed with zero pixel difference after the fix (20270101T064139639Z-78523-bqztwe). Its field names express the proposed schema in `draw-pattern-opacity-design-jan01.md`; adjust only if the final schema deliberately chooses a different explicit paint representation.

Next hook this neutral SVG and expected properties into the existing shared SVG import fixtures and the Rust/TS production tests; use the actual prepared scene rather than this direct scene adapter in an additional end-to-end test. Add separately: borrowed fill and stroke descriptor assertions with original asset custody; sample/raster tests for paint alpha times tile alpha, separate fill/stroke plus unchanged node/group opacity; mounted browser and WGPU output; SVG export/import round-trip; PDF per-paint graphics state and original image soft-mask combination; EPS flattening; and snapshot/undo/clipboard and retained accounting. Include transparent, opaque and partial tile pixels and 0, fractional and 1 paint values. No source pixels should be rewritten to encode paint opacity.

All files created for this experiment are in the active ticket. No production code, schema, native build or generated output file was changed.
