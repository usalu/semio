/** 📐️ Areas against d3-geo and three.js, volumes against the Python oracle beside the fixture. */
import { expect, test } from "vitest";
import { geoArea, geoDistance } from "d3-geo";
import { Triangle, Vector3 } from "three";
import fixture from "./🔣️.json" with { type: "json" };
import { parseTerrainMeasureGrid, type TerrainMeasurePoint } from "../../🟦️.ts";
import { terrainPath } from "../../🛤️path/🟦️.ts";
import { terrainGridRange, terrainRingAreaSquareMetres, terrainRingCrossesItself, terrainSurfaceIntegral } from "../🟦️.ts";

const RADIUS = 6_371_008.8;
const RADIANS = Math.PI / 180;
const grid = parseTerrainMeasureGrid(JSON.stringify({ elevationGrid: fixture.grid }))!;
const ringOf = (values: number[][] | null) => values as unknown as TerrainMeasurePoint[] | null;
const close = (actual: number, expected: number, share: number, id: string) => expect(Math.abs(actual - expected), `${id}: ${actual} against ${expected}`).toBeLessThanOrEqual(Math.max(Math.abs(expected) * share, 1));

test("outline areas match d3-geo on the sphere", () => {
  for (const { id, ring } of fixture.cases) {
    if (!ring) continue;
    const area = geoArea({ type: "Polygon", coordinates: [[...ring, ring[0]!]] as [number, number][][] });
    close(terrainRingAreaSquareMetres(ringOf(ring)!), Math.min(area, 4 * Math.PI - area) * RADIUS ** 2, 1e-4, id);
    close(terrainSurfaceIntegral(grid, ringOf(ring), 0).plan, terrainRingAreaSquareMetres(ringOf(ring)!), 1e-4, id);
  }
});

test("volumes above and below the reference match the Python oracle", () => {
  for (const { id, ring, reference } of fixture.cases) {
    const { above, below } = terrainSurfaceIntegral(grid, ringOf(ring), reference);
    const expected = (fixture.expected as Record<string, { above: number; below: number }>)[id]!;
    close(above.volume, expected.above, 2e-3, `${id} above`);
    close(below.volume, expected.below, 2e-3, `${id} below`);
  }
});

test("surface area of the whole grid matches the drawn triangles in three.js", () => {
  const { bounds: [west, south, east, north], rowsMillimetres } = grid;
  const rows = [...rowsMillimetres].reverse();
  const [columns, lines] = [rows[0]!.length - 1, rows.length - 1];
  const step = (north - south) / lines;
  let expected = 0;
  for (let row = 0; row < lines; row += 1) {
    const middle = (north - (row + 0.5) * step) * RADIANS;
    const width = RADIUS * (east - west) / columns * RADIANS * Math.cos(middle);
    const depth = RADIUS * step * RADIANS;
    for (let column = 0; column < columns; column += 1) {
      const node = (down: number, right: number) => new Vector3((column + right) * width, -(row + down) * depth, rows[row + down]![column + right]! / 1_000);
      expected += new Triangle(node(0, 0), node(1, 0), node(0, 1)).getArea() + new Triangle(node(0, 1), node(1, 0), node(1, 1)).getArea();
    }
  }
  close(terrainSurfaceIntegral(grid, null, 0).surface, expected, 1e-4, "surface");
  expect(terrainGridRange(grid)).toEqual([100, 200]);
});

test("a closed path reports area against the mean outline height, and lengths match d3-geo", () => {
  const ring = ringOf(fixture.cases[1]!.ring)!;
  const path = terrainPath(grid, ring, true);
  const stops = [...ring, ring[0]!] as [number, number][];
  close(path.distance, stops.slice(1).reduce((sum, to, index) => sum + geoDistance(stops[index]!, to) * RADIUS, 0), 1e-9, "perimeter");
  expect(path.ground).toBeGreaterThan(path.distance);
  expect(path.straight).toBeGreaterThanOrEqual(path.distance);
  expect(path.area!.reference).toBeGreaterThan(path.minimum!);
  expect(path.area!.reference).toBeLessThan(path.maximum!);
  close(path.area!.cut, terrainSurfaceIntegral(grid, ring, path.area!.reference!).above.volume, 1e-12, "cut");
  expect(path.area!.uncovered).toBe(0);
  expect(terrainPath(grid, ring.slice(0, 2), true).area).toBeNull();
});

test("a crossing outline has no area, and missing samples are reported as uncovered", () => {
  const crossing = ringOf(fixture.crossing)!;
  expect(terrainRingCrossesItself(crossing)).toBe(true);
  expect(terrainPath(grid, crossing, true).area).toMatchObject({ crossing: true, plan: 0, cut: 0, fill: 0 });
  const holed = parseTerrainMeasureGrid(JSON.stringify({ elevationGrid: { ...fixture.grid, missingSamples: "1000" } }))!;
  const ring = ringOf(fixture.cases[1]!.ring)!;
  const area = terrainPath(holed, ring, true).area!;
  close(area.uncovered + terrainSurfaceIntegral(holed, ring, 0).plan, area.plan, 1e-4, "covered and uncovered");
});

test("129 by 129 samples are integrated without blocking", () => {
  const rows = Array.from({ length: 129 }, (_, row) => Array.from({ length: 129 }, (_, column) => Math.round(100_000 + 50_000 * Math.sin(row / 9) * Math.cos(column / 7))));
  const large = parseTerrainMeasureGrid(JSON.stringify({ elevationGrid: { bounds: [5, 50, 6, 51], rowsMillimetres: rows } }))!;
  const started = performance.now();
  terrainSurfaceIntegral(large, ringOf([[5.01, 50.01], [5.99, 50.02], [5.98, 50.99], [5.02, 50.97]]), 100);
  expect(performance.now() - started).toBeLessThan(200);
});
