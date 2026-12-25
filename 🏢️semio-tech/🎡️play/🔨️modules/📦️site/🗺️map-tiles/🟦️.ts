import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { GIS_MAP_DEFAULT_PREFETCH_BOUNDS, listMapTilesForBounds, mapTileCacheRoots, prefetchMapTiles } from "../../../../../✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🗺️tiles/🟦️.ts";
import { PLAY_STATIC_MAP_TILE_Z_MAX } from "../🗺️tile-serve-mode/🟦️.ts";

/** ⬇️ Ensures the map's default viewport has vector tiles before the build copies them. Raster tiles are never prefetched or shipped: the `/osm`
 * asset declares direct static delivery, so the published map requests them from the visitor's browser.
 * @see https://operations.osmfoundation.org/policies/tiles/ */
export async function prefetchPlayMapTiles(repoRoot: string, signal?: AbortSignal): Promise<void> {
  const result = await prefetchMapTiles({ repoRoot, bounds: GIS_MAP_DEFAULT_PREFETCH_BOUNDS, raster: false, vector: true, zMinVector: 0, zMaxVector: PLAY_STATIC_MAP_TILE_Z_MAX, skipExisting: true, signal, progress: (completed, total) => console.log(`Play map tiles ${completed}/${total}`), log: line => console.log(line) });
  signal?.throwIfAborted();
  const { vt } = mapTileCacheRoots(repoRoot);
  const missing = listMapTilesForBounds(GIS_MAP_DEFAULT_PREFETCH_BOUNDS, 0, PLAY_STATIC_MAP_TILE_Z_MAX).map(({ z, x, y }) => resolve(vt, `${z}/${x}/${y}.pbf`)).filter(path => !existsSync(path));
  if (missing.length) throw new Error(`[play:site] map tile cache incomplete after prefetch (failed=${result.failed}, missing=${missing.length}, first=${missing[0]})`);
  if (result.failed > 0) throw new Error(`[play:site] map tile prefetch failed for ${result.failed} tile(s)`);
}
