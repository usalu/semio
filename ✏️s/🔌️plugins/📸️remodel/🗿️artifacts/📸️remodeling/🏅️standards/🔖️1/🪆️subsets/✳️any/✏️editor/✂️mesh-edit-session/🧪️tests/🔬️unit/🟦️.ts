/** 🔮️ Third-party oracle of the pipeline fixture: three.js welds and finds components and rims. */
import { describe, expect, test } from "bun:test";
import { BufferAttribute, BufferGeometry } from "three";
import { mergeVertices } from "three/examples/jsm/utils/BufferGeometryUtils.js";
import fixture from "../🧫️fixtures/🔣️.json";

const geometry = new BufferGeometry();
geometry.setAttribute("position", new BufferAttribute(new Float32Array(fixture.positions.flat()), 3));
geometry.setIndex(fixture.triangles.flat());
const index = Array.from(mergeVertices(geometry, 1e-6).getIndex()!.array);
const triangles = Array.from({ length: index.length / 3 }, (_, at) => index.slice(at * 3, at * 3 + 3));
const edges = triangles.flatMap(([a, b, c]) => [[a, b], [b, c], [c, a]]);

const components = () => {
  const parent = new Map<number, number>();
  const root = (at: number): number => ((parent.get(at) ?? at) === at ? at : root(parent.get(at)!));
  for (const [a, b] of edges) parent.set(root(a), root(b));
  const sizes = new Map<number, number>();
  for (const [a] of triangles) sizes.set(root(a), (sizes.get(root(a)) ?? 0) + 1);
  return [...sizes.values()].sort((a, b) => b - a);
};

describe("mesh edit pipeline fixture", () => {
  const expected = (operation: string) => fixture.cases.find((row) => row.operation === operation)!;

  test("component removal", () => {
    const sizes = components();
    expect(sizes).toEqual([10, 1]);
    for (const operation of ["removeSmall", "keepLargest"]) {
      expect(expected(operation).trianglesAfter).toBe(sizes[0]);
      expect(expected(operation).componentsRemoved).toBe(sizes.length - 1);
    }
  });

  test("hole filling closes the one rim that is not a lone triangle", () => {
    const known = new Set(edges.map(([a, b]) => `${a},${b}`));
    const rim = edges.filter(([a, b]) => !known.has(`${b},${a}`));
    expect(rim.length).toBe(7);
    expect(expected("fillHoles").trianglesAfter).toBe(triangles.length + (rim.length - 3) - 2);
  });

  test("flip and smooth keep the triangle count", () => {
    for (const operation of ["flipNormals", "smooth"]) expect(expected(operation).trianglesAfter).toBe(triangles.length);
  });
});
