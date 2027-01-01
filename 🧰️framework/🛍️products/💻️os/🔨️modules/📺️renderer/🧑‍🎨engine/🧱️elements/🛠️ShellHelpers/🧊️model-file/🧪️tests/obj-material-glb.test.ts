import { expect, test } from "bun:test";
import validator from "gltf-validator";
import { NodeIO } from "@gltf-transform/core";
import { resolveObjMaterialsV1 } from "../🔄️conversion/🖌️obj-materials.ts";
import { createHash } from "node:crypto";
import type { AppDefinition } from "@semio-tech/framework";
import { modelFilesV1, modelFileSetPickerV1, modelSelectionV1, normalizedOriginalModelV1 } from "../🟦️.ts";
import { writeGlbBlob } from "../../../../../../../../../🔨️modules/🧊️3d/🗿️model/glb-blob.ts";
import { Color, SRGBColorSpace, type MeshPhongMaterial } from "three";
import { MTLLoader } from "three/examples/jsm/loaders/MTLLoader.js";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { modelPreparedObjSetStepsV1 } from "../🔄️conversion/🟦️.ts";
import fixture from "./🧫️fixtures/obj-companions.cases.json";
import mixed from "./🧫️fixtures/obj-selection-mixed.json";
import colors from "./🧫️fixtures/obj-vertex-colors.json";
import cancellations from "./🧫️fixtures/obj-texture-cancellation.json";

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

test("OBJ clamp maps each material to the correct GLB sampler and keeps every authored source byte", async () => {
  const sample = oracle.clamp, text = new TextEncoder();
  const selected = [{ name: "models/scene.obj", bytes: text.encode(sample.obj) }, { name: "models/surface.mtl", bytes: text.encode(sample.mtl) }, { name: "models/textures/checker.png", bytes: Uint8Array.from(Buffer.from(oracle.textureBase64, "base64")) }];
  const resolve = resolveObjMaterialsV1(selected, 8192); let item = resolve.next(); while (!item.done) item = resolve.next();
  const sources = selected.map(({name,bytes}, index) => ({ path: name, bytes, sha256: createHash("sha256").update(bytes).digest("hex"), ...(index === 0 ? { role: "obj" as const } : index === 1 ? { role: "mtl" as const } : { role: "texture" as const, mediaType: "image/png" as const }) }));
  const steps = modelPreparedObjSetStepsV1(item.value, 8192, sources); let converted = steps.next(); while (!converted.done) converted = steps.next(); const bytes = converted.value;
  const model = await new NodeIO().readBinary(bytes);
  for (const [name, wrap] of Object.entries(sample.wraps)) {
    const texture = model.getRoot().listMaterials().find(material => material.getName() === name)?.getBaseColorTextureInfo();
    expect(texture?.getWrapS()).toBe(wrap); expect(texture?.getWrapT()).toBe(wrap);
  }
  expect((await validator.validateBytes(bytes, { maxIssues: 20 })).issues.numErrors).toBe(0);
  const header = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength), end = 20 + header.getUint32(12, true);
  const doc = JSON.parse(new TextDecoder().decode(bytes.subarray(20, end))), binary = end + 8;
  expect(doc.images).toHaveLength(1); expect(doc.textures).toHaveLength(2); expect(doc.samplers).toEqual([{ wrapS: 33071, wrapT: 33071 }]);
  for (const source of sources) { const entry = doc.extensions.SEMIO_obj_source.files.find((row: { path: string }) => row.path === source.path); const view = doc.bufferViews[entry.bufferView]; expect(bytes.subarray(binary + (view.byteOffset ?? 0), binary + (view.byteOffset ?? 0) + view.byteLength)).toEqual(source.bytes); }
});

