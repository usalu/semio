import { expect, test } from "bun:test";
import Module from "manifold-3d";
import { BoxGeometry, BufferAttribute, BufferGeometry } from "three";
import { mergeVertices } from "three/addons/utils/BufferGeometryUtils.js";
import fixture from "./🔣️weld.json";

const soup = fixture.triangles.flat().flatMap((corner, i) => fixture.corners[corner].map((axis, k) => axis + fixture.offsets[i % fixture.offsets.length][k]));

test("Three welds the jittered cube and manifold-3d accepts it as one solid", async () => {
  const geometry = new BufferGeometry().setAttribute("position", new BufferAttribute(new Float32Array(soup), 3));
  const welded = mergeVertices(geometry, 0.01);
  expect(welded.getAttribute("position").count).toBe(fixture.coarse.vertices);
  const index = welded.getIndex()!;
  expect(index.count / 3).toBe(fixture.coarse.faces);
  const edges = new Set<string>();
  for (let i = 0; i < index.count; i += 3) for (let k = 0; k < 3; k++) edges.add([index.getX(i + k), index.getX(i + (k + 1) % 3)].sort().join());
  expect(edges.size).toBe(fixture.coarse.edges);
  const wasm = await Module();
  wasm.setup();
  const solid = new wasm.Manifold(new wasm.Mesh({ numProp: 3, vertProperties: new Float32Array(welded.getAttribute("position").array), triVerts: new Uint32Array(index.array) }));
  expect(solid.status()).toBe("NoError");
  expect(solid.volume()).toBeCloseTo(fixture.coarse.volume, 2);
  solid.delete();
});

test("Three finds the fin's edge shared by three faces", () => {
  const uses = fixture.fin.triangles.filter(triangle => triangle.includes(0) && triangle.includes(1));
  expect(uses.length).toBeGreaterThan(2);
});

test("Three counts the triangles and volume of the two exported boxes", () => {
  const boxes = fixture.export.boxes.map(([x, y, z]) => new BoxGeometry(x, y, z));
  expect(boxes.reduce((sum, box) => sum + box.getIndex()!.count / 3, 0)).toBe(fixture.export.triangles);
  expect(fixture.export.boxes.reduce((sum, [x, y, z]) => sum + x * y * z, 0)).toBe(fixture.export.volume);
});

test("manifold-3d accepts every protected mesh with its own vertices", async () => {
  const wasm = await Module();
  wasm.setup();
  for (const row of fixture.protected) {
    const solid = new wasm.Manifold(new wasm.Mesh({ numProp: 3, vertProperties: new Float32Array(row.points.flat()), triVerts: new Uint32Array(row.triangles.flat()) }));
    expect(solid.status()).toBe("NoError");
    expect(solid.numVert()).toBe(row.vertices);
    expect(solid.numTri()).toBe(row.faces);
    expect(Math.abs(solid.volume() - row.volume)).toBeLessThan(row.volume * 1e-3);
    solid.delete();
  }
});

test("Three's fixed 0.1 weld collapses the small cube that must survive", () => {
  const row = fixture.protected[0];
  const geometry = new BufferGeometry().setAttribute("position", new BufferAttribute(new Float32Array(row.triangles.flat().flatMap(corner => row.points[corner])), 3));
  expect(mergeVertices(geometry, 0.1).getAttribute("position").count).toBeLessThan(row.vertices);
});
