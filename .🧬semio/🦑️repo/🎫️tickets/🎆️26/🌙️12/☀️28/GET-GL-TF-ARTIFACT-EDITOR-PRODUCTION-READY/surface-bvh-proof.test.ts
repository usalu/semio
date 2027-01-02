import { expect, test } from "bun:test";
import { BackSide, BufferAttribute, BufferGeometry, DoubleSide, FrontSide, Mesh, MeshBasicMaterial, Raycaster, Vector3 } from "three";
import { worldLocalRay } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🌲️surface-raycast/📏️local-ray.ts";
import { prepareSurfaceBvh } from "./surface-bvh-proof.ts";
import fixture from "./surface-bvh-proof.json";

function geometry() {
  const result = new BufferGeometry();
  result.setAttribute("position", new BufferAttribute(new Float32Array(fixture.positions), 3));
  result.setAttribute("uv", new BufferAttribute(new Float32Array(fixture.uv), 2));
  result.setAttribute("uv1", new BufferAttribute(new Float32Array(fixture.uv), 2));
  result.setAttribute("normal", new BufferAttribute(new Float32Array(fixture.indices.flatMap(() => [0, 0, 1])), 3));
  result.setIndex(new BufferAttribute(new Uint16Array(fixture.indices), 1));
  for (const [start, count, material] of fixture.groups) result.addGroup(start!, count!, material!);
  result.setDrawRange(fixture.range[0]!, fixture.range[1]!);
  return result;
}

test("transferred owned copies restore exact side, range, UV and hit distance", async () => {
  const source = geometry();
  const positions = source.getAttribute("position").array;
  const indices = source.index!.array;
  const sent: ArrayBuffer[] = [];
  const workerFactory = () => {
    const worker = new Worker(new URL("./surface-bvh-proof.worker.ts", import.meta.url), { type: "module" });
    const post = worker.postMessage.bind(worker);
    worker.postMessage = ((value: unknown, transfer: Transferable[]) => { sent.push(...transfer as ArrayBuffer[]); post(value, transfer); }) as typeof worker.postMessage;
    return worker;
  };
  const bvh = await prepareSurfaceBvh(source, new AbortController().signal, workerFactory);
  expect(sent.length).toBe(2);
  expect(sent.every(buffer => buffer.byteLength === 0)).toBe(true);
  expect(positions.byteLength).toBe(fixture.positions.length * 4);
  expect(indices.byteLength).toBe(fixture.indices.length * 2);
  expect(Array.from(indices)).toEqual(fixture.indices);
  const sides = [FrontSide, BackSide, DoubleSide];
  for (const first of sides) for (const second of sides) for (const scale of [1, -1]) {
    const material = [new MeshBasicMaterial({ side: first }), new MeshBasicMaterial({ side: second })];
    const mesh = new Mesh(source, material); mesh.scale.x = scale; mesh.position.set(1e8, 0, 0); mesh.updateMatrixWorld(true);
    for (const [x,y,z,dx,dy,dz,near,far] of fixture.rays) {
      const ray = new Raycaster(new Vector3(1e8 + x! * scale,y,z),new Vector3(dx,dy,dz),near,far);
      const expected: Parameters<Mesh["raycast"]>[1] = []; Mesh.prototype.raycast.call(mesh,ray,expected); expected.sort((a,b) => a.distance - b.distance);
      const local = worldLocalRay(mesh,ray)!;
      const hit = bvh.cast({ origin: local.ray.origin.toArray(), direction: local.ray.direction.toArray(), sides: material.map(value => value.side), near: local.near, far: local.far });
      expect(Boolean(hit)).toBe(expected.length > 0);
      if (hit && expected.length) {
        expect(hit.distance / (local.near === 0 ? 1 : local.near / near!)).toBeCloseTo(expected[0]!.distance,5);
        expect(hit.faceIndex).toBe(expected[0]!.faceIndex);
        expect(hit.uv![0]).toBeCloseTo(expected[0]!.uv!.x,5);
        expect(hit.uv1![0]).toBeCloseTo(expected[0]!.uv1!.x,5);
        expect(hit.normal![2]).toBeCloseTo(expected[0]!.normal!.z,5);
        expect(hit.point[2]).toBeCloseTo(expected[0]!.point.z,5);
        expect(hit.face!.a).toBe(expected[0]!.face!.a);
        expect(hit.face!.materialIndex).toBe(expected[0]!.face!.materialIndex);
        expect(hit.barycoord!.reduce((sum, value) => sum + value, 0)).toBeCloseTo(1,5);
      }
    }
    material.forEach(value => value.dispose());
  }
  source.dispose();
});

