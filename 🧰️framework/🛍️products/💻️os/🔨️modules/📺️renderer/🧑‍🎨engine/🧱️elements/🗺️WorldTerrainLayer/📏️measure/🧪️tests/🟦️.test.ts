import { expect, test } from "vitest";
import Ajv from "ajv";
import { geoDistance } from "d3-geo";
import { BufferAttribute, BufferGeometry, DoubleSide, Mesh, MeshBasicMaterial, Raycaster, Vector3 } from "three";
import fixture from "./🔣️.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import {
  parseTerrainDegrees,
  parseTerrainMeasureGrid,
  terrainDistanceMetres,
  terrainElevationAt,
  terrainMeasurement,
  terrainProfileElevation,
  type TerrainMeasureGrid,
  type TerrainMeasurePoint,
} from "../🟦️.ts";
import { createTerrainMeasureStore, TERRAIN_MEASURE_MAXIMUM_POINTS, TerrainMeasurePress } from "../🗂️store/🟦️.ts";
import { terrainPath } from "../🛤️path/🟦️.ts";

const grid = parseTerrainMeasureGrid(JSON.stringify({ elevationGrid: fixture.grid }))!;
const holed = parseTerrainMeasureGrid(JSON.stringify({ elevationGrid: fixture.holed }))!;
const point = (values: number[]) => values as unknown as TerrainMeasurePoint;

/** 🧊️ The drawn triangles rebuilt for three.js, in longitude, latitude and metres, north row first. */
function reference({ bounds: [west, south, east, north], rowsMillimetres }: TerrainMeasureGrid, missing: readonly number[]): (at: TerrainMeasurePoint) => number | null {
  const height = rowsMillimetres.length;
  const width = rowsMillimetres[0]!.length;
  const positions = [...rowsMillimetres].reverse().flatMap((row, r) => row.flatMap((value, c) => [(east - west) * c / (width - 1), (north - south) * (1 - r / (height - 1)), value / 1_000]));
  const indices: number[] = [];
  for (let r = 0; r < height - 1; r += 1) {
    for (let c = 0; c < width - 1; c += 1) {
      const i = r * width + c;
      for (const face of [[i, i + width, i + 1], [i + 1, i + width, i + width + 1]]) if (!face.some((vertex) => missing.includes(vertex))) indices.push(...face);
    }
  }
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float64Array(positions), 3));
  geometry.setIndex(indices);
  const mesh = new Mesh(geometry, new MeshBasicMaterial({ side: DoubleSide }));
  return ([longitude, latitude]) => new Raycaster(new Vector3(longitude - west, latitude - south, 10_000), new Vector3(0, 0, -1)).intersectObject(mesh)[0]?.point.z ?? null;
}

test("sampled elevations match a three.js ray cast on the drawn triangles, holes included", () => {
  for (const [sampled, cast, key] of [[grid, reference(grid, []), "elevation"], [holed, reference(holed, [4]), "holed"]] as const) {
    for (const row of fixture.elevations) {
      const actual = terrainElevationAt(sampled, point(row.point));
      const expected = (row as Record<string, unknown>)[key];
      if (expected !== undefined) expected === null ? expect(actual, row.id).toBeNull() : expect(actual, row.id).toBeCloseTo(expected as number, 6);
      if (row.id.includes("sample")) continue;
      const hit = cast(point(row.point));
      hit === null ? expect(actual, row.id).toBeNull() : expect(actual, row.id).toBeCloseTo(hit, 6);
    }
  }
});

test("distances match d3-geo", () => {
  for (const { id, from, to } of fixture.lines) expect(terrainDistanceMetres(point(from), point(to)), id).toBeCloseTo(geoDistance(point(from) as [number, number], point(to) as [number, number]) * 6_371_008.8, 6);
});

