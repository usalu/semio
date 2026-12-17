# Headed Palette Pointer Regression

`wgpu-palette-physical-regression-2026-12-10.ts` wraps the existing headed WGPU smoke helpers. It waits for the Raster demo, exports PNG through the selected keyboard command, then presents a partial `Import` query before typing the rest without delay. It waits for the full input value and the stable `importPng` accessibility option with a rectangle, physically clicks its center, requires an `image/png` or `.png` file chooser with no archive accept type, and selects an independently generated 32×32 PNG. Each iteration waits for the input to detach and its distinct color to appear in both Raster panes before proceeding. It repeats five times by default. It records the query, stable option ID, projected rectangle, candidate hits, chrome generation, activation trace, and picker accept. No picker is treated as an inconclusive click or stale rejection and fails with state; a wrong archive accept fails immediately.

Once the new exact WGPU cut is published, from the repository root run:

```sh
SEMIO_HOST_CAPACITY=off RASTER_PALETTE_ITERATIONS=5 repo tools exec --light bun -- ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/wgpu-palette-physical-regression-2026-12-10.ts" "<WGPU_RASTER_URL>"
```

Replace the URL with the actual served Raster WGPU URL for the attested cut. The existing smoke helper controls browser setup and keeps its failure artifacts under the ticket generated folder. Use `--validate` instead of the URL to perform a transpilation-only check; this succeeded on 2026-12-10 without launching a browser.

Passing demonstrates the observed repeated export-to-import interaction opened the PNG chooser on that cut. The staged query increases the opportunity for an in-flight mismatch but does not deterministically prove one occurred; the controlled Rust stale-hit regression covers that schedule. A missing chooser does not by itself establish the cause. The pane color check witnesses the uploaded image reaching both views; it is not a full exported-pixel comparison.

The first candidate run `20261210T143744842Z-81607-050owc` recorded the correct stable option, hit, and activation on both iterations, with a PNG picker on the first. Its second picker did not arrive after `setFiles([])`; that call did not establish a completed cancellation. The probe now selects a PNG and waits for visible completion. This revision has only been transpiled, not run in a browser.
