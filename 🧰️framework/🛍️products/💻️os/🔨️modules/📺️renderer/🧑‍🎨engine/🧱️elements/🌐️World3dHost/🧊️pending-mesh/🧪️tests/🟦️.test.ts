import { expect, spyOn, test } from "bun:test";
import { BufferGeometry, Float32BufferAttribute, Group, Mesh, MeshBasicMaterial, PointLight, Raycaster, Texture, Vector3 } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { modelFilesV1 } from "../../../🛠️ShellHelpers/🧊️model-file/🟦️.ts";
import models from "../../../🛠️ShellHelpers/🧊️model-file/🧪️tests/🧫️fixtures/🔣️.json";
import { WorldGlbLoader } from "../../🧩️glb-surface/🟦️.tsx";
import { openPendingWorldSurfaceV1, ownPendingWorldSurfaceV1 } from "../🟦️.ts";
import fixture from "./scene.json";

test("the pending surface preserves geometry, rejects hits and releases shared resources once", () => {
  const root = new Group();
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(fixture.triangle.flat(), 3));
  const map = new Texture();
  const material = new MeshBasicMaterial({ map, opacity: fixture.sourceOpacity });
  const primary = new Mesh(geometry, material);
  const duplicate = new Mesh(geometry, material);
  const light = new PointLight();
  root.add(primary, duplicate, light);
  root.updateMatrixWorld(true);
  const ray = new Raycaster(new Vector3(...fixture.camera), new Vector3(...fixture.direction));
  expect(ray.intersectObject(root, true).length).toBe(2);

  const retired = { geometry: 0, material: 0, map: 0 };
  geometry.addEventListener("dispose", () => ++retired.geometry);
  material.addEventListener("dispose", () => ++retired.material);
  map.addEventListener("dispose", () => ++retired.map);
  const pending = ownPendingWorldSurfaceV1(root, [root]);
  expect(primary.geometry.getAttribute("position").array).toEqual(new Float32Array(fixture.triangle.flat()));
  expect(ray.intersectObject(pending.scene, true)).toEqual([]);
  expect(material.transparent).toBe(true);
  expect(material.depthWrite).toBe(false);
  expect(material.opacity).toBeCloseTo(fixture.expectedOpacity);
  expect(light.visible).toBe(false);
  pending.release();
  pending.release();
  expect(retired).toEqual({ geometry: 1, material: 1, map: 1 });
});

test("the pending World importer displays the independently decoded normalized model before authoring", async () => {
  const input = models.models.find(entry => entry.name.endsWith(".obj"));
  if (!input || !("text" in input) || typeof input.text !== "string") throw new Error("Missing shared OBJ fixture");
  const source = new File([input.text], input.name);
  const signal = new AbortController().signal;
  const previews: File[] = [];
  const selected = await modelFilesV1([source], 100_000, 100_000, { signal, progress() {}, preview: file => void previews.push(file) });
  expect(selected[0]?.file).toBe(source);
  expect(previews).toHaveLength(1);
  const retainedPreviews: File[] = [];
  const retained = await modelFilesV1([source], 0, 100_000, { signal, progress() {}, preview: file => void retainedPreviews.push(file) });
  expect(retainedPreviews).toHaveLength(1);
  expect(retained[0]?.file).toBe(retainedPreviews[0]);
  const file = previews[0]!;
  const surface = await openPendingWorldSurfaceV1(file, signal);
  const decoded = await new GLTFLoader().parseAsync(await file.arrayBuffer(), "");
  const positions = (scene: typeof surface.scene) => {
    const buffers: number[][] = [];
    scene.traverse(object => {
      if (object instanceof Mesh) buffers.push(Array.from(object.geometry.getAttribute("position").array));
    });
    return buffers;
  };
  expect(positions(surface.scene).length).toBeGreaterThan(0);
  expect(positions(surface.scene)).toEqual(positions(decoded.scene));
  surface.release();

  const cancelled = new AbortController();
  cancelled.abort();
  await expect(openPendingWorldSurfaceV1(file, cancelled.signal)).rejects.toHaveProperty("name", "AbortError");
});


test("retiring a viewport promptly stops waiting for a pending file read", async () => {
  const gate = Promise.withResolvers<ArrayBuffer>();
  const decode = spyOn(WorldGlbLoader.prototype, "parseAsync");
  const file = new File([Uint8Array.from(fixture.pendingRead.bytes)], fixture.pendingRead.name);
  let reads = 0;
  file.arrayBuffer = () => { reads++; return gate.promise; };
  const controller = new AbortController();
  const reason = new Error("retired viewport");
  const result = openPendingWorldSurfaceV1(file, controller.signal).then(() => "loaded", error => error);
  await Promise.resolve();
  expect(reads).toBe(1);
  controller.abort(reason);
  try {
    expect(await Promise.race([result, new Promise(resolve => setTimeout(() => resolve("still waiting"), fixture.pendingRead.deadlineMs))])).toBe(reason);
  } finally {
    gate.resolve(Uint8Array.from(fixture.pendingRead.bytes).buffer);
    await result;
    await Promise.resolve();
    const calls = decode.mock.calls.length;
    decode.mockRestore();
    expect(calls).toBe(0);
  }
});


test("retiring a viewport stops waiting for a decoder and disposes its late surface", async () => {
  const gate = Promise.withResolvers<any>(), started = Promise.withResolvers<void>();
  const decode = spyOn(WorldGlbLoader.prototype, "parseAsync").mockImplementation(() => { started.resolve(); return gate.promise; });
  const geometry = new BufferGeometry(), texture = new Texture(), material = new MeshBasicMaterial({ map: texture }), scene = new Group();
  scene.add(new Mesh(geometry, material));
  const released = { geometry: 0, material: 0, texture: 0 };
  geometry.addEventListener("dispose", () => released.geometry++);
  material.addEventListener("dispose", () => released.material++);
  texture.addEventListener("dispose", () => released.texture++);
  const controller = new AbortController(), reason = new Error("retired during decode");
  const file = new File([Uint8Array.from(fixture.pendingDecode.bytes)], fixture.pendingDecode.name);
  const result = openPendingWorldSurfaceV1(file, controller.signal).then(() => "loaded", error => error);
  await started.promise;
  controller.abort(reason);
  try {
    expect(await Promise.race([result, new Promise(resolve => setTimeout(() => resolve("still waiting"), fixture.pendingDecode.deadlineMs))])).toBe(reason);
  } finally {
    gate.resolve({scene, scenes:[scene]});
    await result;
    await new Promise(resolve => setTimeout(resolve, 0));
    decode.mockRestore();
  }
  expect(released).toEqual({ geometry: 1, material: 1, texture: 1 });
});
