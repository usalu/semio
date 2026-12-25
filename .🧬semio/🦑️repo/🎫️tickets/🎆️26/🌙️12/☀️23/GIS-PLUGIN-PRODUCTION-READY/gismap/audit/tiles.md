# 🗺️ Map tiles audit (read-only)

Scope: LOD, fetch, cache, eviction, offline, fetch errors and retry, loading and progress, cancellation, OSM and OpenFreeMap attribution, dev proxy vs production tile URLs, native and browser WGPU tile fetch.
Paths are relative to the repo root `/Users/ueli/Documents/semio`. `TH` abbreviates `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost`. `GM` abbreviates `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap`.

Method: read-only (`git grep`, `cat`, `sed`). Nothing was built, tested or run. The OSM Tile Usage Policy and the OpenFreeMap terms were not checked live, so gap 4 and the exact attribution wording in gap 1 are marked as needing verification.

## Ranked gaps

| # | Severity | Gap | Where |
|---|---|---|---|
| 1 | Critical (legal) | No on-screen attribution for OSM raster or OpenFreeMap vector tiles | `TH/🟦️.tsx:32-62` |
| 2 | High | No loading, progress or tile-error feedback; failures are silent | `TH/🟦️.tsx:30-62`, `TH/🖼️map-renderer/🟦️.ts:249-250, 266-270, 288-293` |
| 3 | High | Dev tile proxy accepts unbounded z/x/y and has no negative cache or global concurrency cap | `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🛰️tile-proxy/🟦️.ts:136, 144-147, 86-92` |
| 4 | High (verify policy) | Bulk prefetch of z0–13 raster tiles from the public `tile.openstreetmap.org` | `GM/🗺️tiles/🟦️.ts:128-146, 193-270`; default bounds `GM/🗺️tiles/🧬️schema/🔣️.json` |
| 5 | Medium-High | Production bundle mode returns 404 on cache miss, with no fallback; production mode not verified | `🛰️tile-proxy/🟦️.ts:157-161, 221-246` |
| 6 | Medium-High | Native renderer silently gets no tiles when `SEMIO_ASSET_BASE_URL` is unset or not `http://127.0.0.1:<port>` | `native-asset-stream/🧭️tile-proxy-url/🦀️.rs:4-15`, `native-asset-stream/🦀️.rs:23-25, 47-50` |
| 7 | Medium | Prefetch writes non-atomically and treats existence as valid, so a truncated tile is never repaired | `GM/🗺️tiles/🟦️.ts:144, 188, 230` |
| 8 | Medium | Prefetch has no retry and leaves silent holes; failures are counted, not recorded | `GM/🗺️tiles/🟦️.ts:139-141, 180-182, 257, 262` |
| 9 | Medium | No reconnect recovery; after two retries tiles stay missing until the next camera or revision change | `TH/🖼️map-renderer/🟦️.ts:175-206, 288-293` |
| 10 | Medium | Browser/TS fetch reads an unbounded body; Node and Vite enforce a 2 MiB cap | `TH/🖼️map-renderer/🟦️.ts:252` vs `GM/🗺️tiles/🟦️.ts:107-126`, `🛰️tile-proxy/🟦️.ts:31-50` |
| 11 | Medium-Low | Retry policies differ across TS, native and Node, with no backoff jitter and no `Retry-After` anywhere | `TH/🖼️map-renderer/🟦️.ts:12-13, 250`; `native-asset-stream/🦀️.rs:88, 145` |
| 12 | Low | JS byte cache has no pinning; visible tiles can be evicted and refetched | `TH/🗃️tile-cache/🟦️.ts:9-22`; `TH/📐️map-parsing/🟦️.ts:42-43` |
| 13 | Low | Leaked upstream body on non-OK response in prefetch | `GM/🗺️tiles/🟦️.ts:139-141` (the Vite proxy cancels at `🛰️tile-proxy/🟦️.ts:90`) |
| 14 | Low | Inconsistent per-request budgets: 12 s (TS), 15 s (native), 30 s (Node and Vite) | `TH/🖼️map-renderer/🟦️.ts:13`; `native-asset-stream/🦀️.rs:~123`; `GM/🗺️tiles/🧬️schema/🔣️.json` `requestMs` |
| 15 | Info (verify) | `/osm` production origin not found in repo; a fixture points at a different route | `🧰️framework/🔨️modules/🖼️assets/🌐️published-page/🟦️.ts:46-55`; `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧫️fixtures/published-assets.json:25` |

## Details

