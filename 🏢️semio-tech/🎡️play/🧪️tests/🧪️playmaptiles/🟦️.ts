import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { parseTileProxyAssetSpecV1 } from "@semio-tech/assets/tile-proxy";
import { parse } from "smol-toml";
import cases from "./🧫️cases.json" with { type: "json" };
export async function registerTests1(
  vitest: NonNullable<ImportMeta["vitest"]>,
  dependencies: { playGisMapTileServeMode: (command: "build" | "serve") => string; PLAY_STATIC_MAP_TILE_Z_MAX: number },
): Promise<void> {
  const { playGisMapTileServeMode, PLAY_STATIC_MAP_TILE_Z_MAX } = dependencies;
  const { describe, expect, it, vi } = vitest;

  //#region 🧪️PlayMapTileTests
  describe("playGisMapTileServeMode", () => {
    it("bundles map tiles for production Vite builds", () => {
      expect(playGisMapTileServeMode("build")).toBe("bundle");
    });

    it("caps the static ship prefetch below full offline-play depth", () => {
      expect(PLAY_STATIC_MAP_TILE_Z_MAX).toBeLessThanOrEqual(10);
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
    let current = { row: cases.prefetch[0]!, cache: "", requested: [] as unknown[] };

    it("declares every tile route's static delivery and depth, so no raster mode of a published map is blank", () => {
      const manifest = parse(readFileSync(new URL("../../../../🌎️hub/🧩️compositions/🌍️gis/🧩️component/📦️packages/🦀️rust/Cargo.toml", import.meta.url), "utf8")) as { package: { metadata: { semio: { assets: Record<string, unknown>[] } } } };
      const declared = manifest.package.metadata.semio.assets.map(({ app: _, ...row }) => parseTileProxyAssetSpecV1(row));
      expect(declared.map(({ route, staticDelivery = "copy", maxZoom }) => ({ route, staticDelivery, maxZoom }))).toEqual(cases.tileRoutes);
    });

    it.each(cases.prefetch)("prefetches vector tiles only and checks them all: $name", async (row) => {
      const cache = mkdtempSync(join(tmpdir(), "play-tiles-")), requested: unknown[] = [];
      current = { row, cache, requested };
      const tilesModule = "../../../../✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🗺️tiles/🟦️.ts";
      try {
        vi.doMock(tilesModule, async (original) => {
          const actual = await original<typeof import("../../../../✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🗺️tiles/🟦️.ts")>();
          return {
            ...actual,
            mapTileCacheRoots: () => ({ osm: join(current.cache, "osm"), vt: join(current.cache, "vt") }),
            prefetchMapTiles: async (options: Parameters<typeof actual.prefetchMapTiles>[0]) => {
              const { row, cache, requested } = current;
              requested.push({ raster: options.raster, vector: options.vector, zMax: options.zMaxVector });
              for (const { z, x, y } of actual.listMapTilesForBounds(options.bounds!, 0, options.zMaxVector!)) {
                if (row.absent && z === row.absent.z && x === row.absent.x && y === row.absent.y) continue;
                const file = resolve(cache, "vt", `${z}/${x}/${y}.pbf`);
                mkdirSync(dirname(file), { recursive: true });
                writeFileSync(file, "");
              }
              return { downloaded: 0, skipped: 0, failed: row.failed, refused: 0, cancelled: false };
            },
          };
        });
        const { prefetchPlayMapTiles } = await import("../../🔨️modules/📦️site/🗺️map-tiles/🟦️.ts");
        const outcome = await prefetchPlayMapTiles("workspace").then(() => "complete", (error: Error) => (error.message.includes("incomplete") ? "incomplete" : error.message.includes("prefetch failed") ? "failed" : error.message));
        expect(outcome).toBe(row.outcome);
        expect(requested).toEqual([{ raster: false, vector: true, zMax: PLAY_STATIC_MAP_TILE_Z_MAX }]);
        expect(existsSync(join(cache, "osm"))).toBe(false);
      } finally {
        rmSync(cache, { recursive: true, force: true });
      }
    });
  });
  //#endregion 🧪️PlayMapTileTests
}
