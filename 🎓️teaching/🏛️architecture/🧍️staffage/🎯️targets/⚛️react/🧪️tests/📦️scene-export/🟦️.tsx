/// <reference path="../../../../🧪️tests/🧰️support/gltf-validator.d.ts" />
import { describe, expect, it, vi } from "vitest";
import { AnimationMixer, Mesh, SkinnedMesh, Vector3, type Material, type MeshStandardMaterial } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { FBXLoader } from "three/examples/jsm/loaders/FBXLoader.js";
import { composePlayground } from "../../🔨️modules/🧪️playground/🧊️model/🧩️compose/🟦️.ts";
import { encodePlaygroundModel, rangeAnimation } from "../../🔨️modules/🧪️playground/📤️export/🧊️model/⚙️encode/🟦️.ts";
import { exportPlaygroundModel } from "../../🔨️modules/🧪️playground/📤️export/🧊️model/🟦️.ts";

const title = { en: "Scene", de: "Szene" };
const material = (id: string, color: readonly [number, number, number, number]) => ({ id, title, baseColor: color, metallic: 0, roughness: 1, emissive: [0, 0, 0] as const, alphaMode: "opaque" as const, doubleSided: true, unlit: false });
const part = { version: "semio.model/v1" as const, id: "figure", title, nodes: [{ id: "body", parent: null, translation: [0, 0, 0] as const, rotation: [0, 0, 0, 1] as const, scale: [1, 1, 1] as const, mesh: "mesh" }], solids: [], meshes: [{ id: "mesh", primitives: [{ mode: "triangles" as const, material: "base", positions: [0, 0, 0, 1, 0, 0, 0, 1, 0], indices: [0, 1, 2] }] }], skins: [], materials: [material("base", [1, 0, 0, 1]), material("blue", [0, 0, 1, 1])], variants: [{ id: "blue-view", title, bindings: { base: "blue" } }], poses: [], animations: [], scenes: [{ id: "body-scene", title, nodes: ["body"] }] };
const scene = composePlayground([{ id: "one", document: part, xM: 0, zM: 0, yawDeg: 0, animation: null, pose: null, window: null, plantNode: null, route: { xM: 0, zM: 0, path: [{ xM: 2, zM: 0 }], startS: 0, durationS: 2 } }], { id: "scene", timelineS: 2, floor: null });
const opts = { scene: "body-scene", variant: "blue-view", report: () => {} };
const buffer = (bytes: Uint8Array): ArrayBuffer => bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) as ArrayBuffer;

