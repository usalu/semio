# Live preview speed (3D to drawing)

## Design

- **Pane pump (WGPU):** `svg_panes::advance` runs bounded units round-robin until the caller's `more` refuses or every pane only waits. `pump_icon_svg_preview` grants 3.5 ms (clock read every 16 units, capped by the step deadline; not run when the step context already yields). Raster stays on the pool lane; vector export stays on the interactive thread because mesh lease and asset retirement are owned by the thread-local pane.
- **Stale-while-revalidate:** a pane keeps the last resident raster under status and percent until its successor is resident. A new request cancels the running work and only the newest one is kept. A failed request shows no stale image.
- **Extent:** one uniform scale from the pane's device pixels under the 1 MiB upload budget (262144 px); a resize restarts only when the raster extent changes.
- **React:** a request starts on the next animation frame (a burst computes only the newest); the previous drawing stays, with progress and cancel. The 4 ms yielding of drawing work is `host-ports/🖋️drawing/⏱️slices` (from the drawing rewrite); no second helper was added.
- **Line visibility (Rust and TS):** hierarchical screen grid; each triangle is referenced from at most 4 cells of the level matching its size; depth rejection per cell and per triangle. Public API unchanged.
- **Depth tolerance:** `64 ε × (depth magnitude + conditioning)` instead of an absolute value.
- **Topology (`📐️projection/🕸️topology`, TS `host-ports/🕸️mesh-topology`):** exact-position welding once per mesh, flat adjacency, linear queries. `Edges` silhouettes are mesh edges whose two faces fold to the same side (cycles on a consistently wound closed mesh, no zigzag branches). `Interpolated` returns normal-interpolated contour segments inside faces, plus edge silhouettes where normals are missing or the edge is hard.

## Timings (ms)

Tilted sphere over a ground quad, shared machine, load average 6 to 14.

Old index against new index, same scene:

| | 10k index | 10k classify | 100k index | 100k classify |
|---|---|---|---|---|
| Rust before | 0.8 | 84.5 | 8.1 | 4643 |
| Rust after | 1.3 | 36.9 | 3.7 | 159 |
| Bun before | 12.7 | 269 | 52.7 | 4171 |
| Bun after | 4.4 | 98.6 | 15.0 | 736 |

Committed benchmark (`📐️projection/⏱️bench`, mesh precision, identical counts in both languages), two runs:

| | index | classify | topology build | queries |
|---|---|---|---|---|
| Rust 10k | 0.5 | 29–30 | 1.0–3.2 | 0.2–0.4 |
| Rust 100k | 5.0–5.5 | 228–243 | 17–27 | 2.1–4.0 |
| Bun 10k | 7.0–7.2 | 133–142 | 17 | 5.9–6.9 |
| Bun 100k | 20–22 | 1098–1154 | 120–154 | 21–26 |

Old per-camera welding (`SmoothSilhouettes`), 10k / 100k: Rust 4.3 / 47.6, Bun 19.2 / 169.

## Check without cargo

`projection-isolation.py`, `icon-pane-isolation.py`, `projection-bench-isolation.py`.

## Limits

- Not compiled: mailbox pump, winit call, the `🖼️icon-render` paint code, `IconSvgPreview` with the pane argument and `rasterize`. The pane module was tested against stubs, the extent on its own.
- The `repo` bench target was not run (it needs a cargo build).
- The mesh asset is reopened for each new camera; during a continuous orbit, drawings slower than the camera changes leave the stale image until the camera rests.
- Occluders and lines must come from the same precision: `f32` lines over `f64` faces exceed the tolerance and hide themselves.
- Interpolated contours lie inside faces and can be partly hidden by their own neighbours.
