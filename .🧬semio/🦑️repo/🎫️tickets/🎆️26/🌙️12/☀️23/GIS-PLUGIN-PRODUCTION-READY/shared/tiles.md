# 🛰️ Map tiles: static raster delivery and tile proxy limits

## ⚠️ Run before any site build
`repo run @semio-tech/s-dev-composition:generate` (writes `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/`). The sites read the generated catalog, so until it runs `/osm` lacks `staticDelivery: "direct"`: with the raster prefetch gone, a bundle would show blank Image/Combined modes.

## A. Design
- Both sites are `bundle` mode, open in `combined` (gismap map window default) and draw tiles through the React `TiledMapHost`. No CSP or COEP on the published pages, so the browser may request OSM directly. Attribution (en/de) already exists in `🧾️map-attribution`.
- `/osm` declares `staticDelivery = "direct"` (hub GIS `Cargo.toml`). A bundle build copies no cached tile for it and defines `SEMIO_DIRECT_ROUTES`; `publishedPageUrl` resolves the route to the upstream.
- For a direct raster upstream the renderer does no look-ahead prefetch and never uses `cache: "reload"` (OSM policy: no prefetching, no no-cache headers).
- Site builds prefetch vector tiles only; the vector completeness checks stay.

## B. Proxy limits (`TILE_PROXY_TRANSPORT_LIMITS_V1`)
404/410 remembered 60 s, other failures 5 s, at most 4096 entries; 6 concurrent requests per upstream, queue 1024; `Retry-After` honoured up to 300 s (429 always holds the upstream, 503 only with the header). `maxZoom`: osm 19, vt 14, dem 15. Sources: OpenFreeMap TileJSON https://tiles.openfreemap.org/planet ; joerd https://github.com/tilezen/joerd/blob/master/docs/use-service.md ; OSM 19 from https://leafletjs.com/examples/quick-start/ (no statement on the OSMF policy page).

## Changes needed in `🗿️artifacts/🗺️gismap/` or `🗺️surface/`
None.

## Open
- Dev (`fetch` mode) still lets the renderer look ahead on `/osm` through the local proxy, which forwards it to OSM. Skipping raster look-ahead for that route too would need the renderer to know the upstream policy.
- The proxy keeps cached tiles without revalidating upstream cache headers.
- A browser test against a built site would now reach tile.openstreetmap.org: stub that host there.
- Unverified: real site build, built site in a browser, wgpu target on a static site.

## Tests
- `bun test ./🧰️framework/🔨️modules/🖱️ui/🎨️styling/🧪️tests/🧩️suite/📦️asset-delivery/🟦️.ts`: 46 pass.
- `bun test ./🧰️framework/🔨️modules/🖼️assets/🗺️tile-proxy/🧪️tests/🟦️.ts`: 2 pass; dispatch contract: 3 pass.
- `shared/vitest.sh` on TiledMapHost component + interaction: 50 pass, 6 fail (interaction file, raw i18n keys under the minimal config).
- `vitest --config shared/vitest-insource.config.mjs` (play tile modules, `tiles-demonstrator.test.ts`): 12 pass.
- Play release job graph: 3 pass, 6 fail (`font-assets`, `Unknown runtime component cad`; `map-tiles` outputs compared separately: equal).
- Play pages and demonstrator `📜️script.ts` in-source suites cannot load under the minimal config (inventory loader).
