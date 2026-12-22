# Projection and browser verification

The language-neutral line-visibility fixture is exercised against Three camera projections and 1,024 ray-cast samples per case. Its JSDOM test paints synthetic geometry through the production SVG layer function and checks paths, layer styling, cancellation, and instanced/morph geometry.

The SVG export fixture is shared by the Rust exporter and the Three SVGRenderer and Sharp reference. The Rust test builds a retained mesh, advances bounded work, and verifies progress, one-shot delivery, retirement, and cancellation. The browser frame test mounts the real host but injects an empty mocked SVG and verifies layout, fonts, and hit probes.

The ticket browser-export probe drives real Shooting controls and downloads, verifies persisted document state, checks SVG layer attributes and preview parity, and rasterizes exports with Sharp. It uses the bundled example and currently only checks that hidden-only pixels exist, not whether an edge is correctly split. A discriminating production-route replay needs a known overlapping front face and longer rear edge, with independent expected projected spans and raster probes, and should verify both layer toggles and preview/download parity.
