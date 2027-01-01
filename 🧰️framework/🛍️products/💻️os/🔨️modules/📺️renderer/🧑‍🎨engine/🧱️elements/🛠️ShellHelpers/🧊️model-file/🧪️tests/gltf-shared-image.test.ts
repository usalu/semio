// @vitest-environment node
import { readFileSync } from "node:fs";
import { expect, test } from "vitest";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { Texture } from "three";
import validator from "gltf-validator";
import { modelSelectionV1 } from "../🟦️.ts";
import law from "./🧫️fixtures/gltf-shared-image.json";

const original = JSON.parse(readFileSync(new URL("../../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📥️import/🧪️tests/file-set-texture.json", import.meta.url), "utf8"));
const controller = () => ({ signal: new AbortController().signal, progress() {} });

function selected(mismatch = false) {
  const doc = structuredClone(original.document);
  doc.images = Array.from({ length: law.imageCount }, (_, at) => ({ uri: doc.images[0].uri, ...(mismatch && at === 1 ? { mimeType: law.mismatchMedia } : {}) }));
  doc.textures = doc.images.map((_: unknown, source: number) => ({ source }));
  doc.materials = doc.images.map((_: unknown, index: number) => ({ pbrMetallicRoughness: { baseColorTexture: { index }, metallicFactor: 0, roughnessFactor: 1 } }));
  const primitive = doc.meshes[0].primitives[0];
  doc.meshes[0].primitives = doc.materials.map((_: unknown, material: number) => ({ ...primitive, material }));
  const files = [new File([JSON.stringify(doc)], "model.gltf"), ...original.resources.map((item: {path:string; bytes:number[]}) => new File([Uint8Array.from(item.bytes)], item.path))];
  const limit = files.reduce((total, file) => total + file.size, 0) + law.headroomBytes;
  return { doc, files, limit };
}

function glbDocument(bytes: Uint8Array) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const length = view.getUint32(12, true);
  return JSON.parse(new TextDecoder().decode(bytes.subarray(20, 20 + length)).trim());
}

test("shared selected image reaches every material within the conversion budget", async () => {
  const { doc, files, limit } = selected();
  const before = await Promise.all(files.map(file => file.arrayBuffer()));
  const result = await modelSelectionV1(files, 0, limit, controller());
  expect(result).toHaveLength(1);
  expect(result[0]).toHaveProperty("file");
  if (!("file" in result[0]!)) throw new Error("selection refused");
  const bytes = new Uint8Array(await result[0].file.arrayBuffer());
  expect(bytes.length).toBeLessThanOrEqual(limit);
  const converted = glbDocument(bytes);
  expect(converted.images).toHaveLength(law.imageCount);
  expect(new Set(converted.images.map((image: {bufferView:number}) => image.bufferView)).size).toBe(1);
  expect(converted.textures.map((texture: {source:number}) => texture.source)).toEqual(doc.textures.map((texture: {source:number}) => texture.source));
  expect(converted.meshes[0].primitives.map((primitive: {material:number}) => primitive.material)).toEqual(doc.meshes[0].primitives.map((primitive: {material:number}) => primitive.material));
  expect((await validator.validateBytes(bytes, { maxIssues: 20 })).issues.numErrors).toBe(0);
  const self = Object.getOwnPropertyDescriptor(globalThis, "self");
  Object.defineProperty(globalThis, "self", { value: globalThis, configurable: true });
  try {
    const loader = new GLTFLoader();
    loader.register(parser => { (parser as unknown as { textureLoader: unknown }).textureLoader = { load: (_url: string, done: (texture: Texture) => void) => done(new Texture()) }; return { name: "test-texture" }; });
    const scene = await loader.parseAsync(bytes.buffer, "");
    let meshes = 0;
    scene.scene.traverse(object => { if ((object as {isMesh?:boolean}).isMesh) meshes++; });
    expect(meshes).toBe(law.imageCount);
  } finally {
    if (self) Object.defineProperty(globalThis, "self", self); else Reflect.deleteProperty(globalThis, "self");
  }
  expect(await Promise.all(files.map(file => file.arrayBuffer()))).toEqual(before);
});

test("a repeated URI with conflicting declared texture media is refused", async () => {
  const { files, limit } = selected(true);
  const result = await modelSelectionV1(files, 0, limit, controller());
  expect("refusal" in result[0]! && result[0].refusal.startsWith("semio-refused:malformed")).toBe(true);
});

test("distinct selected URIs remain distinct even when their bytes match", async () => {
  const { doc, files } = selected();
  doc.images[1].uri = "other.png";
  const changed = [new File([JSON.stringify(doc)], "model.gltf"), files[1]!, files[2]!, new File([await files[2]!.arrayBuffer()], "other.png")];
  const limit = changed.reduce((total, file) => total + file.size, 0) + law.headroomBytes;
  const result = await modelSelectionV1(changed, 0, limit, controller());
  expect("file" in result[0]!).toBe(true);
  if (!("file" in result[0]!)) throw new Error("selection refused");
  const converted = glbDocument(new Uint8Array(await result[0].file.arrayBuffer()));
  expect(converted.images[0].bufferView).not.toBe(converted.images[1].bufferView);
  expect(converted.images[2].bufferView).toBe(converted.images[0].bufferView);
});

test("repeated embedded image URIs also share their output bytes", async () => {
  const { doc, files } = selected();
  const data = Buffer.from(await files[2]!.arrayBuffer()).toString("base64");
  for (const image of doc.images) image.uri = `data:image/png;base64,${data}`;
  const changed = [new File([JSON.stringify(doc)], "model.gltf"), files[1]!];
  const limit = changed.reduce((total, file) => total + file.size, 0) + law.headroomBytes;
  const result = await modelSelectionV1(changed, 0, limit, controller());
  expect("file" in result[0]!).toBe(true);
  if (!("file" in result[0]!)) throw new Error("selection refused");
  const bytes = new Uint8Array(await result[0].file.arrayBuffer());
  const converted = glbDocument(bytes);
  expect(new Set(converted.images.map((image: {bufferView:number}) => image.bufferView)).size).toBe(1);
  expect((await validator.validateBytes(bytes, { maxIssues: 20 })).issues.numErrors).toBe(0);
});