### 1. Critical (legal): no attribution on screen
- `TH/🟦️.tsx:32-62` renders the canvas, marquee, context menu, popup and renderer-failure panel. There is no attribution element.
- Repo-wide `git grep` over `🧰️framework` and `✏️s` for `attribution`, `©`, `OpenStreetMap` and `OpenFreeMap` finds only the provider constants (`GM/🗺️tiles/🟦️.ts:24, 28`), the GIS policy module doc (`GM/🗺️tiles/🌍️gis-policy/🦀️.rs:1`) and the Rust `OpenFreeMap` comments. The only `©` hits are unrelated.
- The GIS dev entry (`✏️s/🧑‍💻dev/🎭️variants/🌍️gis/🚀️entry/🗺️map.ts`, `🧩️boot.ts`) and the variant `index` have no attribution either.
- Fix: add a TiledMapHost attribution control, fed by provider metadata declared in the scene (raster and vector separately). Use the OSM text ("© OpenStreetMap contributors", linked to the copyright page) and the OpenFreeMap or OpenMapTiles text, with en and de labels. Keep it visible in screenshots and exports. Add a component test. Verify the exact wording against the current OSM and OpenFreeMap terms.

### 2. High: no loading, progress or error feedback
- `TH/🟦️.tsx:30-62` has no loading state, no progress and no tile-error state. The only failure UI is the renderer-unavailable panel at `:35-40`.
- `TH/🖼️map-renderer/🟦️.ts:249-250`: 404 or 410 is silently recorded as a permanent miss. `:266-270`: any thrown error silently schedules a retry. `:288-293`: after two retries (250 ms, 1000 ms) the failure is dropped.
- Fix: publish per-kind `{pending, failed, cancelled}` counts from `MapRenderer` into component state. Render a subtle progress indicator and a cancel control, plus an "N tiles unavailable, retry" action. This is required by the repo's immediacy rule.

### 3. High: dev tile proxy is unbounded
- `🛰️tile-proxy/🟦️.ts:136` matches any `\d+/\d+/\d+`. `:144-147` never checks that z is within the spec's max zoom (19 raster, 14 vector, per `GM/🗺️tiles/🟦️.ts:21-23`) or that x and y are below 2^z.
- `:86-92`: a 404 or upstream error is returned without being cached. Every repeat request goes upstream again.
- `:162-163`: the download dedupe key is per exact coordinate, and no global concurrency limit exists. Each distinct coordinate therefore fans out to `tile.openstreetmap.org`.
- `:92` passes upstream status codes through (for example 429 without `Retry-After`).
- Fix: validate z, x and y against the spec and the zoom policy. Add a negative cache with a TTL. Add a global semaphore. Honor `Retry-After` on 429.

### 4. High (verify policy): bulk prefetch of OSM raster tiles
- `GM/🗺️tiles/🟦️.ts:128-146` and `:193-270` download a systematic tile set from `tile.openstreetmap.org` (Switzerland by default, z0–13, concurrency 4, 120 ms delay). Defaults are in `GM/🗺️tiles/🧬️schema/🔣️.json`.
- The OSM Tile Usage Policy restricts bulk or prefetch downloads from the public tile servers. I could not check the current text in this read-only audit, so verify it.
- Fix: for offline use, switch to a licensed provider or a self-hosted or extracted tile source. Otherwise restrict the cache to on-demand tiles.

### 5. Medium-High: production bundle mode and offline coverage
- `🛰️tile-proxy/🟦️.ts:157-161`: in `bundle` mode a cache miss returns 404 with no upstream fallback.
- `:221-246`: the build copies the entire cache directory into `dist`. Production coverage is therefore exactly what was prefetched.
- The repo does not show which delivery mode production uses. The `AssetDeliveryModeV1` type is at `🧰️framework/🔨️modules/🖼️assets/🔍️resolver/🧭️dispatch/🟦️.ts:13`.
- Fix: declare offline coverage explicitly, show an "outside offline coverage" state in the UI, and decide per mode whether a miss falls back to a provider.

### 6. Medium-High: native renderer fails silently without the asset base
- `native-asset-stream/🧭️tile-proxy-url/🦀️.rs:4-15` only accepts `http://127.0.0.1:<port>` as the asset base. Any other value returns `None`.
- `native-asset-stream/🦀️.rs:47-50` then passes the relative `/osm/...` URL through, and `:23-25` resolves it to a repo-relative filesystem path (`CARGO_MANIFEST_DIR/../../../../../osm/...`). No tile is loaded and no error reaches the user.
- The web path has the same shape. `GM/🪟️windows/🗺️map/🦀️.rs:86-93` rewrites the template only when `SEMIO_ASSET_BASE_URL` is set. Otherwise the relative default from `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🗺️tiled-map-scene/🦀️.rs:158-165` is used, and resolution depends on the published-page origin map.
- Fix: fail loudly with a typed error when the base is missing or unsupported, and add a test for that case.

### 7. Medium: non-atomic prefetch writes
- `GM/🗺️tiles/🟦️.ts:144` and `:188` call `writeFile` straight to the final path. `:230` treats existence as "cached". A crash mid-write leaves a truncated tile that is never repaired.
- The Vite proxy is atomic: `🛰️tile-proxy/🟦️.ts:99-108` stages to a temp file and links it. The two paths are inconsistent.
- Fix: stage then rename in the prefetch, and validate the file (size or magic bytes) before treating it as cached.