test("a profile follows the surface exactly and satisfies its schema", () => {
  const validate = new Ajv().compile(schema);
  const cast = reference(grid, []);
  for (const { id, from, to } of fixture.lines) {
    const result = terrainMeasurement(grid, point(from), point(to));
    for (const closed of [false, true]) expect(validate(terrainPath(grid, [point(from), point(to), point([5.515, 50.505])], closed)), `${id} ${JSON.stringify(validate.errors)}`).toBe(true);
    for (let step = 0; step <= 40; step += 1) {
      const at = point([from[0]! + (to[0]! - from[0]!) * step / 40, from[1]! + (to[1]! - from[1]!) * step / 40]);
      const onEdge = terrainElevationAt(grid, at)!;
      expect(terrainProfileElevation(result.profile, result.distance * step / 40), `${id} ${step}`).toBeCloseTo(onEdge, 6);
      const hit = cast(at);
      if (hit !== null) expect(onEdge, `${id} ${step}`).toBeCloseTo(hit, 6);
    }
    expect(result.ascent - result.descent, id).toBeCloseTo(result.difference!, 6);
  }
});

test("height difference, extremes, ascent, descent and slope of a crossing", () => {
  const { from, to } = fixture.lines[1]!;
  const result = terrainMeasurement(grid, point(from), point(to));
  for (const [key, value] of Object.entries(fixture.westToEast)) expect(result[key as keyof typeof fixture.westToEast], key).toBeCloseTo(value, 6);
  expect(result.slopePercent).toBeCloseTo(20 / result.distance * 100, 9);
  expect(result.slopeDegrees).toBeCloseTo(Math.atan2(20, result.distance) * 180 / Math.PI, 9);
  expect(result.steepestDegrees).toBeCloseTo(Math.atan2(60, result.distance / 2) * 180 / Math.PI, 6);
  expect(result.uncovered).toBe(0);
});

test("a hole interrupts the profile and is counted, not bridged", () => {
  const { from, to } = fixture.lines[1]!;
  const result = terrainMeasurement(holed, point(from), point(to));
  expect(result.uncovered).toBeCloseTo(result.distance, 6);
  expect(result.profile).toEqual([]);
  expect(result.minimum).toBeNull();
  const across = fixture.acrossTheHole;
  const around = terrainMeasurement(holed, point(across.from), point(across.to));
  expect(around.uncovered / around.distance).toBeCloseTo(across.uncoveredShare, 9);
  expect([around.from, around.to]).toEqual([across.start, across.end]);
  expect(around.profile.length).toBeGreaterThan(1);
});

test("typed degrees, picking order and click against drag", () => {
  for (const row of fixture.degrees) expect(parseTerrainDegrees(row.text, row.limit as 90 | 180), row.text).toBe(row.value);
  expect(parseTerrainMeasureGrid(undefined)).toBeNull();
  expect(parseTerrainMeasureGrid("{}")).toBeNull();
  const store = createTerrainMeasureStore();
  store.pick([1, 1]);
  store.pick([2, 2]);
  store.pick([2, 2]);
  store.pick([3, 3]);
  expect(store.get().points).toEqual([[1, 1], [2, 2], [3, 3]]);
  store.undo();
  store.finish();
  expect([store.get().points.length, store.get().finished]).toEqual([2, true]);
  store.pick([4, 4]);
  expect([store.get().points, store.get().finished]).toEqual([[[4, 4]], false]);
  for (let at = 0; at <= TERRAIN_MEASURE_MAXIMUM_POINTS; at += 1) store.pick([at, 0]);
  expect([store.get().points.length, store.get().full]).toEqual([TERRAIN_MEASURE_MAXIMUM_POINTS, true]);
  store.clear();
  expect(store.get().points).toEqual([]);
  const press = new TerrainMeasurePress();
  press.begin(1, 10, 10, true);
  expect(press.finish(1, 12, 11, 0)).toBe("click");
  press.begin(1, 12, 11, true);
  expect(press.finish(1, 12, 11, 200)).toBe("double");
  press.begin(1, 12, 11, true);
  expect(press.finish(1, 12, 11, 300)).toBe("click");
  press.begin(1, 10, 10, true);
  expect(press.finish(1, 40, 10, 900)).toBeNull();
  press.begin(1, 10, 10, true);
  press.begin(2, 50, 50, false);
  expect(press.finish(1, 10, 10, 1500)).toBeNull();
});
