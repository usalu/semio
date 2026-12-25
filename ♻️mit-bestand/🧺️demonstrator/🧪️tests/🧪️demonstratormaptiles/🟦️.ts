export async function registerTests1(
  vitest: NonNullable<ImportMeta["vitest"]>,
  dependencies: { demonstratorGisMapTileServeMode: (command: "build" | "serve") => string },
): Promise<void> {
  const { demonstratorGisMapTileServeMode } = dependencies;
  const { describe, expect, it } = vitest;

  describe("demonstratorGisMapTileServeMode", () => {
    it("bundles map tiles for production Vite builds", () => {
      expect(demonstratorGisMapTileServeMode("build")).toBe("bundle");
    });

    it("keeps dev serve on fetch unless GIS_MAP_TILE_SERVE_MODE overrides", () => {
      const previous = process.env.GIS_MAP_TILE_SERVE_MODE;
      delete process.env.GIS_MAP_TILE_SERVE_MODE;
      expect(demonstratorGisMapTileServeMode("serve")).toBe("fetch");
      process.env.GIS_MAP_TILE_SERVE_MODE = "bundle";
      expect(demonstratorGisMapTileServeMode("serve")).toBe("bundle");
      if (previous === undefined) delete process.env.GIS_MAP_TILE_SERVE_MODE;
      else process.env.GIS_MAP_TILE_SERVE_MODE = previous;
    });
  });
}
