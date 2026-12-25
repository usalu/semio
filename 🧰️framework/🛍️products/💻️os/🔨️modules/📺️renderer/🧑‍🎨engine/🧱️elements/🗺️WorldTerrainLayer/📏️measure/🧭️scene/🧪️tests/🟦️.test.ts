/** 🪡️ The drawn measure line against a three.js ray cast down onto the same mesh. */
import { expect, test } from "bun:test";
import { BufferGeometry, DoubleSide, Float32BufferAttribute, Mesh, MeshBasicMaterial, Raycaster, Vector3 } from "three";
import fixture from "./🔣️.json";
import { terrainLocalPoint, terrainMeasureLine, type TerrainMeasureGrid, type TerrainMeasurePoint } from "../../🟦️.ts";

test("every end of a drawn piece lies on the drawn surface between A and B", () => {
  const grid = fixture.grid as unknown as TerrainMeasureGrid;
  const rows = grid.rowsMillimetres;
  const [columns, lines] = [rows[0]!.length, rows.length];
  const positions = [...rows].reverse().flatMap((row, line) => row.flatMap((height, column) => [
    (column / (columns - 1) - 0.5) * fixture.size[0]!,
    (0.5 - line / (lines - 1)) * fixture.size[1]!,
    height / 1000 * fixture.exaggeration,
  ]));
  const indices = Array.from({ length: (columns - 1) * (lines - 1) }, (_, cell) => {
    const at = cell + Math.floor(cell / (columns - 1));
    return [at, at + columns, at + 1, at + 1, at + columns, at + columns + 1];
  }).flat();
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(positions, 3));
  geometry.setIndex(indices);
  const material = new MeshBasicMaterial({ side: DoubleSide });
  const surface = new Mesh(geometry, material);
  const from = fixture.from as unknown as TerrainMeasurePoint;
  const to = fixture.to as unknown as TerrainMeasurePoint;
  const line = terrainMeasureLine(grid, positions, fixture.exaggeration, from, to);
  expect(line.length).toBeGreaterThanOrEqual(4);
  expect(line.length % 2).toBe(0);
  for (const [x, y, z] of line) {
    const hit = new Raycaster(new Vector3(x, y, 10_000), new Vector3(0, 0, -1)).intersectObject(surface)[0]!;
    expect(z).toBeCloseTo(hit.point.z, 2);
  }
  [from, to].forEach((point, end) => terrainLocalPoint(grid, positions, point).forEach((value, axis) => expect(line.at(end ? -1 : 0)![axis]!).toBeCloseTo(value, 6)));
  expect(terrainMeasureLine(grid, positions, fixture.exaggeration, from, from)).toEqual([]);
  geometry.dispose();
  material.dispose();
});
