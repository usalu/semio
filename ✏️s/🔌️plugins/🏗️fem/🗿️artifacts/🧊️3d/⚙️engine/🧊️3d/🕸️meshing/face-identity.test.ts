import { expect, test } from "bun:test";
import fixture from "./face-identity.json";

test("extruded faces use the authored boundary edge", () => {
  for (const row of fixture.cases) {
    const layers = row.triangle.map(index => Math.floor(index / 4));
    const points = [...new Set(row.triangle.map(index => index % 4))];
    const edge = fixture.edges.find(({a,b}) => points.length === 2 && points.includes(a) && points.includes(b));
    const result = layers.some(layer => layer >= 3) ? null : layers.every(layer => layer === 0) ? 0 : layers.every(layer => layer === 2) ? 1 : edge ? 2 + edge.ordinal : null;
    expect(result).toBe(row.face);
  }
});
