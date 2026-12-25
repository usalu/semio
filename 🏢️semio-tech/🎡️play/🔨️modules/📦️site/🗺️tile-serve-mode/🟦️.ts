import type { AssetDeliveryModeV1 } from "@semio-tech/assets/resolver/dispatch";

/** 🗺️ A static host cannot run the tile-proxy middleware, so builds serve and copy cached tiles only; direct routes go to their upstream. */
export function playGisMapTileServeMode(viteCommand: "build" | "serve"): AssetDeliveryModeV1 {
  if (viteCommand === "build") return "bundle";
  return process.env.GIS_MAP_TILE_SERVE_MODE === "bundle" ? "bundle" : "fetch";
}

if (import.meta.vitest) {
  const { registerTests1 } = await import("../../../🧪️tests/🧪️playmaptiles/🟦️.ts");
  await registerTests1(import.meta.vitest, { playGisMapTileServeMode });
}