### 8. Medium: prefetch has no retry and leaves silent holes
- `GM/🗺️tiles/🟦️.ts:139-141` and `:180-182` return `false` on any non-OK response. `:257` swallows errors with `.catch(() => false)`. `:262` only increments a counter. No retry pass and no persisted failure list exist.
- Fix: retry 408, 425, 429 and 5xx with backoff, persist a failure manifest, and provide a re-run that fills only the gaps.

### 9. Medium: no reconnect recovery
- No `online`, `offline` or `visibilitychange` listener exists in the TiledMapHost files (grep of the non-test files).
- Refresh is triggered only by pan, zoom, pointer and revision changes (`TH/🖼️map-renderer/🟦️.ts:175-206`; callers in `TH/👆️map-pointer/🟦️.ts` and `TH/🎞️map-render-effects/🟦️.ts`).
- After the two retries are exhausted, a map that stays still never recovers when the network returns.
- Fix: add an `online` listener and a visibility listener that call `scheduleRefreshTiles()`. Keep a slower background retry with backoff.

### 10. Medium: unbounded body in the browser and TS path
- `TH/🖼️map-renderer/🟦️.ts:252` calls `res.arrayBuffer()` with no size cap. Node (`GM/🗺️tiles/🟦️.ts:107-126`) and the Vite proxy (`🛰️tile-proxy/🟦️.ts:31-50`) both enforce `tileBytes` (2 MiB).
- Fix: reuse a bounded streaming reader in the browser path.

### 11. Medium-Low: retry policies differ
- TS (`TH/🖼️map-renderer/🟦️.ts:12-13, 250`): retries 408, 425, 429 and ≥500, at fixed 250 and 1000 ms, with no jitter.
- Native (`native-asset-stream/🦀️.rs:88, 145`): retries 408, 429, 500, 502, 503 and 504, at 200 and 800 ms.
- No tile path reads `Retry-After` (grep returned no tile-related hits).
- Fix: one shared policy with exponential backoff, jitter and `Retry-After`, defined schema-first.

### 12. Low: JS byte cache has no pinning
- `TH/🗃️tile-cache/🟦️.ts:9-22` evicts the oldest entry regardless of visibility. The caps are 64 MiB raster and 96 MiB vector (`TH/📐️map-parsing/🟦️.ts:42-43`).
- The Rust side defines `pinned_tile_keys` (`🧰️framework/🔨️modules/🗺️surface/🗺️tiled-map/🧩️tiles/🦀️.rs:147-155`). I did not verify whether the wasm session uses it, so treat this gap as provisional.
- Fix: pin visible tiles and their ancestors on the TS side as well.

### 13. Low: leaked upstream body
- `GM/🗺️tiles/🟦️.ts:139-141` returns without cancelling the body. The Vite proxy does cancel (`🛰️tile-proxy/🟦️.ts:90`). Fix: cancel the body.

### 14. Low: inconsistent budgets
- 12 s in TS (`TH/🖼️map-renderer/🟦️.ts:13`), 15 s in native (`native-asset-stream/🦀️.rs` around line 123), and 30 s (`requestMs`) in Node and Vite. Fix: one schema-owned value.

### 15. Info (verify): production origin for `/osm`
- The repo routes `/osm` to `tile.openstreetmap.org` (dev), declared in `🌎️hub/🧩️compositions/🌍️gis/🧩️component/📦️packages/🦀️rust/Cargo.toml:57-72`. The dev entry is `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/🚀️entry/🗺️map.ts`, and it contains no tile logic.
- The published-page origin map (`🧰️framework/🔨️modules/🖼️assets/🌐️published-page/🟦️.ts:46-55`) has no `/osm` entry in any code I read.
- A fixture (`✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧫️fixtures/published-assets.json:25`) references `map.assets.semio-tech.com/osm/tiles.mvt`, which does not match the `{z}/{x}/{y}` route. Verify which is correct.

## What is solid (verified)
- Byte-bounded LRU accounting (`TH/🗃️tile-cache/🟦️.ts:9-22`), with unit tests at `TH/🧪️tests/🧩️component/🟦️.ts:151-191`.
- Cancellation: `cancelRefresh` on LOD change and new revision (`TH/🖼️map-renderer/🟦️.ts:209-212`), `dispose` (`:337-345`), and the prefetch abort signal (`GM/🗺️tiles/🟦️.ts:209, 252-253`).
- The Vite proxy deduplicates in-flight downloads (`🛰️tile-proxy/🟦️.ts:115-130`) and writes atomically (`:99-108`).
- Native retries are bounded to two (`native-asset-stream/🦀️.rs:88`).

## Suggested order
1. Attribution (gap 1), then loading and error state (gap 2). Both are user-visible and required.
2. Harden the dev proxy (gap 3) and make prefetch atomic and retried (gaps 7–8).
3. Resolve the OSM policy question (gap 4) before building offline packs.
4. Fix native and production delivery (gaps 5–6), then the reconnect and retry policy (gaps 9–11).