describe("playground model export", () => {
  it("round-trips GLB and FBX through independent readers with animation", async () => {
    const glb = encodePlaygroundModel(scene, "glb", opts);
    expect(new TextDecoder().decode(glb.slice(0, 4))).toBe("glTF");
    const gltf = await new GLTFLoader().parseAsync(buffer(glb), "");
    let gltfMaterial: MeshStandardMaterial | undefined;
    gltf.scene.traverse((node) => { if (node instanceof Mesh) gltfMaterial = node.material as MeshStandardMaterial; });
    expect(gltfMaterial?.color.b).toBeGreaterThan(0.9);
    expect(gltfMaterial?.color.r).toBeLessThan(0.1);
    expect(gltf.animations[0]?.name).toBe("timeline");
    expect(gltf.animations[0]?.tracks.some((track) => track.name.includes("slot-0"))).toBe(true);
    const fbx = encodePlaygroundModel(scene, "fbx", opts);
    expect(new TextDecoder().decode(fbx.slice(0, 20))).toContain("Kaydara FBX Binary");
    const loaded = new FBXLoader().parse(buffer(fbx), "");
    let fbxMaterial: Material | undefined;
    loaded.traverse((node) => { if (node instanceof Mesh) fbxMaterial = Array.isArray(node.material) ? node.material[0] : node.material; });
    expect((fbxMaterial as MeshStandardMaterial | undefined)?.color.b).toBeGreaterThan(0.9);
    expect(loaded.animations[0]?.name).toBe("timeline");
    expect(loaded.animations[0]?.tracks.some((track) => track.name.includes("slot-0"))).toBe(true);
    expect(JSON.parse(new TextDecoder().decode(encodePlaygroundModel(scene, "json", opts))).animations[0].id).toBe("timeline");
  });
  it("terminates the worker when cancelled", async () => {
    const terminate = vi.fn();
    const postMessage = vi.fn();
    vi.stubGlobal("Worker", class { terminate = terminate; postMessage = postMessage; onmessage = null; onerror = null; });
    try {
      const controller = new AbortController();
      const range = { startS: 0.25, endS: 1.75, fps: 4 };
      const pending = exportPlaygroundModel(scene, "glb", { signal: controller.signal, range });
      controller.abort();
      await expect(pending).rejects.toMatchObject({ name: "AbortError" });
      expect(postMessage).toHaveBeenCalledOnce();
      expect(postMessage.mock.calls[0]![0]).toMatchObject({ range });
      expect(terminate).toHaveBeenCalledOnce();
    } finally { vi.unstubAllGlobals(); }
  });
  it("exports a still GLB at the chosen playhead without animation", async () => {
    const bytes = encodePlaygroundModel(scene, "glb", { ...opts, stillTimeS: 1 });
    const result = await new GLTFLoader().parseAsync(buffer(bytes), "");
    expect(result.animations).toHaveLength(0);
    expect(result.scene.getObjectByName("slot-0")?.position.z).toBeCloseTo(1, 5);
  });
  it("exports a still FBX at the playhead with the same skinned geometry as the still GLB", async () => {
    const identity = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1] as const;
    const skinned = { ...scene, nodes: [...scene.nodes.map((node) => node.id === "p0-body" ? { ...node, skin: "skin" } : node), { id: "joint", parent: "p0-body", translation: [0, 0, 0] as const, rotation: [0, 0, 0, 1] as const, scale: [1, 1, 1] as const }], skins: [{ id: "skin", joints: ["joint"], inverseBind: [identity] }], meshes: scene.meshes.map((mesh) => ({ ...mesh, primitives: mesh.primitives.map((primitive) => ({ ...primitive, joints: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], weights: [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0] })) })), animations: scene.animations.map((animation) => ({ ...animation, tracks: [...animation.tracks, { target: { node: "joint", path: "translation" as const }, interpolation: "linear" as const, keys: [0, animation.times.length - 1], values: [0, 0, 0, 0, 1, 0] }, { target: { node: "joint", path: "rotation" as const }, interpolation: "linear" as const, keys: [0, animation.times.length - 1], values: [0, 0, 0, 1, 0, Math.SQRT1_2, 0, Math.SQRT1_2] }] })) };
    const glb = await new GLTFLoader().parseAsync(buffer(encodePlaygroundModel(skinned, "glb", { ...opts, stillTimeS: 1 })), "");
    const moving = await new GLTFLoader().parseAsync(buffer(encodePlaygroundModel(skinned, "glb", opts)), "");
    const mixer = new AnimationMixer(moving.scene); mixer.clipAction(moving.animations[0]!).play(); mixer.setTime(1);
    const fbx = new FBXLoader().parse(buffer(encodePlaygroundModel(skinned, "fbx", { ...opts, stillTimeS: 1 })), "");
    const vertex = (root: typeof glb.scene, index = 0): Vector3 => {
      root.updateMatrixWorld(true);
      let mesh: SkinnedMesh | undefined;
      root.traverse((node) => { if (node instanceof SkinnedMesh) mesh = node; });
      expect(mesh).toBeDefined();
      mesh!.skeleton.update();
      return mesh!.localToWorld(mesh!.applyBoneTransform(index, new Vector3().fromBufferAttribute(mesh!.geometry.getAttribute("position"), index)));
    };
    expect(fbx.animations).toHaveLength(0);
    expect(moving.scene.getObjectByName("slot-0")?.position.z).toBeCloseTo(1);
    expect(moving.scene.getObjectByName("joint")?.parent?.name).toBe("p0-body");
    expect(moving.scene.getObjectByName("joint")?.parent?.parent?.name).toBe("slot-0");
    expect(moving.scene.getObjectByName("joint")?.getWorldPosition(new Vector3()).toArray()).toEqual([0, 0.5, 1]);
    expect(vertex(glb.scene).toArray()).toEqual(vertex(moving.scene).toArray().map((value) => expect.closeTo(value, 4)));
    expect(vertex(fbx).toArray()).toEqual(vertex(moving.scene).toArray().map((value) => expect.closeTo(value, 4)));
    expect(vertex(fbx, 1).toArray()).toEqual(vertex(moving.scene, 1).toArray().map((value) => expect.closeTo(value, 4)));
  });
  it("samples the selected material colour in a still FBX", () => {
    const source = { ...scene, animations: scene.animations.map((animation) => ({ ...animation, tracks: [...animation.tracks, { target: { material: "p0-blue", path: "baseColor" as const }, interpolation: "linear" as const, keys: [0, animation.times.length - 1], values: [0, 0, 1, 1, 0, 1, 0, 1] }] })) };
    const fbx = new FBXLoader().parse(buffer(encodePlaygroundModel(source, "fbx", { ...opts, stillTimeS: 1 })), "");
    let found: MeshStandardMaterial | undefined;
    fbx.traverse((node) => { if (node instanceof Mesh) found = (Array.isArray(node.material) ? node.material[0] : node.material) as MeshStandardMaterial; });
    expect(found?.color.g).toBeCloseTo(0.5, 5);
    expect(found?.color.b).toBeCloseTo(0.5, 5);
  });
  it("exports a sampled timeline range with interpolated boundaries to GLB and FBX", async () => {
    const options = { ...opts, range: { startS: 0.25, endS: 1.75, fps: 4 } };
    const gltf = await new GLTFLoader().parseAsync(buffer(encodePlaygroundModel(scene, "glb", options)), "");
    const glbTrack = gltf.animations[0]!.tracks.find((track) => track.name.includes("slot-0") && track.name.endsWith(".position"))!;
    expect(gltf.animations[0]!.duration).toBeCloseTo(1.5, 5);
    expect(glbTrack.times[0]).toBe(0);
    expect(glbTrack.values[2]).toBeCloseTo(0.25, 5);
    expect(glbTrack.values[glbTrack.values.length - 1]).toBeCloseTo(1.75, 5);
    expect(glbTrack.times.length).toBeGreaterThanOrEqual(7);
    const fbx = new FBXLoader().parse(buffer(encodePlaygroundModel(scene, "fbx", options)), "");
    const fbxTrack = fbx.animations[0]!.tracks.find((track) => track.name.includes("slot-0") && track.name.endsWith(".position"))!;
    expect(fbx.animations[0]!.duration).toBeCloseTo(1.5, 5);
    expect(fbxTrack.values[2]).toBeCloseTo(0.25, 5);
    expect(fbxTrack.values[fbxTrack.values.length - 1]).toBeCloseTo(1.75, 5);
    expect(() => encodePlaygroundModel(scene, "glb", { ...opts, range: { startS: 1, endS: 1, fps: 4 } })).toThrow();
    expect(() => encodePlaygroundModel(scene, "glb", { ...opts, range: { startS: 0, endS: 2, fps: 0 } })).toThrow();
  });
  it("keeps GLB animation times strictly increasing when sampled and authored keys collide in float32", async () => {
    const source = { ...scene, animations: [{ id: "timeline", title, durationS: 2, loop: false, times: [0, 1.00000001, 2], events: [], tracks: [{ target: { node: "slot-0", path: "translation" as const }, interpolation: "linear" as const, keys: [0, 1, 2], values: [0, 0, 0, 0, 0, 1, 0, 0, 2] }] }] };
    const bytes = encodePlaygroundModel(source, "glb", { ...opts, range: { startS: 0, endS: 2, fps: 1 } });
    const gltf = await new GLTFLoader().parseAsync(buffer(bytes), "");
    const track = gltf.animations[0]!.tracks.find((item) => item.name.includes("slot-0") && item.name.endsWith(".position"))!;
    expect([...track.times].every((time, index, times) => index === 0 || time > times[index - 1]!)).toBe(true);
    expect(gltf.animations[0]!.duration).toBeCloseTo(2, 6);
    expect(track.values[2]).toBeCloseTo(0, 6);
    expect(track.values[track.values.length - 1]).toBeCloseTo(2, 6);
    const validator = await import("gltf-validator");
    const report = await validator.default.validateBytes(bytes);
    expect(report.issues.numErrors).toBe(0);
  });
  it("retains the post-transition value when colliding GLB step keys round to one timestamp", async () => {
    const source = { ...scene, animations: [{ id: "timeline", title, durationS: 2, loop: false, times: [0, 1.00000001, 2], events: [], tracks: [{ target: { node: "slot-0", path: "translation" as const }, interpolation: "step" as const, keys: [0, 1, 2], values: [0, 0, 0, 0, 0, 1, 0, 0, 1] }] }] };
    const gltf = await new GLTFLoader().parseAsync(buffer(encodePlaygroundModel(source, "glb", { ...opts, range: { startS: 0, endS: 2, fps: 1 } })), "");
    const track = gltf.animations[0]!.tracks.find((item) => item.name.includes("slot-0") && item.name.endsWith(".position"))!;
    expect([...track.times].every((time, index, times) => index === 0 || time > times[index - 1]!)).toBe(true);
    const mixer = new AnimationMixer(gltf.scene);
    mixer.clipAction(gltf.animations[0]!).play();
    mixer.setTime(1);
    expect(gltf.scene.getObjectByName("slot-0")?.position.z).toBeCloseTo(1, 6);
  });
  it("retains step transitions, quaternion interpolation and in-range events", () => {
    const source = { id: "timeline", title, durationS: 2, loop: false, times: [0, 0.3333333334, 2], events: [{ t: 0.5, id: "inside" }, { t: 1.9, id: "outside" }], tracks: [
      { target: { node: "slot-0", path: "translation" } as const, interpolation: "step" as const, keys: [0, 1, 2], values: [0, 0, 0, 1, 0, 0, 2, 0, 0] },
      { target: { node: "slot-0", path: "rotation" } as const, interpolation: "linear" as const, keys: [0, 2], values: [0, 0, 0, 1, 0, 1, 0, 0] },
    ] };
    const output = rangeAnimation(source, { startS: 0.25, endS: 1.75, fps: 4 });
    const step = output.tracks[0]!;
    const transition = step.keys.findIndex((key) => Math.abs(output.times[key]! - (0.3333333334 - 0.25)) < 1e-12);
    expect(transition).toBeGreaterThan(0);
    expect(step.values[transition * 3]).toBe(1);
    expect(output.events).toEqual([{ t: 0.25, id: "inside" }]);
    const rotation = output.tracks[1]!.values;
    expect(rotation[1]).toBeCloseTo(Math.sin(Math.PI / 16), 5);
    expect(rotation[3]).toBeCloseTo(Math.cos(Math.PI / 16), 5);
  });
  it("retains authored fractional sample rates and full-clip loop metadata", () => {
    const source = { id: "timeline", title, durationS: 100, loop: true, times: [0, 100], events: [], tracks: [{ target: { node: "slot-0", path: "translation" } as const, interpolation: "linear" as const, cycleTranslation: [1, 0, 0] as const, keys: [0, 1], values: [0, 0, 0, 1, 0, 0] }] };
    const result = rangeAnimation(source, { startS: 0, endS: 100, fps: 0.01 });
    expect(result.times).toEqual([0, 100]);
    expect(result.loop).toBe(true);
    expect(result.tracks[0]!.cycleTranslation).toEqual([1, 0, 0]);
  });
  it("retargets material animation to the selected GLB variant", () => {
    const source = { ...scene, animations: scene.animations.map((animation) => ({ ...animation, tracks: [...animation.tracks, { target: { material: "p0-base", path: "baseColor" as const }, interpolation: "linear" as const, keys: [0, animation.times.length - 1], values: [1, 0, 0, 1, 0, 1, 0, 1] }, { target: { material: "p0-blue", path: "baseColor" as const }, interpolation: "linear" as const, keys: [0, animation.times.length - 1], values: [0, 0, 1, 1, 0, 1, 1, 1] }] })) };
    const bytes = encodePlaygroundModel(source, "glb", { ...opts, range: { startS: 0.25, endS: 1.75, fps: 4 } });
    const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    const json = JSON.parse(new TextDecoder().decode(bytes.subarray(20, 20 + view.getUint32(12, true))).trim());
    const material = json.meshes[0].primitives[0].material;
    const pointers = json.animations[0].channels.flatMap((channel: { target: { extensions?: { KHR_animation_pointer?: { pointer: string } } } }) => channel.target.extensions?.KHR_animation_pointer?.pointer ?? []);
    expect(pointers).toContain(`/materials/${material}/pbrMetallicRoughness/baseColorFactor`);
    expect(pointers.filter((pointer: string) => pointer === `/materials/${material}/pbrMetallicRoughness/baseColorFactor`)).toHaveLength(1);
  });
});
