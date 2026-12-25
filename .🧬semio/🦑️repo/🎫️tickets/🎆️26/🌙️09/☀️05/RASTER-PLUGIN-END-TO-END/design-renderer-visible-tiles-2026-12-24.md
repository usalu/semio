# 🔭️ Renderer: only the visible tiles, at the right level (raster-colour, 2026-12-24)

By reading `/private/tmp/l3`. Nothing built, run or measured. Case throughout: a **50 MP photo (8688×5792) on a 4K screen (3840×2160 device pixels)**.

Short names: `engine` = `🧰️framework/🔨️modules/🗺️surface/🎨️paint` (browser wasm), `host` = `…/🧱️elements/🖌️Paint2dHost` (React), `tiles` = `🔲️pixels/🧱️tiles`.

## 1. Today

**A 50 MP picture cannot be shown at all.** `engine/📥️image-upload` refuses any picture above 16,777,216 px (`begin`, `show_placeholder_key`, `begin_canvas_image_key`). Below that limit everything is document-sized.

RGBA of 8688×5792 = 50,320,896 px = **201 MB**. What would be held if the limit were simply raised:

| Held | Where | Bytes |
| --- | --- | --- |
| Decoded picture, per distinct image | `engine` `buffers.paint` | 201 MB each |
| Composite output, plus the job's canvas while compositing | `engine/🧩️compositing` | 201 + 201 MB |
| One canvas per image in the Canvas2D fallback | `🖼️canvas/…/🖌️canvas-2d-session` `image_source` | 201 MB each |
| Pending-strokes, live-stroke, region, above-layer canvases and their `ImageData` | `host/✍️editing` | 201 MB each |
| Retouch preview: original copy and `ImageData` | `host/✍️editing` | 402 MB |
| Selection/mask canvas and clip canvas | `host/✍️editing` | 201 MB each |

Three layers and one stroke: about 1.4 GB. The engine's ceiling is 2.5 GiB (1.5 GiB on machines reporting ≤ 4 GiB), so it degrades by refusing pictures.

Transport: the guest loads tiles, sends changed tiles as PNG in base64 inside a scene string (`🚪️io/🎞️scene-projection`), 16 tiles per frame on load (`BATCH_TILES`), and the engine assembles whole pictures again. 3,128 tiles (68×46) / 16 = 196 frames, at least 3 s.

**Is there a pyramid?** Not stored: `TiledImageRef` is `{width, height, root}`, 128 px tiles in 16×16 blocks, one level. But two pieces exist and **nothing uses them**:
- `🏠️host/🧰️owned/🧱️resident-tiles/🔎️reduced`: per-tile halving (alpha-weighted mean of 2×2), local cache keyed by tile digest, 8 MiB, "never written into a document or the shared store", TS twin.
- `🔲️pixels/🧩️compositing/🪟️bounded`: `BoundedView` composites a layer stack into 256 px output tiles for a looked-at rectangle plus margin, under a source-tile budget, keeps what lies below the active layer, invalidates by `touch(layer, area)`, TS twin.

The design is mostly to connect these, not to invent.

## 2. Target data flow

```
guest (document) ──scene: layer tree + per image TiledImageRef (root digest)──▶ engine
blob store ◀──tile blobs by digest── engine tile source (decode, BLAKE3 check)
engine: base tiles ─▶ level tiles ─▶ composite tiles (screen level) ─▶ one viewport-sized surface
```
The scene carries references, never pixels. The engine pulls only the blobs the view needs. An edit arrives as a new root; `diff_tiles` names the changed tiles without descending unchanged subtrees. **Assumption to verify first:** the renderer can read the browser blob store the guest writes (or gets a blob port of its own). If not, the fallback is raw tile bytes pushed by digest; PNG and base64 should go either way.

## 3. Levels

