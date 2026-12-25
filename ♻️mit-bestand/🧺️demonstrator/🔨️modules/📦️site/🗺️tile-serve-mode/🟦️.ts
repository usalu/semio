/** 🗺️ Static GitHub Pages cannot run Vite tile-proxy middleware: ship builds bundle, so direct routes go to their upstream. */
export type GisMapTileServeMode = "fetch" | "bundle";

export function demonstratorGisMapTileServeMode(viteCommand: "build" | "serve"): GisMapTileServeMode {
  if (viteCommand === "build") return "bundle";
  return process.env.GIS_MAP_TILE_SERVE_MODE === "bundle" ? "bundle" : "fetch";
}