test("OBJ companion graph stays at its primary position among independent models", async () => {
  const png = Uint8Array.from(Buffer.from(oracle.textureBase64, "base64"));
  const fixed = encode(fixtureModel());
  const files = new Map<string, File>([["models/scene.obj", new File([oracle.obj], "models/scene.obj")], ["models/surface.mtl", new File([oracle.mtl], "models/surface.mtl")], ["models/textures/checker.png", new File([png], "models/textures/checker.png")], ["mesh.stl", new File([mixed.stl], "mesh.stl")], ["shape.ply", new File([mixed.ply], "shape.ply")], ["fixed.glb", new File([fixed], "fixed.glb")], ["second.obj", new File([oracle.obj], "second.obj")], ["other.gltf", new File(["{}"], "other.gltf")]]);
  for (const [index, order] of mixed.orders.entries()) {
    const progress: number[]=[]; const previews: File[]=[]; const selected=order.map(name=>files.get(name)!);
    const result=await modelSelectionV1(selected, 0, 32768, {signal:new AbortController().signal, progress:(done,total)=>progress.push(done/total),preview:file=>previews.push(file)}, {obj:true,gltf:true});
    expect(result.map(row=>row.name)).toEqual(mixed.expected[index]); expect(result.every(row=>"file" in row)).toBe(true); expect(progress.at(-1)).toBe(1); expect(progress.every((n,i)=>i===0||n>=progress[i-1]!)).toBe(true); expect(previews).toHaveLength(result.length);
    if (index === 0) {
      const sizes=result.map(row=>"file" in row ? row.file.size : 0), cap=Math.max(selected.reduce((n,file)=>n+file.size,0),...sizes)+16;
      expect(sizes.reduce((a,b)=>a+b,0)).toBeGreaterThan(cap);
      expect(await modelSelectionV1(selected,0,cap,{signal:new AbortController().signal,progress(){}},{obj:true,gltf:true})).toEqual([{name:selected[0]!.name,refusal:"semio-refused:too-large"}]);
    }
    for (const row of result) { if (!("file" in row)) throw Error(row.refusal); const glb = new Uint8Array(await row.file.arrayBuffer()); expect((await validator.validateBytes(glb,{maxIssues:20})).issues.numErrors).toBe(0); if(row.name==="fixed.glb") expect(glb).toEqual(fixed); if(row.name==="models/scene.obj") { const end=20+new DataView(glb.buffer).getUint32(12,true),doc=JSON.parse(new TextDecoder().decode(glb.subarray(20,end))); for(const entry of doc.extensions.SEMIO_obj_source.files){const original=files.get(entry.path)!;const view=doc.bufferViews[entry.bufferView];expect(glb.subarray(end+8+view.byteOffset,end+8+view.byteOffset+view.byteLength)).toEqual(new Uint8Array(await original.arrayBuffer()));} } }
  }
  for (const names of mixed.ambiguous) { const previews:File[]=[]; const result=await modelSelectionV1(names.map(name=>files.get(name)!),0,32768,{signal:new AbortController().signal,progress(){},preview:file=>previews.push(file)},{obj:true,gltf:true}); expect(result).toHaveLength(1);expect(result[0]).toHaveProperty("refusal","semio-refused:malformed");expect(previews).toHaveLength(0); }
  const missing=await modelSelectionV1([files.get("fixed.glb")!,files.get("models/scene.obj")!,files.get("models/surface.mtl")!],0,32768,{signal:new AbortController().signal,progress(){}},{obj:true,gltf:true});
  expect(missing.map(row=>row.name)).toEqual(["fixed.glb","models/scene.obj"]);expect(missing[0]).toHaveProperty("file");expect(missing[1]).toHaveProperty("refusal","semio-refused:external:models/textures/checker.png");
  const abort=new AbortController(), previews:File[]=[];
  await expect(modelSelectionV1(mixed.orders[0]!.map(name=>files.get(name)!),0,32768,{signal:abort.signal,progress(){abort.abort()},preview:file=>previews.push(file)},{obj:true,gltf:true})).rejects.toHaveProperty("name","AbortError");
  expect(previews).toHaveLength(0);
});

test("a glTF-only binary companion remains unambiguous beside a standalone OBJ", async () => {
  const sample=await Bun.file(new URL("../../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📥️import/🧪️tests/file-set.json",import.meta.url)).json();
  const resource=new File([Uint8Array.from(sample.resources[0].bytes)],sample.resources[0].path), obj=new File(["v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n"],"simple.obj"), gltf=new File([JSON.stringify(sample.document)],"triangle.gltf");
  const result=await modelSelectionV1([resource,obj,gltf],0,32768,{signal:new AbortController().signal,progress(){}},{obj:true,gltf:true});expect(result.map(row=>row.name)).toEqual(["simple.obj","triangle.gltf"]);
  for(const row of result){if(!("file" in row))throw Error(row.refusal);expect((await validator.validateBytes(new Uint8Array(await row.file.arrayBuffer()),{maxIssues:20})).issues.numErrors).toBe(0)}
});

