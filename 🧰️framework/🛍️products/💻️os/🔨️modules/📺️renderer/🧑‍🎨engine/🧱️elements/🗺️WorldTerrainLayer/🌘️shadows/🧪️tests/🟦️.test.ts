/** 🌘️ Cast shadows against a three.js ray from every vertex towards the sun. */
import { expect, test } from "vitest";
import { BufferAttribute, BufferGeometry, DoubleSide, Mesh, MeshBasicMaterial, Raycaster, Vector3 } from "three";
import fixture from "./🔣️.json" with { type: "json" };
import { createTerrainShadowSweep } from "../🟦️.ts";

const { columns, rows, spacing, exaggeration } = fixture;
const height = (column: number, row: number): number =>
  (column === fixture.ridgeColumn ? fixture.ridgeHeight + row * 0.7 : 0.31 * column + 0.17 * row) + (column === fixture.peak[0] && row === fixture.peak[1] ? fixture.peak[2]! : 0);
const positions = Array.from({ length: columns * rows }, (_, vertex) => {
  const [column, row] = [vertex % columns, Math.floor(vertex / columns)];
  return [column * spacing, (rows - 1 - row) * spacing, height(column, row) * exaggeration];
}).flat();
const indices = Array.from({ length: (columns - 1) * (rows - 1) }, (_, cell) => {
  const at = cell + Math.floor(cell / (columns - 1));
  return [at, at + columns, at + 1, at + 1, at + columns, at + columns + 1];
}).flat();

test("every vertex is shaded exactly when its ray to the sun meets the relief", () => {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float64Array(positions.map((value, at) => at % 3 === 2 ? value / exaggeration : value)), 3));
  geometry.setIndex(indices);
  const surface = new Mesh(geometry, new MeshBasicMaterial({ side: DoubleSide }));
  let shaded = 0;
  for (const [azimuthDegrees, altitudeDegrees] of fixture.suns as [number, number][]) {
    const sweep = createTerrainShadowSweep({ positions, indices, dimensions: [columns, rows], exaggeration, sun: { azimuthDegrees, altitudeDegrees } });
    let slices = 1;
    while (!sweep.step(() => true)) slices += 1;
    expect(slices).toBe(rows);
    const azimuth = azimuthDegrees * Math.PI / 180;
    const altitude = altitudeDegrees * Math.PI / 180;
    const towards = new Vector3(Math.sin(azimuth) * Math.cos(altitude), Math.cos(azimuth) * Math.cos(altitude), Math.sin(altitude));
    for (let vertex = 0; vertex < columns * rows; vertex += 1) {
      const origin = new Vector3().fromBufferAttribute(geometry.getAttribute("position") as BufferAttribute, vertex);
      origin.add(new Vector3(Math.sign((columns - 1) * spacing / 2 - origin.x) * 1e-6, Math.sign((rows - 1) * spacing / 2 - origin.y) * 1e-6, 2e-3));
      const hit = new Raycaster(origin, towards).intersectObject(surface).length > 0;
      expect(sweep.lit[vertex], `sun ${azimuthDegrees}/${altitudeDegrees}, vertex ${vertex}`).toBe(hit ? 0 : 1);
      shaded += hit ? 1 : 0;
    }
  }
  expect(shaded).toBeGreaterThan(20);
});

test("129 by 129 vertices are swept in a fraction of a second", () => {
  const size = 129;
  const large = Array.from({ length: size * size }, (_, vertex) => [vertex % size * 30, (size - 1 - Math.floor(vertex / size)) * 30, 60 * Math.sin(vertex % size / 6) * Math.cos(Math.floor(vertex / size) / 8)]).flat();
  const all = Array.from({ length: size * size }, (_, vertex) => vertex);
  const sweep = createTerrainShadowSweep({ positions: large, indices: all, dimensions: [size, size], exaggeration: 1, sun: { azimuthDegrees: 315, altitudeDegrees: 5 } });
  const started = performance.now();
  expect(sweep.step()).toBe(true);
  expect(performance.now() - started).toBeLessThan(1_000);
});