test("cancellation fences a late worker result", async () => {
  const source = geometry();
  const controller = new AbortController();
  const pending = prepareSurfaceBvh(source, controller.signal);
  controller.abort();
  await expect(pending).rejects.toMatchObject({ name: "AbortError" });
  expect(source.getAttribute("position").array.byteLength).toBe(fixture.positions.length * 4);
  source.dispose();
});

test("changed topology and changed position version refuse publication", async () => {
  for (const change of ["groups", "range", "positions"]) {
    const source = geometry();
    const pending = prepareSurfaceBvh(source, new AbortController().signal);
    if (change === "groups") source.groups[0]!.materialIndex = 1;
    if (change === "range") source.setDrawRange(3, 3);
    if (change === "positions") source.getAttribute("position").needsUpdate = true;
    await expect(pending).rejects.toThrow("stale geometry");
    source.dispose();
  }
});

test("late reply after cancellation is suppressed and worker errors reject", async () => {
  const source = geometry();
  let terminated = 0;
  const fake = { onmessage: null, onerror: null, postMessage() {}, terminate() { terminated++; } } as unknown as Worker;
  const abort = new AbortController();
  const pending = prepareSurfaceBvh(source, abort.signal, () => fake);
  abort.abort();
  fake.onmessage!({ data: { ok: true, data: {} } } as MessageEvent);
  await expect(pending).rejects.toMatchObject({ name: "AbortError" });
  expect(terminated).toBe(1);
  const failure = prepareSurfaceBvh(source, new AbortController().signal, () => fake);
  fake.onmessage!({ data: { ok: false, error: "invalid build" } } as MessageEvent);
  await expect(failure).rejects.toThrow("invalid build");
  expect(terminated).toBe(2);
  source.dispose();
});

test("worker refuses an oversized serialized result", async () => {
  const source = geometry();
  await expect(prepareSurfaceBvh(source, new AbortController().signal, undefined, undefined, 1)).rejects.toThrow("worker result budget");
  source.dispose();
});

test("ungrouped single and material-array rays match Three", async () => {
  const source = geometry(); source.clearGroups();
  const index = await prepareSurfaceBvh(source, new AbortController().signal);
  for (const side of [FrontSide, BackSide, DoubleSide]) for (const grouped of [false, true]) for (const z of [-5, 5]) {
    const material = new MeshBasicMaterial({ side });
    const mesh = new Mesh(source, grouped ? [material] : material); mesh.updateMatrixWorld(true);
    const ray = new Raycaster(new Vector3(0.25, 0.25, z), new Vector3(0, 0, -Math.sign(z)));
    const expected: Parameters<Mesh["raycast"]>[1] = []; mesh.raycast(ray, expected);
    const hit = index.cast({ origin: [0.25, 0.25, z], direction: [0, 0, -Math.sign(z)], sides: grouped ? [side] : side, near: 0, far: 10 });
    expect(Boolean(hit)).toBe(expected.length > 0);
    if (expected.length) expect(hit!.distance).toBeCloseTo(Math.min(...expected.map(value => value.distance)), 5);
    material.dispose();
  }
  index.dispose(); source.dispose();
});
