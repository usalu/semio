/** 🍰️ The sliced surface index against a walk over every triangle and against three.js's raycaster. */
import { expect, test } from "bun:test";
import { BufferAttribute, BufferGeometry, DoubleSide, Matrix4, Mesh, MeshBasicMaterial, Raycaster, Vector3 } from "three";
import { buildWorldSurfaceIndexV1, raycastWorldSurfaceIndexV1, raycastWorldTrianglesV1, worldAffineLocalRayV1, worldSurfaceIndexV1, worldTriangleCountV1, worldTriangleDistanceV1, WORLD_SURFACE_INDEX_STRIDE, type WorldTrianglesV1 } from "../../🎨️mesh-render/🌲️surface-raycast/🍰️sliced-index/🟦️.ts";
import fixture from "../../🧫️fixtures/🍰️sliced-index.json";
import affine from "./affine-rays.json";

function random(seed: number): () => number {
  let state = seed;
  return () => (state = (state * 48271) % 2147483647) / 2147483647;
}

function sheet({ columns, rows, height, seed }: (typeof fixture.surfaces)[number]): WorldTrianglesV1 & { positions: Float64Array; indices: Uint32Array } {
  const next = random(seed);
  const positions = new Float64Array((columns + 1) * (rows + 1) * 3);
  for (let row = 0; row <= rows; row++) for (let column = 0; column <= columns; column++) positions.set([(column / columns) * 10, (row / rows) * 8, next() * height], (row * (columns + 1) + column) * 3);
  const indices = new Uint32Array(columns * rows * 6);
  for (let row = 0; row < rows; row++) for (let column = 0; column < columns; column++) {
    const a = row * (columns + 1) + column, b = a + 1, c = a + columns + 1, d = c + 1;
    indices.set([a, b, d, a, d, c], (row * columns + column) * 6);
  }
  return { positions, indices };
}

function built(triangles: WorldTrianglesV1) {
  const build = buildWorldSurfaceIndexV1(triangles);
  const shares: number[] = [];
  let step = build.next();
  for (; !step.done; step = build.next()) shares.push(step.value);
  return { index: step.value, shares };
}

for (const surface of fixture.surfaces) test(surface.name, () => {
  const triangles = sheet(surface);
  const { index, shares } = built(triangles);
  expect(shares).toEqual([...shares].sort((a, b) => a - b));
  expect(shares.every((share) => share >= 0 && share <= 1)).toBe(true);
  expect(shares.length).toBeGreaterThanOrEqual(Math.floor(worldTriangleCountV1(triangles) / WORLD_SURFACE_INDEX_STRIDE));
  expect([...index.items].sort((a, b) => a - b)).toEqual(Array.from({ length: worldTriangleCountV1(triangles) }, (_unused, at) => at));
  const mesh = new Mesh(new BufferGeometry().setAttribute("position", new BufferAttribute(triangles.positions, 3)).setIndex(new BufferAttribute(triangles.indices, 1)), new MeshBasicMaterial({ side: DoubleSide }));
  mesh.updateMatrixWorld(true);
  const next = random(surface.seed + 100);
  let met = 0;
  for (let turn = 0; turn < surface.rays; turn++) {
    const from = new Vector3(next() * 14 - 2, next() * 12 - 2, turn % 2 ? 9 : -5);
    const direction = new Vector3(next() * 10, next() * 8, next() * surface.height).sub(from).normalize();
    const ray = { origin: from.toArray() as [number, number, number], direction: direction.toArray() as [number, number, number] };
    let walked = Infinity;
    for (let triangle = 0; triangle < worldTriangleCountV1(triangles); triangle++) walked = Math.min(walked, worldTriangleDistanceV1(triangles, triangle, ray));
    const found = raycastWorldSurfaceIndexV1(index, ray);
    const oracle = turn % 10 === 0 ? new Raycaster(from, direction).intersectObject(mesh)[0] : undefined;
    if (walked === Infinity) expect(found).toBeNull();
    else {
      met++;
      expect(found!.distance).toBeCloseTo(walked, 9);
    }
    if (turn % 10 === 0) expect(found?.distance ?? -1).toBeCloseTo(oracle?.distance ?? -1, 6);
  }
  expect(met).toBeGreaterThan(surface.rays / 4);
});

test("a refused hit is passed over for the next one behind it", () => {
  const positions = [0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 1, 0, 1, 1];
  const { index } = built({ positions, indices: null });
  const ray = { origin: [0.2, 0.2, 5] as const, direction: [0, 0, -1] as const };
  expect(raycastWorldSurfaceIndexV1(index, ray)!.distance).toBeCloseTo(4, 12);
  expect(raycastWorldSurfaceIndexV1(index, ray, (distance) => distance > 4.5)!.distance).toBeCloseTo(5, 12);
  const visited: number[] = [];
  const selected = raycastWorldSurfaceIndexV1(index, ray, (_distance, triangle) => { visited.push(triangle); return triangle === 0; });
  expect(selected?.triangle).toBe(0);
  expect(visited).toContain(1);
  expect(visited).toContain(0);
});

test("an empty surface is never met", () => {
  const { index } = built({ positions: [], indices: null });
  expect(raycastWorldSurfaceIndexV1(index, { origin: [0, 0, 1], direction: [0, 0, -1] })).toBeNull();
});