test("directory-picked OBJ companions resolve relative paths and retain original source bytes", async () => {
  const sample=mixed.directory, payloads=[new TextEncoder().encode(oracle.obj),new TextEncoder().encode(oracle.mtl),Uint8Array.from(Buffer.from(oracle.textureBase64,"base64"))];
  const files=sample.files.map((entry,i)=>Object.defineProperty(new File([payloads[i]!],entry.name),"webkitRelativePath",{value:entry.path}));
  const result=await modelSelectionV1([files[2]!,files[0]!,files[1]!],0,8192,{signal:new AbortController().signal,progress(){}},{obj:true,gltf:true});expect(result).toHaveLength(1);const output=result[0]!;if(!("file" in output))throw Error(output.refusal);expect(output.name).toBe(sample.outputName);
  const bytes=new Uint8Array(await output.file.arrayBuffer());expect((await validator.validateBytes(bytes,{maxIssues:20})).issues.numErrors).toBe(0);const end=20+new DataView(bytes.buffer).getUint32(12,true),doc=JSON.parse(new TextDecoder().decode(bytes.subarray(20,end))),records=doc.extensions.SEMIO_obj_source.files;
  expect(records.map((row:{path:string})=>row.path)).toEqual(sample.files.map(row=>row.path));for(const [i,row] of records.entries()){const view=doc.bufferViews[row.bufferView];expect(bytes.subarray(end+8+view.byteOffset,end+8+view.byteOffset+view.byteLength)).toEqual(payloads[i]);expect(row.sha256).toBe(createHash("sha256").update(payloads[i]!).digest("hex"))}
});

test("OBJ vertex colors reach linear GLB attributes without changing original bytes", async () => {
  const convert=async(source:string)=>modelSelectionV1([new File([source],"models/scene.obj"),new File([oracle.mtl],"models/surface.mtl"),new File([Uint8Array.from(Buffer.from(oracle.textureBase64,"base64"))],"models/textures/checker.png")],0,8192,{signal:new AbortController().signal,progress(){}},{obj:true,gltf:true});
  const [picked]=await convert(colors.colored);if(!picked||!("file" in picked))throw Error("colored OBJ refused");const bytes=new Uint8Array(await picked.file.arrayBuffer());expect((await validator.validateBytes(bytes,{maxIssues:20})).issues.numErrors).toBe(0);
  const model=await new NodeIO().readBinary(bytes);const primitives=model.getRoot().listMeshes()[0]!.listPrimitives();const actual=primitives.flatMap(primitive=>Array.from(primitive.getAttribute("COLOR_0")?.getArray()??[]));const independent=new OBJLoader().parse(colors.colored).children[0] as unknown as {geometry:{attributes:{color:{array:ArrayLike<number>}}}};const expected=Array.from(independent.geometry.attributes.color.array);expect(actual).toHaveLength(expected.length);actual.forEach((value,i)=>expect(value).toBeCloseTo(expected[i]!,6));
  const end=20+new DataView(bytes.buffer).getUint32(12,true),doc=JSON.parse(new TextDecoder().decode(bytes.subarray(20,end))),row=doc.extensions.SEMIO_obj_source.files.find((entry:{role:string})=>entry.role==="obj"),view=doc.bufferViews[row.bufferView];expect(new TextDecoder().decode(bytes.subarray(end+8+view.byteOffset,end+8+view.byteOffset+view.byteLength))).toBe(colors.colored);
  const [comment]=await convert(colors.inlineComment);if(!comment||!("file" in comment))throw Error("inline comment refused");const commentModel=await new NodeIO().readBinary(new Uint8Array(await comment.file.arrayBuffer()));const commentColors=commentModel.getRoot().listMeshes()[0]!.listPrimitives().flatMap(primitive=>Array.from(primitive.getAttribute("COLOR_0")?.getArray()??[]));expect(commentColors).toEqual(actual);const commentOracle=new OBJLoader().parse(colors.inlineComment).children[0] as unknown as {geometry:{attributes:{color:{array:ArrayLike<number>}}}};Array.from(commentOracle.geometry.attributes.color.array).forEach((value,i)=>expect(commentColors[i]).toBeCloseTo(value,6));
  const [part]=await convert(colors.partial);if(!part||!("file" in part))throw Error("partially colored OBJ refused");const partial=await new NodeIO().readBinary(new Uint8Array(await part.file.arrayBuffer())), first=Array.from(partial.getRoot().listMeshes()[0]!.listPrimitives()[0]!.getAttribute("COLOR_0")!.getArray()!);expect(first.slice(3,6)).toEqual([1,1,1]);
  const [leading]=await convert(colors.leadingMissing);if(!leading||!("file" in leading))throw Error("leading uncolored vertex refused");const leadingModel=await new NodeIO().readBinary(new Uint8Array(await leading.file.arrayBuffer()));expect(Array.from(leadingModel.getRoot().listMeshes()[0]!.listPrimitives()[0]!.getAttribute("COLOR_0")!.getArray()!).slice(0,3)).toEqual([1,1,1]);
  for(const source of [colors.uncolored,colors.weighted]){const [plain]=await convert(source);if(!plain||!("file" in plain))throw Error("ordinary OBJ refused");const uncolored=await new NodeIO().readBinary(new Uint8Array(await plain.file.arrayBuffer()));expect(uncolored.getRoot().listMeshes()[0]!.listPrimitives()[0]!.getAttribute("COLOR_0")).toBeNull();}
  for(const source of colors.invalids)expect(await convert(source)).toMatchObject([{refusal:expect.stringMatching(/^semio-refused:malformed/u)}]);
});


