import { readFileSync } from "node:fs";
import { parseTileProxyAssetSpecV1 } from "@semio-tech/assets/tile-proxy";
import { parse } from "smol-toml";
import cases from "./🧫️cases.json" with { type: "json" };
export async function registerTests1(
  vitest: NonNullable<ImportMeta["vitest"]>,
  dependencies: { playGisMapTileServeMode: (command: "build" | "serve") => string },
): Promise<void> {
  const { playGisMapTileServeMode } = dependencies;
  const { describe, expect, it } = vitest;

  //#region 🧪️PlayMapTileTests
  describe("playGisMapTileServeMode", () => {
    it("bundles map tiles for production Vite builds", () => {
      expect(playGisMapTileServeMode("build")).toBe("bundle");
    });

    it("keeps dev serve on fetch unless GIS_MAP_TILE_SERVE_MODE overrides", () => {
      const previous = process.env.GIS_MAP_TILE_SERVE_MODE;
      delete process.env.GIS_MAP_TILE_SERVE_MODE;
      expect(playGisMapTileServeMode("serve")).toBe("fetch");
      process.env.GIS_MAP_TILE_SERVE_MODE = "bundle";
      expect(playGisMapTileServeMode("serve")).toBe("bundle");
      if (previous === undefined) delete process.env.GIS_MAP_TILE_SERVE_MODE;
      else process.env.GIS_MAP_TILE_SERVE_MODE = previous;
    });
  });
  describe("play static map tiles", () => {
    it("declares every tile route direct with its depth, so a published map requests tiles from the visitor's browser", () => {
      const manifest = parse(readFileSync(new URL("../../../../🌎️hub/🧩️compositions/🌍️gis/🧩️component/📦️packages/🦀️rust/Cargo.toml", import.meta.url), "utf8")) as { package: { metadata: { semio: { assets: Record<string, unknown>[] } } } };
      const declared = manifest.package.metadata.semio.assets.map(({ app: _, ...row }) => parseTileProxyAssetSpecV1(row));
      expect(declared.map(({ route, staticDelivery = "copy", maxZoom }) => ({ route, staticDelivery, maxZoom }))).toEqual(cases.tileRoutes);
    });
  });
  //#endregion 🧪️PlayMapTileTests
}
