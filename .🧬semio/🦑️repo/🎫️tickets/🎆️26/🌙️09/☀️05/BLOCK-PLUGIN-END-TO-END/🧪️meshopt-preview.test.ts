import { expect, test } from "bun:test";
import { MeshoptEncoder } from "meshoptimizer";
import { Box3, Mesh } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { WorldGlbLoader } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧩️glb-surface/🟦️.tsx";
import { writeMeshPartsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🧊️mesh-parts/🟦️.ts";
import { modelGlbStepsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🔄️conversion/🟦️.ts";
import vector from "./🔣️meshopt-preview.json";

async function triangleGlb(decodedCount = 3): Promise<Uint8Array> {
  if (typeof globalThis.ProgressEvent === "undefined") globalThis.ProgressEvent = class extends Event { constructor(type: string, init?: ProgressEventInit) { super(type); Object.assign(this, init); } } as typeof ProgressEvent;
  await MeshoptEncoder.ready;
  const positions = new Float32Array(vector.positions);
  const compressed = MeshoptEncoder.encodeVertexBuffer(new Uint8Array(positions.buffer), 3, 12);
  const indices = new Uint16Array(vector.indices);
  const compressedIndices = MeshoptEncoder.encodeIndexBuffer(new Uint8Array(indices.buffer), 3, 2);
  const offset = (compressed.length + 3) & ~3;
  const binary = new Uint8Array(offset + compressedIndices.length);
  binary.set(compressed); binary.set(compressedIndices, offset);
  const document = { asset: { version: "2.0" }, extensionsUsed: [vector.required], extensionsRequired: [vector.required],
    buffers: [{ byteLength: binary.length }, { byteLength: decodedCount * 12 + 6, extensions: { EXT_meshopt_compression: { fallback: true } } }], bufferViews: [
      { buffer: 1, byteOffset: 0, byteLength: decodedCount * 12, byteStride: 12, extensions: { EXT_meshopt_compression: { buffer: 0, byteOffset: 0, byteLength: compressed.length, byteStride: 12, count: decodedCount, mode: "ATTRIBUTES", filter: "NONE" } } },
      { buffer: 1, byteOffset: decodedCount * 12, byteLength: indices.byteLength, extensions: { EXT_meshopt_compression: { buffer: 0, byteOffset: offset, byteLength: compressedIndices.length, byteStride: 2, count: 3, mode: "TRIANGLES" } } },
    ], accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3", min: [0,0,0], max: [1,1,0] }, { bufferView: 1, componentType: 5123, count: 3, type: "SCALAR" }],
    meshes: [{ primitives: [{ attributes: { POSITION: 0 }, indices: 1 }] }], nodes: [{ mesh: 0 }], scenes: [{ nodes: [0] }], scene: 0 };
  const json = new TextEncoder().encode(JSON.stringify(document));
  const jsonLength = (json.length + 3) & ~3, binLength = (binary.length + 3) & ~3;
  const glb = new Uint8Array(28 + jsonLength + binLength); const view = new DataView(glb.buffer);
  view.setUint32(0, 0x46546c67, true); view.setUint32(4, 2, true); view.setUint32(8, glb.length, true);
  view.setUint32(12, jsonLength, true); view.setUint32(16, 0x4e4f534a, true); glb.fill(32, 20, 20 + jsonLength); glb.set(json, 20);
  view.setUint32(20 + jsonLength, binLength, true); view.setUint32(24 + jsonLength, 0x004e4942, true); glb.set(binary, 28 + jsonLength);
  return glb;
}

test("required meshopt triangle loads through HTTP and retained object URL", async () => {
  const glb = await triangleGlb();
  const server = Bun.serve({ port: 0, fetch: () => new Response(glb, { headers: { "content-type": "model/gltf-binary", "content-length": String(glb.length) } }) });
  const objectUrl = URL.createObjectURL(new Blob([glb]));
  try {
    for (const url of [server.url.href + "triangle.glb", objectUrl]) {
      const gltf = await new Promise<any>((resolve, reject) => new WorldGlbLoader().load(url, resolve, undefined, reject));
      let mesh: Mesh | undefined; gltf.scene.traverse((child: unknown) => { if (child instanceof Mesh) mesh = child; });
      expect(mesh).toBeDefined(); expect(Array.from(mesh!.geometry.getAttribute("position").array)).toEqual(vector.positions);
      expect(Array.from(mesh!.geometry.index!.array)).toEqual(vector.indices);
    }
  } finally { URL.revokeObjectURL(objectUrl); server.stop(true); }
});

test("required meshopt single unposed GLB preserves exact bytes", async () => {
  const glb = await triangleGlb();
    const part = { name: "triangle", url: "source", translation: [0,0,0] as [number,number,number], rotation: [0,0,0,1] as [number,number,number,number], scale: [1,1,1] as [number,number,number] };
    const source = { read: async () => glb, signal: new AbortController().signal, progress: () => {} };
    const same = await writeMeshPartsV1({ format: "glb", parts: [part] }, source);
    expect(new Uint8Array(await same.arrayBuffer())).toEqual(glb);
    const damaged = glb.slice(); new DataView(damaged.buffer).setUint32(4, 1, true);
    await expect(writeMeshPartsV1({ format: "glb", parts: [part] }, { ...source, read: async () => damaged })).rejects.toThrow("mesh-parts.unreadable");
    const controller = new AbortController(); let completed = false;
    await expect(writeMeshPartsV1({ format: "glb", parts: [part] }, { signal: controller.signal, progress: done => { if (done === 1000) completed = true; }, read: async () => { controller.abort(); return glb; } })).rejects.toThrow();
    expect(completed).toBe(false);
});

test("canonical model validation admits a required meshopt GLB", async () => {
  const bytes = await triangleGlb();
  const steps = modelGlbStepsV1("triangle.glb", "model/gltf-binary", bytes, bytes.length);
  let step = steps.next(); while (!step.done) step = steps.next();
  expect(step.value).toBe(bytes);
});

test("posed required meshopt export preserves the triangle in GLB, glTF and OBJ", async () => {
  const glb = await triangleGlb();
  const part = { name: "triangle", url: "source", translation: [2,0,0] as [number,number,number], rotation: [0,0,0,1] as [number,number,number,number], scale: [1,1,1] as [number,number,number] };
  for (const format of ["glb", "gltf", "obj"] as const) {
    const file = await writeMeshPartsV1({ format, parts: [part] }, { read: async () => glb, signal: new AbortController().signal, progress: () => {} });
    const object = format === "obj" ? new OBJLoader().parse(await file.text()) : (await new GLTFLoader().parseAsync(format === "glb" ? await file.arrayBuffer() : await file.text(), "")).scene;
    const box = new Box3().setFromObject(object, true);
    expect(box.min.toArray()).toEqual([2,0,0]); expect(box.max.toArray()).toEqual([3,1,0]);
    let triangles = 0; object.traverse((child: any) => { if (child.geometry) triangles += (child.geometry.index ?? child.geometry.getAttribute("position")).count / 3; });
    expect(triangles).toBe(1);
  }
});

test("meshopt export bounds decoded bytes before worker creation and retires a cancelled worker", async () => {
  const previous = globalThis.Worker;
  const part = { name: "triangle", url: "source", translation: [2,0,0] as [number,number,number], rotation: [0,0,0,1] as [number,number,number,number], scale: [1,1,1] as [number,number,number] };
  let created = 0, terminated = 0, complete = false;
  const controller = new AbortController();
  class ControlledWorker {
    onmessage: unknown; onerror: unknown;
    constructor() { created++; }
    postMessage() { queueMicrotask(() => controller.abort()); }
    terminate() { terminated++; }
  }
  try {
    globalThis.Worker = ControlledWorker as unknown as typeof Worker;
    const oversized = await triangleGlb(5_592_406);
    await expect(writeMeshPartsV1({ format: "obj", parts: [part] }, { read: async () => oversized, signal: new AbortController().signal, progress: () => {} })).rejects.toThrow();
    expect(created).toBe(0);
    const large = await triangleGlb(3_000_000);
    await expect(writeMeshPartsV1({ format: "obj", parts: [part, { ...part, name: "second" }] }, { read: async () => large, signal: new AbortController().signal, progress: () => {} })).rejects.toThrow("mesh-parts.unreadable:second");
    expect(created).toBe(0);
    const bytes = await triangleGlb();
    await expect(writeMeshPartsV1({ format: "obj", parts: [part] }, { read: async () => bytes, signal: controller.signal, progress: done => { if (done === 1000) complete = true; } })).rejects.toThrow();
    expect([created, terminated, complete]).toEqual([1, 1, false]);
  } finally { globalThis.Worker = previous; }
});

test("malformed compressed payload refuses the named part without completion", async () => {
  const glb = await triangleGlb();
  const binary = 28 + new DataView(glb.buffer).getUint32(12, true);
  glb.fill(0, binary, Math.min(glb.length, binary + 16));
  const part = { name: "damaged triangle", url: "source", translation: [2,0,0] as [number,number,number], rotation: [0,0,0,1] as [number,number,number,number], scale: [1,1,1] as [number,number,number] };
  let complete = false;
  await expect(writeMeshPartsV1({ format: "obj", parts: [part] }, { read: async () => glb, signal: new AbortController().signal, progress: done => { if (done === 1000) complete = true; } })).rejects.toThrow("mesh-parts.unreadable:damaged triangle");
  expect(complete).toBe(false);
});