for (const row of cancellations) test("cancels picker import before " + row.name, async () => {
  const properties = [
    { owner: globalThis, key: "createImageBitmap" },
    { owner: globalThis, key: "Image" },
    { owner: URL, key: "revokeObjectURL" },
  ].map(property => ({ ...property, descriptor: Object.getOwnPropertyDescriptor(property.owner, property.key) }));
  const started = Promise.withResolvers<void>();
  const decoded = Promise.withResolvers<ImageBitmap | undefined>();
  const cancellation = new AbortController();
  const previews: File[] = [];
  let closed = 0, revoked = 0;
  Object.defineProperty(globalThis, "createImageBitmap", { configurable: true, value: row.decoder === "bitmap" ? () => {
    started.resolve();
    return decoded.promise;
  } : undefined });
  if (row.decoder === "element") {
    const revokeObjectURL = URL.revokeObjectURL.bind(URL);
    Object.defineProperty(URL, "revokeObjectURL", { configurable: true, value: (url: string) => {
      revoked += 1;
      revokeObjectURL(url);
    } });
    Object.defineProperty(globalThis, "Image", { configurable: true, value: class {
      src = "";
      decode() {
        started.resolve();
        return decoded.promise;
      }
    } });
  }
  const files = [
    new File([oracle.obj], "models/scene.obj"),
    new File([oracle.mtl], "models/surface.mtl"),
    new File([Uint8Array.from(Buffer.from(oracle.textureBase64, "base64"))], "models/textures/checker.png"),
  ];
  const pending = modelSelectionV1(files, 256, 8192, {
    signal: cancellation.signal, progress() {}, preview: file => previews.push(file),
  }, { obj: true, gltf: true });
  const outcome = pending.then(() => "published", error => error);
  const reason = new DOMException("Texture import cancelled", "AbortError");
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    expect(await Promise.race([started.promise.then(() => true), outcome.then(() => false)])).toBe(true);
    cancellation.abort(reason);
    const timeout = new Promise(resolve => { timer = setTimeout(() => resolve("still waiting on the decoder"), 100); });
    expect(await Promise.race([outcome, timeout])).toBe(reason);
    expect(previews).toEqual([]);
  } finally {
    clearTimeout(timer);
    if (row.late === "reject") decoded.reject(new Error("late decoder rejection"));
    else decoded.resolve(row.decoder === "bitmap" ? { close() { closed += 1; } } as ImageBitmap : undefined);
    await outcome;
    for (const { owner, key, descriptor } of properties) {
      if (descriptor) Object.defineProperty(owner, key, descriptor);
      else Reflect.deleteProperty(owner, key);
    }
  }
  expect(closed).toBe(row.closed);
  expect(revoked).toBe(row.revoked);
  expect(previews).toEqual([]);
});
