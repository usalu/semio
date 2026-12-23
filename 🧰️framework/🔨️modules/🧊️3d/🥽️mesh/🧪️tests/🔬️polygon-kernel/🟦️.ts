/** 🧫️ Third-party (`three` earcut) reproduction of the areas and triangle counts of the polygon kernel fixture. */
import { expect, test } from "bun:test";
import { ShapeUtils, Vector2 } from "three";
import fixture from "../🧫️fixtures/🔺️polygon-kernel/🔣️.json";

const ring = (points: number[][]) => points.map((p) => new Vector2(p[0]!, p[1]!));

/** 🔺️ Triangle count and covered area of earcut. */
function earcut(outer: number[][], holes: number[][][]): { triangles: number; area: number } {
  const contour = ring(outer);
  const inner = holes.map(ring);
  const faces = ShapeUtils.triangulateShape(contour, inner);
  const all = [...contour, ...inner.flat()];
  return { triangles: faces.length, area: faces.reduce((sum, face) => sum + Math.abs(ShapeUtils.area(face.map((index) => all[index]!))), 0) };
}

test("earcut agrees with the faces that have an area", () => {
  for (const row of fixture.faces.filter((entry) => (entry.area ?? 0) > 0)) {
    const result = earcut(row.positions, []);
    expect(result.triangles).toBe(row.triangles!);
    expect(result.area).toBeCloseTo(row.area!, 9);
  }
});

test("earcut agrees with the holed face", () => {
  const { positions, outer, holes, area, triangles } = fixture.holes;
  const result = earcut(outer.map((index) => positions[index]!), holes.map((hole) => hole.map((index) => positions[index]!)));
  expect(result.triangles).toBe(triangles);
  expect(result.area).toBeCloseTo(area, 9);
});

test("each collapse of the short decimation leaves fewer than four faces", () => {
  const { positions, faces, ratio, achievedRatio } = fixture.shortDecimation;
  expect(positions.length / positions.length).toBe(achievedRatio);
  expect(Math.max(Math.ceil(positions.length * ratio), 4)).toBeLessThan(positions.length);
  for (const face of faces) {
    for (let i = 0; i < face.length; i++) {
      const [a, b] = [face[i]!, face[(i + 1) % face.length]!];
      expect(faces.filter((other) => new Set(other.map((v) => (v === b ? a : v))).size >= 3).length).toBeLessThan(4);
    }
  }
});
