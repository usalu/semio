import { expect, test } from "bun:test";
import validator from "gltf-validator";
import { createHash } from "node:crypto";
import type { AppDefinition } from "@semio-tech/framework";
import { modelFilesV1, modelFileSetPickerV1, modelSelectionV1, normalizedOriginalModelV1 } from "../🟦️.ts";
import { writeGlbBlob } from "../../../../../../../../../🔨️modules/🧊️3d/🗿️model/glb-blob.ts";
import { Color, SRGBColorSpace, type MeshPhongMaterial } from "three";
import { MTLLoader } from "three/examples/jsm/loaders/MTLLoader.js";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { modelPreparedObjSetStepsV1 } from "../🔄️conversion/🟦️.ts";
import fixture from "./🧫️fixtures/obj-companions.cases.json";

const { oracle } = fixture;

function fixtureModel(source = oracle.obj) {
  const materials = new Map(oracle.expected.materials.map(({ name, rgb, alpha, texture }) => [name, {
    baseColor: [rgb[0]!, rgb[1]!, rgb[2]!, alpha] as const,
    ...(texture ? { image: { path: texture, bytes: Uint8Array.from(Buffer.from(oracle.textureBase64, "base64")), mediaType: "image/png" as const } } : {}),
  }]));
  return { primary: new TextEncoder().encode(source), materials };
}

function encode(model: ReturnType<typeof fixtureModel>, maximumBytes = 8192): Uint8Array<ArrayBuffer> {
  const steps = modelPreparedObjSetStepsV1(model, maximumBytes);
  let result = steps.next();
  while (!result.done) result = steps.next();
  return result.value;
}

test("prepared OBJ materials become embedded glTF materials and UVs", async () => {
  const bytes = encode(fixtureModel());
  const reader = new DataView(bytes.buffer);
  const jsonEnd = 20 + reader.getUint32(12, true);
  const document = JSON.parse(new TextDecoder().decode(bytes.subarray(20, jsonEnd)));
  const binary = jsonEnd + 8;
  const image = document.images[document.textures[0].source];
  const imageView = document.bufferViews[image.bufferView];
  expect(image.mimeType).toBe("image/png");
  expect(bytes.subarray(binary + imageView.byteOffset, binary + imageView.byteOffset + imageView.byteLength))
    .toEqual(Uint8Array.from(Buffer.from(oracle.textureBase64, "base64")));

  const mesh = new OBJLoader().parse(oracle.obj).children[0] as unknown as { geometry: { groups: readonly unknown[] } };
  expect(document.meshes[0].primitives.length).toBe(mesh.geometry.groups.length);
  for (const [index, reference] of oracle.expected.materials.entries()) {
    const primitive = document.meshes[0].primitives[index];
    const material = document.materials[primitive.material];
    const tint = new Color().setRGB(reference.rgb[0]!, reference.rgb[1]!, reference.rgb[2]!, SRGBColorSpace);
    expect(material.name).toBe(reference.name);
    [...tint.toArray(), reference.alpha].forEach((value, pos) => expect(material.pbrMetallicRoughness.baseColorFactor[pos]).toBeCloseTo(value, 6));
    expect(material.alphaMode).toBe(reference.texture || reference.alpha < 1 ? "BLEND" : undefined);
    const uv = document.accessors[primitive.attributes.TEXCOORD_0];
    const uvView = document.bufferViews[uv.bufferView];
    const actual = Array.from({ length: uv.count * 2 }, (_, pos) => reader.getFloat32(binary + uvView.byteOffset + pos * 4, true));
    const input = oracle.expected.uv.slice(index * 6, index * 6 + 6);
    expect(actual).toEqual(reference.texture ? input.map((value, pos) => pos % 2 ? 1 - value : value) : input);
  }
  expect((await validator.validateBytes(bytes, { maxIssues: 20 })).issues.numErrors).toBe(0);
});

