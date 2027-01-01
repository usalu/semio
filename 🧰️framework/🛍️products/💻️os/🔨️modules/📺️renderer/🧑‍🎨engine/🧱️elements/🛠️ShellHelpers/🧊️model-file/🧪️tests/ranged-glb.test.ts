import { expect, test } from "bun:test";
import validator from "gltf-validator";
import { Box3 } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { composeOriginalBrepGlbV1, modelFilesV1, normalizedOriginalModelV1, validatePickedModelsV1, verifyModelGlbPreviewV1 } from "../🟦️.ts";
import fixture from "./ranged-glb.json";
import embedded from "./embedded-textures.json";
import extents from "./gltf-buffer-extent.json";
import texture from "../../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📥️import/🧪️tests/file-set-texture.json";
import { PNG } from "pngjs";
import { writeGlbBlob } from "../../../../../../../../../🔨️modules/🧊️3d/🗿️model/glb-blob.ts";

class ObservedFile extends File {
  readonly ranges: [number, number][] = [];
  override slice(start = 0, end = this.size, contentType?: string): Blob {
    const blob = super.slice(start, end, contentType);
    const read = blob.arrayBuffer.bind(blob);
    blob.arrayBuffer = () => {
      this.ranges.push([start, end]);
      return read();
    };
    return blob;
  }
}

function attachedGlb(packLength = fixture.sourcePackBytes, includeSource = true) {
  const { binaryBytes, sourcePackBytes } = fixture;
  const encoder = new TextEncoder();
  const id = encoder.encode(fixture.sourceId);
  const sourceBytes = 13 + id.length + sourcePackBytes;
  const sourceOffset = Math.floor((binaryBytes - sourceBytes) / 4) * 4;
  const document = {
    asset: { version: "2.0" },
    ...(includeSource ? { extensionsUsed: ["SEMIO_brep"], extensions: { SEMIO_brep: { bufferView: 1 } } } : {}),
    buffers: [{ byteLength: binaryBytes }],
    bufferViews: [{ buffer: 0, byteLength: 36, target: 34962 }, ...(includeSource ? [{ buffer: 0, byteOffset: sourceOffset, byteLength: sourceBytes }] : [])],
    accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3", min: [0, 0, 0], max: [1, 1, 0] }],
    meshes: [{ primitives: [{ attributes: { POSITION: 0 } }] }],
    nodes: [{ mesh: 0 }],
    scenes: [{ nodes: [0] }],
    scene: 0,
  };
  const json = encoder.encode(JSON.stringify(document));
  const jsonBytes = Math.ceil(json.length / 4) * 4, binaryStart = 28 + jsonBytes;
  const bytes = new Uint8Array(binaryStart + binaryBytes);
  const view = new DataView(bytes.buffer);
  bytes.set(encoder.encode("glTF"), 0);
  view.setUint32(4, 2, true);
  view.setUint32(8, bytes.length, true);
  view.setUint32(12, jsonBytes, true);
  bytes.set(encoder.encode("JSON"), 16);
  bytes.fill(32, 20, 20 + jsonBytes);
  bytes.set(json, 20);
  view.setUint32(20 + jsonBytes, binaryBytes, true);
  bytes.set([0x42, 0x49, 0x4e, 0], 24 + jsonBytes);
  for (const [index, position] of fixture.positions.entries()) view.setFloat32(binaryStart + index * 4, position, true);
  const at = binaryStart + sourceOffset;
  bytes.set(encoder.encode("SBRP"), at);
  bytes.set([1, 1, 1], at + 4);
  view.setUint16(at + 7, id.length, true);
  view.setUint32(at + 9, packLength, true);
  bytes.set(id, at + 13);
  bytes.fill(17, at + 13 + id.length, at + sourceBytes);
  return { bytes, sourceOffset: at };
}

const progress = () => {};

