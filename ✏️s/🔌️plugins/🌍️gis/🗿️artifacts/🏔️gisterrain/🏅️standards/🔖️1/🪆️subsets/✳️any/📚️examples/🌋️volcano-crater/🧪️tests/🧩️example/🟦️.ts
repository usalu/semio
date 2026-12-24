import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "../../../../../../../../../../../../../🧪️tests/🗿️artifact-runner/🟦️.ts";
const here = dirname(fileURLToPath(import.meta.url));
const asset = (name: string) => readFileSync(join(here, "../../../../🖼️assets/🌋️volcano-crater", name), "utf8");
describe("volcano-crater", () => {
  it("ships a bounded grid that covers its overlays", () => {
    const grid = JSON.parse(asset("🏔️elevation.json")) as { bounds: number[]; rowsMillimetres: number[][] };
    const scenery = JSON.parse(asset("🌍️scenery.json")) as { positions: { lon: number; lat: number }[]; routes: { points: number[][] }[]; regions: { points: number[][] }[] };
    expect(asset("🗣️.dsl.semio")).toContain("exaggeration=");
    expect(asset("🏔️elevation.json").length < 64 * 1024).toBe(true);
    expect(grid.rowsMillimetres.length).toBe(49);
    expect(grid.rowsMillimetres.every((row) => row.length === 49)).toBe(true);
    const [west, south, east, north] = grid.bounds as [number, number, number, number];
    const coordinates = [...scenery.positions.map(({ lon, lat }) => [lon, lat]), ...[...scenery.routes, ...scenery.regions].flatMap(({ points }) => points)];
    expect(coordinates.every(([lon, lat]) => lon! >= west && lon! <= east && lat! >= south && lat! <= north)).toBe(true);
  });
});