test("prepared OBJ rejects an unknown material, missing texture coordinates and an oversized result", () => {
  expect(() => encode(fixtureModel(oracle.obj.replace("usemtl painted", "usemtl unknown")))).toThrow("model.malformed");
  expect(() => encode(fixtureModel(oracle.obj.replace("f 1/1", "f 1")))).toThrow("model.malformed");
  expect(() => encode(fixtureModel(), 128)).toThrow("model.too-large");
});

test("explicit OBJ picker selection retains the original graph and reuses the normalized file for preview", async () => {
  const request = { accept: ".obj,.gltf", readAs: "dataUrl", multiple: false, maxFileBytes: 8192, referenceAbove: 256 };
  const declared = (marker: string) => ({ commands: [{ id: "importMesh", args: [{ id: marker, presentation: { kind: "hidden" } }] }] }) as unknown as AppDefinition;
  expect(modelFileSetPickerV1(declared("fileObjSetAsGlb"), "importMesh", request)).toEqual({ accept: ".obj,.gltf,.mtl,.png,.jpg,.jpeg", multiple: true });
  expect(modelFileSetPickerV1(declared("fileModelSetAsGlb"), "importMesh", request)).toEqual({ accept: ".obj,.gltf,.bin,.png,.jpg,.jpeg", multiple: true });
  expect(modelFileSetPickerV1(undefined, "importMesh", request)).toEqual({ accept: ".obj,.gltf", multiple: false });

  const files = [new File([oracle.obj], "models/scene.obj"), new File([oracle.mtl], "models/surface.mtl"), new File([Uint8Array.from(Buffer.from(oracle.textureBase64, "base64"))], "models/textures/checker.png")];
  const previews: File[] = [], progress: number[] = [];
  const control = { signal: new AbortController().signal, progress: (done: number, total: number) => void progress.push(done / total), preview: (file: File) => void previews.push(file) };
  const results = await modelSelectionV1(files, 256, 8192, control, { obj: true, gltf: true });
  expect(results).toHaveLength(1);
  const result = results[0]!;
  if (!("file" in result)) throw new Error(result.refusal);
  expect(previews).toEqual([result.file]);
  expect(progress.at(-1)).toBe(1);
  expect(progress.every((n, i) => i === 0 || n >= progress[i - 1]!)).toBe(true);
  const glb = new Uint8Array(await result.file.arrayBuffer());
  const jsonEnd = 20 + new DataView(glb.buffer).getUint32(12, true);
  const document = JSON.parse(new TextDecoder().decode(glb.subarray(20, jsonEnd)));
  const source = document.extensions.SEMIO_obj_source;
  expect(source.version).toBe(1);
  expect(source.files.map((record: { path: string }) => record.path)).toEqual(files.map(input => input.name));
  expect(source.files.map((record: { role: string }) => record.role)).toEqual(["obj", "mtl", "texture"]);
  for (const [i, record] of source.files.entries()) {
    const original = new Uint8Array(await files[i]!.arrayBuffer());
    const view = document.bufferViews[record.bufferView];
    const start = jsonEnd + 8 + view.byteOffset;
    expect(record.byteLength).toBe(original.byteLength);
    expect(record.sha256).toBe(createHash("sha256").update(original).digest("hex"));
    expect(glb.subarray(start, start + view.byteLength)).toEqual(original);
  }
  expect(source.files[2].bufferView).toBe(document.images[0].bufferView);
  const rechecked = await normalizedOriginalModelV1(result.file, 8192, { signal: control.signal, progress() {} });
  expect(new Uint8Array(await rechecked.arrayBuffer())).toEqual(glb);
  const [shuffled] = await modelSelectionV1([files[2]!, files[0]!, files[1]!], 256, 8192, { signal: control.signal, progress() {} }, { obj: true, gltf: true });
  if (!shuffled || !("file" in shuffled)) throw new Error("A different chooser order refused the same OBJ graph");
  expect(new Uint8Array(await shuffled.file.arrayBuffer())).toEqual(glb);
  const tampered = structuredClone(document);
  const duplicate = tampered.extensions.SEMIO_obj_source.files;
  duplicate[1].byteLength = duplicate[0].byteLength;
  duplicate[1].bufferView = duplicate[0].bufferView;
  const forgedFile = new File([writeGlbBlob(tampered, [glb.subarray(jsonEnd + 8)])], "invalid.glb");
  await expect(normalizedOriginalModelV1(forgedFile, 8192, { signal: control.signal, progress() {} })).rejects.toHaveProperty("fault", "malformed");
  expect(await modelFilesV1([forgedFile], 8192, 8192, { signal: control.signal, progress() {} }))
    .toMatchObject([{ refusal: expect.stringMatching(/^semio-refused:malformed/u) }]);

  expect((await validator.validateBytes(glb, { maxIssues: 20 })).issues.numErrors).toBe(0);
  const before = previews.length;
  const missing = await modelSelectionV1(files.slice(0, 2), 256, 8192, control, { obj: true, gltf: true });
  expect(missing).toMatchObject([{ refusal: "semio-refused:external:models/textures/checker.png" }]);
  expect(previews.length).toBe(before);
  const texturePath = files[2]!.name;
  const png = Uint8Array.from(Buffer.from(oracle.textureBase64, "base64"));
  const broken = await modelSelectionV1([...files.slice(0, 2), new File([png.subarray(0, 8)], texturePath)], 256, 8192, control, { obj: true, gltf: true });
  expect(broken).toMatchObject([{ refusal: expect.stringMatching(/^semio-refused:malformed/u) }]);
  new DataView(png.buffer).setUint32(16, 16_385, false);
  const huge = await modelSelectionV1([...files.slice(0, 2), new File([png], texturePath)], 256, 8192, control, { obj: true, gltf: true });
  expect(huge).toMatchObject([{ refusal: "semio-refused:too-large" }]);
  expect(previews.length).toBe(before);
});

