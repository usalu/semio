# 🖼️ Static image editor proof of concept (2026-12-27)

## Commands (from `poc/`)

- Build: `node build.mjs` (writes `site/`: `index.html`, `404.html`, `app.js`, `worker.js`, `style.css`, `.nojekyll`, `CNAME`)
- Serve: `node serve.mjs 8734`, then `http://127.0.0.1:8734/`
- Verify: `node verify.mjs` (Chromium headless shell); `POC_GPU=1 POC_CHANNEL=chromium node verify.mjs` (GPU)
- Type check: `node ../../../../../../../../../node_modules/typescript/bin/tsc -p tsconfig.json`

No runtime dependency. Test oracles: pngjs, sharp, node zlib, ajv. Sources: `src/`.

## Engine decision

The compiled `RasterSession` WASM is a paint2d viewer (document rendering, picking, camera) without stroke, filter or undo operations, so the page uses a TypeScript shell over first-party TypeScript kernels of `🧰️framework/🔨️modules/🔲️pixels`: pressure coverage (brush), `editImage` (invert, grayscale, brightness, contrast, blur, sharpen), `applyEffect` (levels, curves, hue/saturation, gradient), `TransformJob` (free transform), ellipse selection. Compositing and blend modes use Canvas 2D.

## Evidence

79/79 checks pass in both modes at 12:47 CET. Screenshots and `results.json`: `../🗑️generated/poc/`.

## Timings (4000×3000, this machine, loaded by a parallel build; headless shell / GPU)

| Operation | Time |
|---|---|
| Stroke frame main-thread work p95, brush 24 / 200 / 500 px | 0.3 / 0.8 / 2.0 ms · 0.5 / 0.9 / 2.2 ms |
| Stroke frame interval p95 | 16.7 ms · 16.8 ms |
| Open noisy JPEG photo | 137 / 211 ms |
| Undo (stroke, filter, fill) | 32–62 ms |
| Live filter preview (600 k pixel proxy) | 21 / 34 ms |
| Invert / contrast / blur / hue apply (4 workers) | 466 / 795 / 516 / 178 ms |
| Cancel a running filter | 45 / 84 ms |
| Free transform apply (15°) | 957 / 1014 ms |
| Ellipse selection / feather | 233 / 434 ms |
| Merge down / fill / wand | 85 / 100 / 98 ms |
| Export PNG / JPEG (noisy photo) | 268 / 115 ms · 365 / 168 ms |
| Save project (noisy photo) | 733 / 749 ms |
| Autosave of the noisy photo, including 600 ms debounce | 650 / 797 ms |
| Longest frame gap during flip plus autosave | 33 / 17 ms |

## Missing and limits

- Undo history is not persisted; reload restores layers, masks and properties only. Two tabs share one autosave, last writer wins.
- Layers are document sized: content moved or transformed off the canvas is lost (undo restores it).
- No layer groups, adjustment layers, text or shape re-editing, guides, rulers, channels, PSD or other layered interchange, colour management (8 bit sRGB, metadata dropped).
- Images above 16 megapixels are scaled down on open.
- Selection, fill, wand, merge, rotate and resize run on the main thread (up to about 250 ms at 12 MP) without progress or cancel.
- Painting and selecting on the canvas need a pointer; transform, curves, layers and filters are keyboard reachable.
- Tested in Chromium only, touch through emulation; Firefox, Safari, real touch devices and a real pen are untested.
- A TypeScript proof of concept, not the raster plugin: no artifact schema, event sourcing, collaboration or shared UI framework.

## Second round (2026-12-27, 13:13 CET)

- Verify: `node verify.mjs` runs `verify.mjs`, `verify-more.mjs`, `verify-next.mjs`: 114/114 in headless Chromium. `POC_SITE=<dir>` checks another build (`node build.mjs <dir>`), `POC_LIGHT=1` skips the 12 MP suites.
- Data safety: one record per document in IndexedDB, a Web Lock per open document, a revision check before each write. A second tab starts its own document; opening a locked one works on a copy. Recent documents can be reopened and deleted. Undo history is persisted up to 384 MB and 60 steps. A full quota shows a notice. Documents autosaved by the first round's database are not read.
- Layers keep off-canvas content (move, crop). Selection, fill, wand, bucket, merge, rotate, resize, transform, mask inversion, export and project encoding run in workers with progress and cancel; no main-thread task of 50 ms or more was observed for those on 12 MP.
- Editable text and shape layers, groups, adjustment layers (brightness/contrast, levels, curves, invert), keyboard operation of the canvas with announcements, visible notice when an image above 16 MP is scaled down, one-row toolbar at 1024 px.
- Firefox: the installed Playwright build does not launch here ("Could not find profile folder"). WebKit is not installed. Neither is tested.
- Limits: history size bound drops the oldest steps; rotate, flip and resize rasterize text and shape layers; groups composite isolated; no hue/saturation adjustment layer; recent documents are never pruned automatically; opening an image, undo/redo and autosave stay on the main thread (longest frame gap seen with autosave 50 ms).