- Level L halves level L−1; extent `ceil(w / 2^L)`. 8688×5792 → 4344×2896 → 2172×1448 → 1086×724 → 543×362 (level 4, stop when the longer side ≤ 1024).
- A level tile is **128×128 again**: the 2×2 children halved with `Reduced::halve` and joined. (Today's cache halves a tile in place, so at level 4 it would draw 3,128 pieces of 8×8.) Key: hash of the four child digests or uniform values, so identical content is computed once and an edit invalidates exactly its ancestors by construction.
- **Derived, never stored in the document.** Computed by the engine, one parent tile per step, cancellable.
- **Persisted local-only** (cache keyed by content, safe to delete): without it the first fit view of a 50 MP photo must read all 3,128 base tiles. Import should fill it, since the pixels pass through anyway.
- Incremental on a stroke: a dab over n base tiles changes at most ⌈n/4⌉+2 parents per level; four levels of a 300 px brush are a few tiles each.
- All levels together add 1/3 of the base (67 MB at 50 MP); only what is viewed is resident.

## 4. Which tiles

- `s = camera.zoom × devicePixelRatio`; `L = clamp(floor(log2(1/s)), 0, Lmax)`. So one level pixel covers between 0.5 and 1 device pixel... at most 2× minification, which bilinear sampling handles.
- Visible rectangle: the viewport's corners taken into document space (covers view rotation and mirroring), then into level tile indices, plus a margin of one tile.
- Fit view here: s = min(3840/8688, 2160/5792) = 0.373 → **L = 1**, picture 4344×2896 = 12.6 Mpx.
- 100 %: s = 1 → L = 0, the viewport's 8.3 Mpx plus margin.
- Far in (s > 1): level 0, nearest sampling.
- Order: centre outwards; drop queued work when the camera moves.

## 5. Cache budget

One byte budget for the session, least recently used first, pinned: visible set and the coarsest level (the rule `🗺️tiled-map/🧩️tiles` already uses for map tiles; `tiles/🪣️cache` `TileCache` already enforces a budget).

| Pool | Budget | Why |
| --- | --- | --- |
| Decoded base tiles | 128 MB | 2,048 tiles; a 100 % view of one layer is 31×18 = 558 |
| Level tiles | 64 MB | fit view of one layer at L1: 34×23 = 782 tiles = 51 MB |
| Composite tiles (256 px) | 64 MB | 4K at 100 %: 17×11 = 187 tiles = 49 MB |
| Below-the-active-layer composites | 64 MB | stroke redraw without recompositing the stack |
| Coarsest level per image | ~1 MB each | 543×362 = 0.8 MB |

About **320 MB, independent of picture size**; more layers cost time, not memory, because a layer's tiles can leave once the composite tiles exist. The viewport surface itself is 33 MB. Halve the pools on machines reporting ≤ 4 GiB.

## 6. Compositing per tile

`BoundedView` over a `TileOrigin` that serves level-L tiles, with layer transforms, offsets and mask placements scaled by 2^−L.

- Normal and blend modes, masks, clipping, groups, fill content: the shared stack job already does them per tile. **At L > 0 the result is a preview**: halve-then-composite differs from composite-then-halve for non-linear blend modes and partial coverage. Level 0 is exact; export is the guest's and untouched.
- Adjustment layers: need the seeded bounded view (`bounded-view-seeded-adjustment.patch`, applied to l3 by raster-build; its law never ran).
- **Layer styles are the gap**: `BoundedView::new` takes layers only. A style needs its source over the tile grown by the style's reach (shadow offset + blur, outline width). Render the style plane per tile with that halo, radii scaled by 2^−L. Reach is bounded by the style limits, so the halo is a finite number of tiles.
- Filters are baked into pixels by the guest; nothing to do here.

## 7. Live brush, retouch, previews

- The stroke paints into **copy-on-write level-0 tiles** under the dabs, not a document canvas; their parents are halved for display; `touch` marks the composite tiles. A 300 px dab touches at most 4×4 = 16 base tiles = 1 MB.
- Retouch (clone, heal, smudge) reads the same base tiles around the dab; no `original` copy.
- On commit, the preview tiles stay until the new root's tiles have the same digests or have arrived (today's handover rule, per tile).
- Selection, quick mask: coverage as tiles; marching ants and tint only for the visible rectangle.
- Pen, transform box, text caret: vector overlays on the viewport-sized canvases that already exist (`draw.current` sizes them to frame × dpr).

