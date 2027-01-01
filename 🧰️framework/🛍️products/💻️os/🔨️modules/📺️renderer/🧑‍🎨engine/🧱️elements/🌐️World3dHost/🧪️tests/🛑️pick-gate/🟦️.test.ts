import { expect, test } from "bun:test";
import { BackSide, Box3, BufferAttribute, BufferGeometry, DoubleSide, Mesh, MeshBasicMaterial, OrthographicCamera, Raycaster, Vector2, Vector3 } from "three";
import { createWorldPickGateV1 } from "../../🛑️pick-gate/🟦️.ts";
import { createWorldStaticSurfacePickerV1 } from "../../🧱️instance-layers/🧊️instance-node/👷️surface-pick-binding.ts";
import { WORLD_BVH_TRIANGLES } from "../../🎨️mesh-render/🌲️surface-raycast/🟦️.ts";
import fixture from "./🔣️.json";

test("pending surface blocks only its intersecting gesture until an independent press", async () => {
  const [left, top, width, height] = fixture.viewport as [number, number, number, number];
  const camera = new OrthographicCamera(-2, 2, 2, -2, 0.1, 20);
  camera.position.z = fixture.cameraZ;
  camera.updateMatrixWorld();
  const bounds = new Box3(new Vector3().fromArray(fixture.bounds, 0), new Vector3().fromArray(fixture.bounds, 3));
  const raycaster = new Raycaster();
  const gate = createWorldPickGateV1();
  gate.bindView(camera, () => ({ left, top, width, height }));
  let starts = 0;
  let cancelled = 0;
  let finish: () => void = () => {};
  gate.setCancelCapture(() => { cancelled++; return true; });
  const unbind = gate.register((ray, signal) => {
    if (!ray.intersectsBox(bounds)) return null;
    starts++;
    return {
      share: 0.375,
      ready: () => new Promise(resolve => {
        finish = () => resolve(null);
        signal.addEventListener("abort", finish, { once: true });
      }),
    };
  });
  for (const { name, pointer, xy, allow } of fixture.interactions) {
    const [clientX, clientY] = xy as [number, number];
    raycaster.setFromCamera(new Vector2(2 * (clientX - left) / width - 1, 1 - 2 * (clientY - top) / height), camera);
    if (name === "onPointerDown" && clientX >= left) expect(raycaster.ray.intersectsBox(bounds)).toBe(!allow);
    const event = Object.assign(new Event(name), { pointerId: pointer, clientX, clientY, buttons: Number(name === "onPointerDown") });
    expect(gate.allow(name as "onPointerDown" | "onPointerUp" | "onClick", event)).toBe(allow);
    expect(gate.allow(name as "onPointerDown" | "onPointerUp" | "onClick", event)).toBe(allow);
  }
  expect(starts).toBe(1);
  expect(cancelled).toBe(1);
  expect(gate.progress()).toBe(0.375);
  gate.cancel();
  await Promise.resolve();
  expect(gate.progress()).toBeNull();
  unbind();
});

test("the prepared large surface returns the same grouped, transformed triangle as Three", async () => {
  const shape = fixture.largeSurface;
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float32Array(shape.vertices), 3));
  const indices = new Uint16Array((WORLD_BVH_TRIANGLES + 1) * 3);
  indices.set(shape.head);
  for (let at = shape.head.length; at < indices.length; at += 3) indices.set(shape.filler, at);
  geometry.setIndex(new BufferAttribute(indices, 1));
  for (const [start, count, material] of shape.groups) geometry.addGroup(start!, count!, material!);
  geometry.setDrawRange(0, indices.length);
  const materials = [new MeshBasicMaterial({ side: BackSide }), new MeshBasicMaterial({ side: DoubleSide })];
  const mesh = new Mesh(geometry, materials);
  mesh.scale.fromArray(shape.scale);
  mesh.updateMatrixWorld(true);
  const camera = new OrthographicCamera(-2, 2, 2, -2, 0.1, 20);
  camera.position.z = fixture.cameraZ;
  camera.updateMatrixWorld();
  const gate = createWorldPickGateV1();
  gate.bindView(camera, () => ({ left: 0, top: 0, width: 100, height: 100 }));
  const picker = createWorldStaticSurfacePickerV1(gate, geometry);
  picker.onSurfaceMesh(mesh);
  try {
    expect(gate.allow("onPointerMove", Object.assign(new Event("pointermove"), { clientX: 50, clientY: 50, buttons: 0 }))).toBe(false);
    await new Promise<void>((resolve, reject) => {
      const unsubscribe = gate.subscribeStatus(() => {
        if (gate.progress() !== null) return;
        clearTimeout(timer);
        unsubscribe();
        resolve();
      });
      const timer = setTimeout(() => { unsubscribe(); reject(Error("surface index did not finish")); }, 3000);
    });
    const raycaster = new Raycaster();
    raycaster.setFromCamera(new Vector2(0, 0), camera);
    const expected: ReturnType<typeof raycaster.intersectObject> = [];
    const actual: typeof expected = [];
    Mesh.prototype.raycast.call(mesh, raycaster, expected);
    picker.raycast.call(mesh, raycaster, actual);
    expect(expected[0]?.faceIndex).toBe(shape.expectedFace);
    expect(actual).toEqual(expected);
  } finally {
    picker.onSurfaceMesh(null);
    geometry.dispose();
    for (const material of materials) material.dispose();
  }
});
