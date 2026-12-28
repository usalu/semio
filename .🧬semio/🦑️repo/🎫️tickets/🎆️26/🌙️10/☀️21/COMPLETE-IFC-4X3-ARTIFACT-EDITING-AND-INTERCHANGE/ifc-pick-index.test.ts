import { expect, test } from "bun:test";
import { Triangle, Vector3 } from "three";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-pick-index.json";

const { PreviewPickIndex } = await import(pathToFileURL(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/pick-index.ts")).href);
type Point = [number, number, number];
type Face = [Point, Point, Point];

test("spatial candidates retain exact visible painter order against Three.js", () => {
  const { width, height, stride, pixelRatio } = vector;
  const index = new PreviewPickIndex(width, height, pixelRatio);
  const faces: Face[] = [];
  const append = (face: Face) => { index.add(faces.length, face); faces.push(face); };
  for (let y = 0; y < height; y += stride) for (let x = 0; x < width; x += stride) {
    append([[x, y, 0], [x + 15, y, 0], [x, y + 15, 0]]);
  }
  expect(faces.length).toBe(vector.gridTriangles);
  append([[-10, -10, 0], [-10, height / 2, 0], [width / 2, -10, 0]]);
  append([[1, 1, 0], [1, 14, 0], [14, 1, 0]]);
  append([[width + 1, height + 1, 0], [width + 2, height + 1, 0], [width + 2, height + 3, 0]]);
  const triangles = faces.map(face => new Triangle(...face.map(point => new Vector3(...point)) as [Vector3, Vector3, Vector3]));
  for (const [x, y] of vector.queries) {
    const target = new Vector3(x, y, 0);
    const candidates = [...index.candidates(x, y)];
    const oracle = triangles.findLastIndex(triangle => triangle.containsPoint(target));
    const picked = candidates.find(i => triangles[i]!.containsPoint(target)) ?? -1;
    expect(picked).toBe(oracle);
    expect(candidates.length).toBeLessThanOrEqual(vector.maxCandidates);
    expect(candidates).toEqual([...candidates].sort((a, b) => b - a));
  }
  expect([...index.candidates(-1, -1)]).toEqual([]);
  expect([...index.candidates(width, height)]).toEqual([]);
});