## 8. Pan and zoom without blank areas

1. Draw, back to front: coarsest level (pinned, always there once loaded), then any cached tiles of other levels, then the current level. A missing tile shows the coarser picture, never a hole.
2. Pan: margin of one tile, prefetch one more in the pan direction.
3. Zoom: keep the old level on screen, scaled, until the new level's tiles for a region are ready; replace region by region.
4. First open before the local level cache exists: show the import's thumbnail or the hatched placeholder with progress; fill from the centre outwards.

## 9. Speed (arithmetic; rates are assumptions, not measurements)

| Case | Work | Estimate |
| --- | --- | --- |
| Pan/zoom frame, cached | ≤ 187 textured 256 px tiles | within 16 ms on a GPU; verify on Canvas2D |
| Fit view, levels cached | 782 tiles × 64 KiB decode = 51 MB, composite 12.6 Mpx per layer | at an assumed 200 Mpx/s: 63 ms per layer, shown progressively |
| Fit view, no level cache | all 3,128 base tiles = 201 MB through decode and halving | a few seconds; hence fill the cache at import |
| 100 % view | 558 tiles = 37 MB, composite 8.3 Mpx per layer | 40 ms per layer |
| Stroke redraw, 300 px brush | ≤ 9 composite tiles = 0.6 Mpx, above the cached backdrop | 3 ms per layer above the backdrop |

## 10. Laws (language-neutral fixtures, Rust and TS)

- Level selection: rows of (zoom, dpr, extent) → L.
- Visible set: rows of (camera, rotation, viewport, extent) → tile ids, including edges.
- Level tile = join of the halved children, byte for byte; third-party check against sharp's 2×2 reduction within a stated tolerance.
- Level 0 composite equals the whole-canvas composite byte for byte; L > 0 within a stated tolerance of its downsample.
- A scripted pan/zoom never exceeds the budget, and dropping every cache reproduces the same frame.
- No holes: once the coarsest level is in, every visible document pixel is covered in every frame.
- A dab marks exactly the composite tiles its rectangle reaches, and only their ancestors are recomputed.

## 11. Steps

| # | Step | Size (estimate) | Risk |
| --- | --- | --- | --- |
| 1 | Spike: renderer reads tile blobs by digest; vello draws a few hundred tiles; Canvas2D fallback too | ~200 lines | **decides the design** |
| 2 | Level tiles (joined parents) in `reduced`, local persisted cache, import fills it | ~300 lines | low |
| 3 | Level selection and visible set with fixtures | ~150 lines | low |
| 4 | Engine draws through `BoundedView` for documents without styles; scene carries roots; whole-picture path removed | ~900 lines, engine host and scene projection | high |
| 5 | Styles with halos, adjustment seeding in the view | ~350 lines | medium |
| 6 | Live stroke, retouch, pending strokes on tiles; delete the document-sized canvases | `host/✍️editing` rewrite, ~1,000 lines | high: most behaviour lives here |
| 7 | Selection, quick mask, transform preview, navigator, colour pick on tiles | ~500 lines | medium |
| 8 | Remove the 16 MiPx upload limit and `picture_budget`; browser checks on 12 and 50 MP | small | |

Steps 2 and 3 are independent of the rest and can start now. The limit comes off only with step 8: before it, raising it just moves the failure to memory.

## Also affected, outside the renderer
The guest keeps its own decoded pictures (`resident-tiles`: 96 MiB loaded, 96 MiB made). One 50 MP picture is 201 MB, so the guest must not need it whole for any view; after step 4 the view no longer asks it to.

## Not read
`vello` image upload and atlas limits (an image atlas with a side limit would not take 8688 px whole: irrelevant after tiling, decisive before); how the renderer could reach the blob store; the native wgpu host; `Paint2dHost` transform, pen, content, symmetry and text-editor overlays in detail; the navigator and `Overview`'s users; whether `BoundedView` handles every stack feature the engine compositor does.