test("one index per geometry and revision is built in the background", async () => {
  const key = {};
  const triangles = sheet(fixture.surfaces[1]!);
  const first = worldSurfaceIndexV1(key, 0, () => triangles);
  expect(first.index).toBeNull();
  const index = await first.ready();
  expect(worldSurfaceIndexV1(key, 0, () => triangles).index).toBe(index);
  expect(worldSurfaceIndexV1(key, 1, () => triangles).index).toBeNull();
});

test("replacing a surface revision retires its build before it reads old triangles", async () => {
  const key = {};
  const before = sheet(fixture.surfaces[0]!);
  const after = sheet(fixture.surfaces[2]!);
  let oldReads = 0;
  const oldPositions = new Proxy(Array.from(before.positions), {
    get(target, property, receiver) {
      if (typeof property === "string" && /^\d+$/.test(property)) oldReads++;
      return Reflect.get(target, property, receiver);
    },
  });
  const old = worldSurfaceIndexV1(key, 0, () => ({ ...before, positions: oldPositions }));
  const oldReady = old.ready();
  const current = worldSurfaceIndexV1(key, 1, () => after);
  const index = await current.ready();
  expect(await oldReady).toBeNull();
  expect(await old.ready()).toBeNull();
  expect(oldReads).toBe(0);
  expect(index!.triangles).toBe(after);

  const mesh = new Mesh(new BufferGeometry().setAttribute("position", new BufferAttribute(after.positions, 3)).setIndex(new BufferAttribute(after.indices, 1)), new MeshBasicMaterial({ side: DoubleSide }));
  const origin = new Vector3(1, 1, 3), direction = new Vector3(0, 0, -1);
  const independent = new Raycaster(origin, direction).intersectObject(mesh)[0];
  const hit = raycastWorldSurfaceIndexV1(index!, { origin: [1, 1, 3], direction: [0, 0, -1] });
  expect(hit!.distance).toBeCloseTo(independent!.distance, 8);
  mesh.geometry.dispose();
  mesh.material.dispose();
});

test("cancelled consumers detach without withdrawing shared index work", async () => {
  const key = {};
  const triangles = sheet(fixture.surfaces[0]!);
  const firstOwner = new AbortController(), secondOwner = new AbortController();
  const first = worldSurfaceIndexV1(key, 0, () => triangles, firstOwner.signal);
  const second = worldSurfaceIndexV1(key, 0, () => triangles, secondOwner.signal);
  const firstReady = first.ready();
  const secondReady = second.ready();
  firstOwner.abort();
  expect(await firstReady).toBeNull();
  expect(await first.ready()).toBeNull();
  const index = await secondReady;
  expect(index!.triangles).toBe(triangles);
  expect(worldSurfaceIndexV1(key, 0, () => triangles).index).toBe(index);
});

test("the last cancellation releases incomplete work and the same revision can retry", async () => {
  const key = {};
  const triangles = sheet(fixture.surfaces[0]!);
  let starts = 0;
  const source = () => { starts++; return triangles; };
  const owner = new AbortController();
  const old = worldSurfaceIndexV1(key, 0, source, owner.signal);
  const retired = old.ready();
  owner.abort();
  expect(await retired).toBeNull();
  const fresh = new AbortController();
  expect((await worldSurfaceIndexV1(key, 0, source, fresh.signal).ready())!.triangles).toBe(triangles);
  expect(starts).toBe(2);
});

test("a passive index reader can complete after a gesture retires", async () => {
  const key = {};
  const triangles = sheet(fixture.surfaces[0]!);
  const owner = new AbortController();
  const pending = worldSurfaceIndexV1(key, 0, () => triangles, owner.signal).ready();
  const passive = worldSurfaceIndexV1(key, 0, () => triangles);
  owner.abort();
  expect(await pending).toBeNull();
  expect((await passive.ready())!.triangles).toBe(triangles);
});

for (const row of affine.cases) test(`affine cold and indexed rays match Three: ${row.name}`, () => {
  const triangles = { positions: affine.positions, indices: null };
  const matrix = new Matrix4().fromArray(row.matrix);
  const geometry = new BufferGeometry().setAttribute("position", new BufferAttribute(new Float32Array(triangles.positions), 3));
  const mesh = new Mesh(geometry, new MeshBasicMaterial({ side: DoubleSide }));
  mesh.matrixAutoUpdate = false; mesh.matrix.copy(matrix); mesh.updateMatrixWorld(true);
  const ray = { origin: row.origin as [number, number, number], direction: row.direction as [number, number, number] };
  const local = worldAffineLocalRayV1(row.matrix, ray);
  expect(local).not.toBeNull();
  const oracle = new Raycaster(new Vector3(...ray.origin), new Vector3(...ray.direction)).intersectObject(mesh).sort((a,b) => a.distance - b.distance);
  const accept = (distance: number) => distance >= row.sectionAfter;
  const expected = oracle.find(hit => accept(hit.distance));
  const cold = raycastWorldTrianglesV1(triangles, local!, accept);
  const indexed = raycastWorldSurfaceIndexV1(built(triangles).index, local!, accept);
  expect(cold?.triangle).toBe(expected?.faceIndex);
  expect(cold?.distance).toBeCloseTo(expected!.distance, 9);
  expect(indexed).toEqual(cold);
  geometry.dispose(); (mesh.material as MeshBasicMaterial).dispose();
});

test("singular affine transforms refuse local inversion", () => {
  const matrix = new Matrix4().makeScale(1, 0, 1);
  expect(worldAffineLocalRayV1(matrix.elements, { origin: [0,0,5], direction: [0,0,-1] })).toBeNull();
});
