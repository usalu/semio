/** 🎯️ Slope and height against three.js face normals, the words in both languages and one job per frame. */
import { expect, test } from "vitest";
import { BufferAttribute, BufferGeometry, DoubleSide, Mesh, MeshBasicMaterial, Raycaster, Vector3 } from "three";
import fixture from "./🔣️.json" with { type: "json" };
import { parseTerrainMeasureGrid, type TerrainMeasurePoint } from "../../📏️measure/🟦️.ts";
import { createTerrainFrameLatch, terrainReadoutAt, terrainReadoutText } from "../🟦️.ts";

const grid = parseTerrainMeasureGrid(JSON.stringify({ elevationGrid: fixture.grid }))!;

test("height and slope match a three.js ray cast on the drawn triangles in metres", () => {
  const { bounds: [west, south, east, north], rowsMillimetres } = grid;
  const rows = [...rowsMillimetres].reverse();
  const degrees = 180 / Math.PI;
  for (const point of fixture.points as unknown as TerrainMeasurePoint[]) {
    const metre = [6_371_008.8 * Math.cos(point[1] / degrees) / degrees, 6_371_008.8 / degrees] as const;
    const positions = rows.flatMap((row, r) => row.flatMap((value, c) => [(east - west) * c / 2 * metre[0], (north - south) * (1 - r / 2) * metre[1], value / 1_000]));
    const geometry = new BufferGeometry();
    geometry.setAttribute("position", new BufferAttribute(new Float64Array(positions), 3));
    geometry.setIndex([0, 1, 3, 4].flatMap((i) => [i, i + 3, i + 1, i + 1, i + 3, i + 4]));
    const hit = new Raycaster(new Vector3((point[0] - west) * metre[0], (point[1] - south) * metre[1], 10_000), new Vector3(0, 0, -1)).intersectObject(new Mesh(geometry, new MeshBasicMaterial({ side: DoubleSide })))[0]!;
    const readout = terrainReadoutAt(grid, point)!;
    expect(readout.elevation).toBeCloseTo(hit.point.z, 6);
    expect(readout.slope).toBeCloseTo(Math.acos(Math.abs(hit.face!.normal.z)) * degrees, 6);
  }
  expect(terrainReadoutAt(grid, fixture.outside as unknown as TerrainMeasurePoint)).toBeNull();
});

test("the line reads in both languages", () => {
  for (const locale of ["en", "de"] as const) expect(terrainReadoutText(fixture.text.readout as never, locale).values).toEqual(fixture.text[locale]);
  expect(terrainReadoutText(fixture.text.readout as never, "fr").values[2]).toEqual(["Height / Höhe", "120.0 / 120,0 m"]);
});

test("many moves cause one pick per frame", () => {
  const frames: (() => void)[] = [];
  const latch = createTerrainFrameLatch((callback) => frames.push(callback), () => frames.pop());
  const ran: number[] = [];
  for (const value of [1, 2, 3]) latch.run(() => ran.push(value));
  expect(frames).toHaveLength(1);
  frames.shift()!();
  expect(ran).toEqual([3]);
  latch.run(() => ran.push(4));
  latch.drop();
  expect(frames).toHaveLength(0);
  expect(ran).toEqual([3]);
});