test("normalizes exact retained GLB bytes by reading only metadata and the far BRep header", async () => {
  const { bytes, sourceOffset } = attachedGlb();
  const source = new ObservedFile([bytes], "block.glb");
  const normalized = await normalizedOriginalModelV1(source, source.size, { signal: new AbortController().signal, progress });
  expect(normalized.type).toBe("model/gltf-binary");
  expect(normalized.size).toBe(source.size);
  expect(source.ranges.some(([start]) => start === sourceOffset)).toBe(true);
  expect(Math.max(...source.ranges.map(([start, end]) => end - start))).toBeLessThanOrEqual(fixture.largestRead);
  expect(source.ranges.reduce((total, [start, end]) => total + end - start, 0)).toBeLessThan(3 * fixture.largestRead);
  expect(new Uint8Array(await normalized.arrayBuffer())).toEqual(bytes);
  const report = await validator.validateBytes(bytes, { maxIssues: 20 });
  expect(report.issues.numErrors).toBe(0);
});

test("rejects a malformed far BRep claim without reading the GLB geometry", async () => {
  const { bytes, sourceOffset } = attachedGlb(fixture.sourcePackBytes - 1);
  const source = new ObservedFile([bytes], "block.glb");
  await expect(normalizedOriginalModelV1(source, source.size, { signal: new AbortController().signal, progress })).rejects.toMatchObject({ fault: "malformed" });
  expect(source.ranges.some(([start]) => start === sourceOffset)).toBe(true);
  expect(Math.max(...source.ranges.map(([start, end]) => end - start))).toBeLessThanOrEqual(fixture.largestRead);
});

test("cancellation prevents further GLB range reads", async () => {
  const { bytes } = attachedGlb();
  const source = new ObservedFile([bytes], "block.glb");
  const owner = new AbortController();
  const reason = new Error("cancel selected model");
  await expect(normalizedOriginalModelV1(source, source.size, {
    signal: owner.signal,
    progress: completed => { if (completed > 0) owner.abort(reason); },
  })).rejects.toBe(reason);
  expect(source.ranges.length).toBeLessThan(5);
});

test("composes one retained GLB from the checked preview and unchanged large original", async () => {
  const { bytes, sourceOffset } = attachedGlb();
  const original = bytes.subarray(sourceOffset, sourceOffset + 13 + new TextEncoder().encode(fixture.sourceId).length + fixture.sourcePackBytes);
  const previewBytes = attachedGlb(fixture.sourcePackBytes, false).bytes;
  const preview = new ObservedFile([previewBytes], "preview.glb");
  const source = new ObservedFile([original], "original.sbrep");
  const result = await composeOriginalBrepGlbV1(preview, source, preview.size + source.size + 4096, {
    signal: new AbortController().signal, progress,
  });
  const retained = new Uint8Array(await result.arrayBuffer());
  const view = new DataView(retained.buffer);
  const offset = 28 + view.getUint32(12, true);
  const document = JSON.parse(new TextDecoder().decode(retained.subarray(20, offset - 8)));
  const attachment = document.bufferViews[document.extensions.SEMIO_brep.bufferView];
  const previewOffset = 28 + new DataView(previewBytes.buffer).getUint32(12, true);
  expect(retained.subarray(offset, offset + fixture.binaryBytes)).toEqual(previewBytes.subarray(previewOffset));
  expect(attachment.byteOffset).toBe(fixture.binaryBytes);
  expect(retained.subarray(offset + attachment.byteOffset, offset + attachment.byteOffset + attachment.byteLength)).toEqual(original);
  expect(source.ranges).toEqual([[0, 1037]]);
  expect(preview.ranges.reduce((total, [start, end]) => total + end - start, 0)).toBeLessThan(2048);
  expect((await validator.validateBytes(retained, { maxIssues: 20 })).issues.numErrors).toBe(0);
});

test("refuses a second original or a corrupt source before writing a retained GLB", async () => {
  const { bytes, sourceOffset } = attachedGlb();
  const source = new File([bytes.subarray(sourceOffset, sourceOffset + 13 + new TextEncoder().encode(fixture.sourceId).length + fixture.sourcePackBytes)], "original.sbrep");
  const control = { signal: new AbortController().signal, progress };
  await expect(composeOriginalBrepGlbV1(new File([bytes], "already.glb"), source, bytes.length * 2, control)).rejects.toMatchObject({ fault: "malformed" });
  const malformed = new File([source.slice(0, -1)], "truncated.sbrep");
  const preview = new File([attachedGlb(fixture.sourcePackBytes, false).bytes], "preview.glb");
  await expect(composeOriginalBrepGlbV1(preview, malformed, bytes.length * 2, control)).rejects.toMatchObject({ fault: "malformed" });
  await expect(composeOriginalBrepGlbV1(preview, source, preview.size + source.size, control)).rejects.toMatchObject({ fault: "too-large" });
});

