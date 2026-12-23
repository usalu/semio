import { existsSync } from "node:fs";
import { resolve } from "node:path";
import {
  GIS_MAP_DEFAULT_PREFETCH_BOUNDS,
  mapTileCacheRoots,
  prefetchMapTiles,
} from "@semio-tech/gis-gismap-js/tiles";
import { DEMONSTRATOR_STATIC_MAP_TILE_Z_MAX_VECTOR } from "../🗺️tile-serve-mode/🟦️.ts";

/** ⬇️ Ensures Verfolgen's default Switzerland viewport has vector tiles before `closeBundle` copies them. Raster tiles are never prefetched or
 * shipped: the `/osm` asset declares direct static delivery, so the published map requests them from the visitor's browser.
 * @see https://operations.osmfoundation.org/policies/tiles/ */
export async function prefetchDemonstratorMapTiles(repoRoot: string, signal: AbortSignal): Promise<void> {
  signal.throwIfAborted();
  const result = await prefetchMapTiles({
    repoRoot,
    signal,
    bounds: GIS_MAP_DEFAULT_PREFETCH_BOUNDS,
    raster: false,
    vector: true,
    zMinVector: 0,
    zMaxVector: DEMONSTRATOR_STATIC_MAP_TILE_Z_MAX_VECTOR,
    skipExisting: true,
    log: (line) => console.log(line),
  });
  signal.throwIfAborted();
  if (result.failed > 0) throw new Error(`[demonstrator:site] map tile prefetch failed for ${result.failed} tile(s)`);
  const world = await prefetchMapTiles({
    repoRoot, signal, bounds: { west: -180, south: -85, east: 180, north: 85 },
    raster: false, vector: true, zMinVector: 0, zMaxVector: 3, skipExisting: true,
    log: (line) => console.log(line),
  });
  signal.throwIfAborted();
  if (world.failed > 0) throw new Error(`[demonstrator:site] map tile prefetch failed for ${world.failed} tile(s)`);
  const { vt } = mapTileCacheRoots(repoRoot);
  if (!existsSync(resolve(vt, "3/4/2.pbf"))) throw new Error("[demonstrator:site] map tile cache incomplete after prefetch (vt 3/4/2 missing)");
}
