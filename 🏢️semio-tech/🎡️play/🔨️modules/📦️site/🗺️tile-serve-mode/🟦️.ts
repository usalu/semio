import type { AssetDeliveryModeV1 } from "@semio-tech/assets/resolver/dispatch";

/** 🎚️ The static site ships the map's default viewport as vector tiles through z10 (~400 tiles); raster tiles are requested by the visitor's browser. */
export const PLAY_STATIC_MAP_TILE_Z_MAX = 10;

/** 🗺️ A static host cannot run the tile-proxy middleware, so builds serve and copy cached tiles only; direct routes go to their upstream. */
export function playGisMapTileServeMode(viteCommand: "build" | "serve"): AssetDeliveryModeV1 {
  if (viteCommand === "build") return "bundle";
  return process.env.GIS_MAP_TILE_SERVE_MODE === "bundle" ? "bundle" : "fetch";
}

if (import.meta.vitest) {
  const { registerTests1 } = await import("../../../🧪️tests/🧪️playmaptiles/🟦️.ts");
  await registerTests1(import.meta.vitest, { playGisMapTileServeMode, PLAY_STATIC_MAP_TILE_Z_MAX });
}
