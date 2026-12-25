/** 🟫️ The region fill against the area each fixture ring encloses, and three.js' own triangle areas. */
import { expect, test } from "bun:test";
import { Triangle, Vector3 } from "three";
import fixture from "./🟫️region-fill.json";
import { terrainPointInRings, terrainRegionFill, type TerrainLocalRing } from "../🟫️region-fill.ts";

const { size, spacing } = fixture.grid;
const positions = Array.from({ length: size * size }, (_, at) => [(at % size) * spacing, Math.floor(at / size) * spacing, 1]).flat();
const indices = Array.from({ length: (size - 1) * (size - 1) }, (_, cell) => {
  const at = cell + Math.floor(cell / (size - 1));
  return [at, at + 1, at + size + 1, at, at + size + 1, at + size];
}).flat();

for (const { name, rings, area } of fixture.cases) test(name, () => {
  const local = rings as unknown as TerrainLocalRing[];
  const fill = terrainRegionFill(positions, indices, local, fixture.lift);
  let covered = 0;
  for (let at = 0; at < fill.length; at += 9) {
    const [a, b, c] = [0, 3, 6].map((offset) => new Vector3().fromArray(fill, at + offset)) as [Vector3, Vector3, Vector3];
    const triangle = new Triangle(a, b, c);
    covered += triangle.getArea();
    const centre = triangle.getMidpoint(new Vector3());
    expect(terrainPointInRings(centre.x, centre.y, local)).toBe(true);
    expect(centre.z).toBeCloseTo(1 + fixture.lift, 5);
  }
  expect(Math.abs(covered - area) / area).toBeLessThan(0.15);
});