test("a BRep-bearing import previews its geometry without copying the analytic carrier", async () => {
  const { bytes, sourceOffset } = attachedGlb();
  const source = new ObservedFile([bytes], "block.glb");
  const previews: File[] = [];
  const files = await modelFilesV1([source], 0, source.size, {
    signal: new AbortController().signal, progress, preview: file => void previews.push(file),
  });
  expect(files).toEqual([{ name: source.name, file: source }]);
  expect(previews).toHaveLength(1);
  expect(previews[0]!.size).toBeLessThan(2048);
  expect(source.ranges.some(([start]) => start === sourceOffset)).toBe(true);
  expect(source.ranges.reduce((total, [start, end]) => total + end - start, 0)).toBeLessThan(3 * fixture.largestRead);
  const previewBytes = new Uint8Array(await previews[0]!.arrayBuffer());
  expect((await validator.validateBytes(previewBytes, { maxIssues: 20 })).issues.numErrors).toBe(0);
  const gltf = await new GLTFLoader().parseAsync(previewBytes.buffer, "");
  const bounds = new Box3().setFromObject(gltf.scene);
  expect(bounds.min.toArray()).toEqual([0, 0, 0]);
  expect(bounds.max.toArray()).toEqual([1, 1, 0]);
  expect(new Uint8Array(await source.arrayBuffer())).toEqual(bytes);
});

test("Puzzle validation can preview an original GLB and leave all picked bytes intact", async () => {
  const { bytes } = attachedGlb();
  const original = new File([bytes], "block.glb");
  const sibling = new File(["semio"], "unrelated.txt");
  const previews: File[] = [];
  const files = await validatePickedModelsV1([sibling, original], original.size, {
    signal: new AbortController().signal, progress, preview: file => void previews.push(file),
  });
  expect(files).toEqual([{ name: sibling.name, file: sibling }, { name: original.name, file: original }]);
  expect(previews).toHaveLength(1);
  expect(previews[0]!.size).toBeLessThan(2048);
  expect(new Uint8Array(await original.arrayBuffer())).toEqual(bytes);
});