test("common OBJ material metadata keeps exact source bytes and renders emissive color", async () => {
  const phong = oracle.phong;
  const statements = phong.statements.join("\n");
  const sourceMtl = oracle.mtl.replace("newmtl painted\n", "newmtl painted\n" + statements + "\n");
  const texture = Uint8Array.from(Buffer.from(oracle.textureBase64, "base64"));
  const files = [new File([oracle.obj], "models/scene.obj"), new File([sourceMtl], "models/surface.mtl"),
    new File([texture], "models/textures/checker.png")];
  const [picked] = await modelSelectionV1(files, 256, 8192, { signal: new AbortController().signal, progress() {} }, { obj: true, gltf: true });
  if (!picked || !("file" in picked)) throw new Error("Common numeric MTL fields refused the model");
  const glb = Buffer.from(await picked.file.arrayBuffer());
  const jsonEnd = 20 + glb.readUInt32LE(12);
  const document = JSON.parse(glb.toString("utf8", 20, jsonEnd));
  const rendered = document.materials.find((row: { name: string }) => row.name === "painted");
  const independent = new MTLLoader().parse("newmtl painted\n" + statements, "").create("painted") as MeshPhongMaterial;
  expect(independent.shininess).toBe(phong.shininess);
  independent.emissive.toArray().forEach((value, index) => expect(rendered.emissiveFactor[index]).toBeCloseTo(value, 6));
  const row = document.extensions.SEMIO_obj_source.files.find((record: { role: string }) => record.role === "mtl");
  const view = document.bufferViews[row.bufferView];
  const beginning = jsonEnd + 8 + view.byteOffset;
  expect(glb.subarray(beginning, beginning + view.byteLength).toString("utf8")).toBe(sourceMtl);
  expect((await validator.validateBytes(glb, { maxIssues: 20 })).issues.numErrors).toBe(0);
});
