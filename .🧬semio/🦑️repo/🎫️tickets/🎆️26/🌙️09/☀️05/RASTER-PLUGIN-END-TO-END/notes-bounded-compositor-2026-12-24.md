# 🪣️ Bounded memory in the raster editor (finding 26) — 2026-12-24, second round

**No Rust was compiled or run.** TypeScript ran with the pinned `bun` 1.4.2 in `/private/tmp/m1`, one small batch at a time, each below 300 MB.

**The finding is still only partly solved, and the first and largest point of the second order is not done: there is no eviction.** Guest and host keep what they loaded and refuse beyond the ceiling.

## Patches

| Patch | Applies to | Content | Check |
| --- | --- | --- | --- |
| `bounded-compositor-a-on-l3.patch` (27 files) | `l3` | what the editor uses: shared tiles, released assembled images, one ledger for the process, ceiling and messages | `patch -F0` clean |
| `bounded-compositor-b-on-l3.patch` (15 files) | `l3` + A | bounded compositor with under-cache, Rust and TypeScript, one new crate. **Nothing in the editor uses it**; leave it out if it does not build | clean on A |
| `bounded-compositor-host-on-l1-tiles-host.patch` (7 files) | `l1-tiles-host` | host ceiling, wording in the wgpu shell | dry run clean |

The dry run on `l3` was last clean at 08:49; it was still being assembled (colour patches). `bounded-compositor-on-r6.patch` is superseded by A and B.

## The six points

| # | State |
| --- | --- |
| 1 eviction in guest and host, 512/256 MB | **not done** (see below) |
| 2 Rust twin, used by the editor, under-cache | twin and under-cache written; **not used by the editor** |
| 3 reduced levels when zoomed out | **not done** |
| 4 whole-image operations tile by tile | **not done**; only the reference has row bands |
| 5 one budget for the process, display PNGs counted | done (guest) |
| 6 wording in the wgpu shell | done |

### Why 1 is not done

Only asynchronous `blob-load` exists, so an evicted tile cannot come back inside a synchronous reader. Several commands already load their sources first (`BlobTraffic::load`: flatten, copy, geometry, mask from selection), which is the good news. What still pins or assumes pixels:

1. `TileDelivery` keeps its tiles for the life of the asset; it needs `release()`, and the loader needs to tell "shown" from "loaded" so that a released image is not delivered again.
2. The scene projection keeps the earlier `TilePixels` of every slot to find changed tiles; it has to keep digests.
3. Export does not load its sources; it has to fetch the tiles of one row band, composite, drop (the bounded view's `rows`, with an asynchronous origin). That is a new state machine in `📤️export/🧵️work`.
4. Host: surface paint keys whole `PixelImage`s; painting, picking, damage comparison and styles read them flat. They have to become tiles with their PNG bytes kept, which touches most of the crate.

I judged that writing all four without a compiler would most likely leave `l3` not building. Order I would take, each compiled before the next: 2, 1, 3, then 4 with the bounded view as the host compositor. Until then 512 MB must **not** be set: without eviction it shows fewer than 8 layers of 4000×4000.

## 1. Who held pixels (before)

One 4000×4000 RGBA layer = 64 MB. `S` = `…/✳️any/🧬️schema`, `X` = `…/✳️any`, `H` = `🔨️modules/🏠️host/🧰️owned`, `P` = surface paint in `l1-tiles-host`. Line numbers are of the unpatched trees.

| Holder | Where | Copies per image | How long |
| --- | --- | --- | --- |
| guest: decoded tiles | `H/🧱️resident-tiles/🦀️.rs:34,529`; shared with the asset (`S/🧩️tile-delivery/🦀️.rs:49`) | 1 | as long as the document names the image |
| guest: assembled whole image | `S/🧩️tile-delivery/🦀️.rs:30,77` | +1 once anything read it whole | as long as the asset |
| guest: compositor preparation (flatten, merge, export, media) | `X/🚪️io/🧩️composite-and-media/🧵️prepare/🦀️.rs:50-52`; blocking form `…/🦀️.rs:51,138` | +1 per image | the operation |
| guest: compositing buffers | `🔲️pixels/🧩️compositing/🦀️.rs:65,176` | 256 samples per nesting depth | the job. **Not** one buffer per layer |
| guest: compositor output | `…/🧩️compositing/🦀️.rs:179` | banded export: one tile row (≤ canvas × 256 × 4); flatten, merge: the canvas (64 MB) | the job |
| guest: blobs | `H/🧱️resident-tiles/🦀️.rs:15-18` | ≤ 96 MB fetched, ≤ 96 MB made, 8 MB materializer, 8 MB reduced | session |
| guest: PNG of every tile (display batches) | `S/🧩️tile-delivery/🦀️.rs:38`; `X/🚪️io/🎞️scene-projection/🦀️.rs:64-65` | compressed; **near raw size for noisy images** | as long as the asset |
| guest: thumbnails, navigator | 96 px overview per layer; the navigator is fed by the canvas message | < 0.1 MB | session |
| guest: undo | references (digests) to changed tiles, blobs in the store | no decoded copy | — |
| messages | PNG per tile or changed tile, base64 text | transient | per pass |
| host: decoded pictures | `P/🖥️raster-host/🦀️.rs:8` | 1 (+1 for the painted layer while a stroke is held, `P/✍️gesture/⏳️settling/🦀️.rs:54`; +1 for old versions the last composite plan names, `P/🧩️compositing/🦀️.rs:84`) | as long as the key is shown |
| host: composite output, job canvas | `P/🧩️compositing/🦀️.rs:59,90,243` | union of layer bounds (not the view), up to 2 × 64 MB | session |
| host: textures, canvas | the composite as one GPU image; a 1920×1080 backbuffer (8 MB) | — | frame |

## Table: image bytes, layers of 4000×4000, view 1920×1080 (computed, not measured)

The ceiling is 1536 MiB per process. It now counts each decoded tile once however many images share it, **and** the display PNGs, so how many layers fit depends on how well they compress: PNG at 0 %, 10 % or 100 % (noise) of the raw size.

| Layers | 1 | 10 | 20 | 40 |
| --- | --- | --- | --- | --- |
| guest before any patch, showing | 64 MB | 640 MB | 1.28 GB | 2.56 GB |
| guest before any patch, export after a whole read | 192 MB | 1.92 GB | 3.84 GB | 7.68 GB (abort) |
| guest after, PNG ≈ 10 % | 70 MB | 704 MB | 1.41 GB | ≈ 1.6 GB: about 22 loaded, 18 refused |
| guest after, noise | 128 MB | 1.28 GB | ≈ 1.6 GB: about 12 loaded | about 12 loaded |
| guest export after | tiles only | tiles only | tiles only (noise: refused) | refused with a message |
| host pictures before | 64 MB | 640 MB | 1.28 GB | 2.56 GB |
| host pictures after | 64 MB | 640 MB | 1.28 GB | 1.60 GB (25 shown, the rest refused) |
| bounded view (reference, unused) | ≤ source budget (512 MB) + ≈ 14 MB output tiles, + 2 MB per output tile under an active layer (≈ 108 MB at 54 tiles) | | | |

Beside these: the host canvas (≤ 128 MB), guest blobs (≤ 208 MB), the scene projection's encoded copies of the PNGs (not counted), at most 2 assembled whole images (128 MB, not counted).

Limits of the ledger: an image is admitted by its decoded size, its PNGs are added as they are made, so the ceiling can be passed by the PNGs of the images in flight. A refused image is tried again when an image leaves the loader's own set, not as soon as any other holder frees memory. Undo history that keeps old assets alive counts, as it should.

## What A and the host patch change

- Compositor preparation reads shared tiles (`RasterSourceLease::Tiled`); assembled whole images are released except the last 2; `TilePixels` tiles are `Arc<Vec<u8>>`.
- One ledger (`…-raster-tile-delivery`, `held_image_bytes`) for all loaders; the per-job budget is gone. A Rust law for it, uncompiled.
- Refusal: fault `Memory`, lane `"state":"memory"`, notice `raster.tiles.memory`, EN/DE in panel, React and now the wgpu paint surface (`PaintImageState::Memory`, engine `paint2d_memory_refused`, fixture words).

## What B adds (unused)

- The compositor splits a stack without changing a sample: `CompositeJob::split(seed, keep)` / `take_samples`, `cull` knows a seeded backdrop; TypeScript `CompositeSplit`. What is kept are the compositor's `f64` samples, not 8-bit pixels.
- `BoundedView` (crate `semio-framework-pixels-bounded`, TypeScript twin): tiles through the cache, output tiles for view and margin, `activate` keeps what lies below, `touch`, cancel, row bands.
- A budget below what one pixel row of all layers touches (about 8 MB for 40 layers) makes the LRU reload every row.

## Tests (TypeScript only)

| Law | Result |
| --- | --- |
| bounded view: fixture, equal to the whole stack at tiny budget with pans, row bands, one changed tile, every split, under-cache composites only the active layer and above, 40 layers of 4000×4000 under 8 MiB, 12 blend modes against `sharp` | 9 pass |
| cache law | pass |
| compositing 59, stack 19, tiles 2, auto-pick 27, live-stroke 7 | pass |
| first round: tile, shared-tile, materialize oracle, pending-layer, changed-tiles, delivery, asset-door | pass then, sources unchanged since |
| `📢️fault-notices` | 5 fail as on untouched `r6` (run in round one) |

Not run: `tsc` (the machine's memory rule), vitest of `Paint2dHost`. **No Rust law has run**, including the Rust twin, the split in the compositor, the ledger, the shared tiles and both ceilings. Cargo locks and crate limits not checked.