for (const law of embedded.cases) test("embedded texture: " + law.name, async () => {
  const full = Uint8Array.from(texture.resources[1]!.bytes);
  const bytes = full.subarray(0, law.extent ?? full.length);
  const data = (body: Uint8Array, mime: string) => "data:" + mime + ";base64," + Buffer.from(body).toString("base64");
  const isBinary = law.storage === "binary";
  const binaryExtent = isBinary ? embedded.binaryTextureOffset + bytes.length : 36;
  const geometry = new Uint8Array(isBinary ? embedded.binaryTextureOffset : 36);
  new Float32Array(geometry.buffer, 0, 9).set(fixture.positions);
  const buffers: { byteLength: number; uri?: string }[] = [{ byteLength: binaryExtent }];
  const views: { buffer: number; byteLength: number; byteOffset?: number }[] = [{ buffer: 0, byteLength: 36 }];
  const image: { mimeType: string; uri?: string; bufferView?: number } = { mimeType: law.mime };
  if (isBinary) {
    image.bufferView = 1;
    views.push({ buffer: 0, byteOffset: embedded.binaryTextureOffset, byteLength: bytes.length });
  } else if (law.storage === "data-buffer") {
    const inline = new Uint8Array(embedded.inlineTextureOffset + bytes.length);
    inline.set(bytes, embedded.inlineTextureOffset);
    image.bufferView = 1;
    buffers.push({ byteLength: inline.length, uri: data(inline, "application/octet-stream") });
    views.push({ buffer: 1, byteOffset: embedded.inlineTextureOffset, byteLength: bytes.length });
  } else image.uri = data(bytes, "image/png");
  const document = {
    asset: { version: "2.0" },
    buffers, bufferViews: views, images: [image],
    accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3" }],
    meshes: [{ primitives: [{ attributes: { POSITION: 0 } }] }],
  };
  const blob = writeGlbBlob(document, isBinary ? [geometry, bytes] : [geometry]);
  const file = new ObservedFile([blob], "texture.glb", { type: blob.type });
  const result = verifyModelGlbPreviewV1(file, new AbortController().signal);
  if (law.accepted) {
    await expect(result).resolves.toBeUndefined();
    const png = PNG.sync.read(Buffer.from(bytes));
    expect([...png.data]).toEqual(texture.image.rgba);
  } else await expect(result).rejects.toMatchObject({ fault: "malformed" });
  const header = new DataView(await blob.slice(0, 20).arrayBuffer());
  const end = 20 + header.getUint32(12, true);
  const images = isBinary ? [[end + 8 + embedded.binaryTextureOffset, end + 8 + embedded.binaryTextureOffset + Math.min(bytes.length, 8)]] : [];
  expect(file.ranges).toEqual([[0, 20], [20, end], [end, end + 8], ...images]);

  const [picked] = await modelFilesV1([file], file.size, file.size, { signal: new AbortController().signal, progress() {} });
  expect(picked).toEqual(law.accepted ? { name: file.name, file } : { name: file.name, refusal: "semio-refused:malformed" });
  if (law.storage === "data-image") {
    buffers[0]!.uri = data(geometry, "application/octet-stream");
    const packed = normalizedOriginalModelV1(new File([JSON.stringify(document)], "texture.gltf"), 1 << 20,
      { signal: new AbortController().signal, progress() {} });
    if (law.accepted) await expect(packed).resolves.toHaveProperty("type", "model/gltf-binary");
    else await expect(packed).rejects.toMatchObject({ fault: "malformed" });
  }
});

for (const law of extents.cases) test("glTF buffer extent: " + law.name, async () => {
  const raw = new Uint8Array(extents.largePayloadBytes);
  new Float32Array(raw.buffer, 0, 9).set(extents.positions);
  raw[36] = 0x7f;
  const encoded = Buffer.from(law.source === "short" ? raw.subarray(0, 35) : raw).toString("base64");
  const payload = law.source === "malformed-tail" ? encoded.slice(0, -4) + "AAA?" : encoded;
  const document = {
    asset: { version: "2.0" },
    buffers: [{ byteLength: law.declared, uri: "data:application/octet-stream;base64," + payload }],
    bufferViews: [{ buffer: 0, byteLength: 36 }],
    accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3" }],
    meshes: [{ primitives: [{ attributes: { POSITION: 0 } }] }],
  };
  const decode = globalThis.atob;
  let decoded = 0;
  let packed: File | undefined;
  globalThis.atob = body => { decoded += body.length; return decode(body); };
  try {
    const conversion = normalizedOriginalModelV1(new File([JSON.stringify(document)], "extent.gltf"), 1 << 20,
      { signal: new AbortController().signal, progress() {} });
    if (law.accept) packed = await conversion;
    else await expect(conversion).rejects.toMatchObject({ fault: "malformed" });
  } finally { globalThis.atob = decode; }
  expect(decoded).toBe(law.encodedChars);
  if (!packed) return;
  const bytes = Buffer.from(await packed.arrayBuffer());
  const end = 20 + bytes.readUInt32LE(12);
  const gltf = JSON.parse(bytes.subarray(20, end).toString("utf8"));
  expect(gltf.buffers[0].byteLength).toBe(law.declared);
  expect([...bytes.subarray(end + 8, end + 8 + law.declared)]).toEqual([...raw.subarray(0, law.declared)]);
  const parsed = await new GLTFLoader().parseAsync(Uint8Array.from(bytes).buffer, "");
  const positions = (await parsed.parser.getDependency("accessor", 0)).array;
  expect([...positions]).toEqual(extents.positions);
});
