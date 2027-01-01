// @vitest-environment node
/** 🧪️ One picked model file of each format just below and just above the kept size goes through the real document-load effect
 * to the import command's arguments: the real read, converter and byte store over an in-repo IndexedDB double; only the
 * picker and the dispatch are stubbed. */
import assemblyFixture from "../🧫️fixtures/brep-assembly.json";
import attachmentFixture from "../🧫️fixtures/brep-attachments.json";
import { beforeAll, expect, test, vi } from "vitest";
import { readFileSync } from "node:fs";
import materialFixture from "../🧫️fixtures/obj-material.json";
import logicalLineCases from "../🧫️fixtures/obj-logical-lines.json";
import gltfDirectory from "../🧫️fixtures/gltf-directory.json";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { MTLLoader } from "three/examples/jsm/loaders/MTLLoader.js";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { ClampToEdgeWrapping, Texture } from "three";
import { PNG } from "pngjs";
import { blake3 } from "@noble/hashes/blake3.js";
import { SHARD_COMMAND_MAXIMUM_PAGES } from "@semio-tech/framework/actor/shard-client/wire";
import { ACTOR_BYTE_PAGE_BYTES } from "@semio-tech/framework-actor/page";
import type { SignedOriginalMediaInput } from "@semio-tech/framework/browser-bundle/action-handoff";
import { parseByteFileUrl, readByteFile } from "../../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { browserBlobStore } from "../../../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../../🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { applyRequestFileOpenEffect } from "../../../../🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts";
import { droppedFileImportEffectV1 } from "../../../🛬️file-drop-port/🟦️.ts";
import { retireSavedByteFilesV1 } from "../../../🗂️byte-file-import/🟦️.ts";
import { modelGlbStepsV1, modelGltfFileSetStepsV1 } from "../../🔄️conversion/🟦️.ts";
import { MODEL_FILE_GLB_ARG, MODEL_FILE_SET_GLB_ARG, modelFileSetV1, modelFilesV1, modelSelectionV1, normalizedOriginalModelV1 } from "../../🟦️.ts";

const acceptedCustody = async (_hashes: readonly string[], release: () => Promise<boolean>) => release();
const mocks = vi.hoisted(() => ({ selection: vi.fn(), dispatch: vi.fn() }));
vi.mock("../../../🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts", async (original) => ({ ...(await original<object>()), requestFileSelectionV1: mocks.selection, fileChooserAllowedV1: () => true }));
vi.mock("../../../🔩️plumbing/🚀️effect-dispatch/🟦️.ts", () => ({ makeEffectDispatchOne: () => async (action: string, args: unknown) => mocks.dispatch(action, args), ownedEffectInvocationV1: vi.fn() }));
vi.mock("../../../../🔌️PluginRuntime/🟦️.tsx", () => ({ coerceWireBytes: vi.fn() }));

const ABOVE = 193_512;
const MAXIMUM = 128 * 1_024 * 1_024;
const factory = new IndexedDbDouble().factory;
const encoder = new TextEncoder();

beforeAll(() => vi.stubGlobal("indexedDB", factory));

/** 🔺️ `count` separate right triangles in a row. */
const corners = (count: number): number[][] => Array.from({ length: count }, (_, at) => [[at, 0, 0], [at + 1, 0, 0], [at, 1, 0]]).flat();
const obj = (count: number): string => corners(count).map((point) => `v ${point.join(" ")}\n`).join("") + Array.from({ length: count }, (_, at) => `f ${at * 3 + 1} ${at * 3 + 2} ${at * 3 + 3}\n`).join("");
const padded = (text: string, size: number, filler: string): Uint8Array<ArrayBuffer> => {
  expect(text.length).toBeLessThanOrEqual(size);
  return encoder.encode(text + filler.repeat(size - text.length));
};

function glb(size: number): Uint8Array<ArrayBuffer> {
  const binary = size - 20 - 8 - 256;
  const json = JSON.stringify({ asset: { version: "2.0" }, meshes: [{ primitives: [{ attributes: { POSITION: 0 } }] }], accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3" }], bufferViews: [{ buffer: 0, byteLength: 36 }], buffers: [{ byteLength: binary }] }).padEnd(256);
  const bytes = new Uint8Array(size);
  const words = new DataView(bytes.buffer);
  bytes.set(encoder.encode("glTF"));
  [2, size, 256].forEach((word, at) => words.setUint32(4 + at * 4, word, true));
  bytes.set(encoder.encode(`JSON${json}`), 16);
  words.setUint32(276, binary, true);
  bytes.set(encoder.encode("BIN\0"), 280);
  return bytes;
}

function stl(triangles: number): Uint8Array<ArrayBuffer> {
  const bytes = new Uint8Array(84 + triangles * 50);
  const words = new DataView(bytes.buffer);
  words.setUint32(80, triangles, true);
  corners(triangles).forEach((point, at) => point.forEach((value, axis) => words.setFloat32(84 + Math.floor(at / 3) * 50 + 12 + (at % 3) * 12 + axis * 4, value * 10, true)));
  return bytes;
}

function gltf(size: number): Uint8Array<ArrayBuffer> {
  const length = Math.floor(((size - 1_000) * 3) / 4 / 36) * 36;
  const data = Buffer.from(new Float32Array(length / 4).map((_, at) => at % 7).buffer).toString("base64");
  return padded(JSON.stringify({ asset: { version: "2.0" }, meshes: [{ primitives: [{ attributes: { POSITION: 0 } }] }], accessors: [{ bufferView: 0, componentType: 5126, count: length / 12, type: "VEC3" }], bufferViews: [{ buffer: 0, byteLength: length }], buffers: [{ byteLength: length, uri: `data:application/octet-stream;base64,${data}` }] }), size, " ");
}

const ply = (size: number): Uint8Array<ArrayBuffer> => {
  const count = 2_000;
  const header = `ply\nformat ascii 1.0\nelement vertex ${count * 3}\nproperty float x\nproperty float y\nproperty float z\nelement face ${count}\nproperty list uchar int vertex_indices\nend_header\n`;
  return padded(header + corners(count).map((point) => `${point.join(" ")}\n`).join("") + Array.from({ length: count }, (_, at) => `3 ${at * 3} ${at * 3 + 1} ${at * 3 + 2}\n`).join(""), size, "\n");
};

const SIZES: Readonly<Record<string, (above: boolean) => Uint8Array<ArrayBuffer>>> = {
  glb: (above) => glb(above ? ABOVE + 4 : ABOVE),
  gltf: (above) => gltf(above ? ABOVE + 1 : ABOVE),
  obj: (above) => padded(obj(2_000), above ? ABOVE + 1 : ABOVE, "\n"),
  stl: (above) => stl(above ? 3_869 : 3_868),
  ply: (above) => ply(above ? ABOVE + 1 : ABOVE),
};

async function imported(name: string, bytes: Uint8Array<ArrayBuffer>, options: Readonly<{ action?: string; maximum?: number; signal?: AbortController; files?: readonly File[]; set?: boolean; drop?: boolean; validate?: boolean }> = {}) {
  vi.clearAllMocks();
  const action = options.action ?? "importAsset", abort = options.signal ?? new AbortController();
  mocks.selection.mockResolvedValue(options.files ?? [new File([bytes], name)]);
  const notify = vi.fn(), release = vi.fn(), progress: number[] = [];
  const handle = { pluginId: "p", subscribeOperationCompletions: () => () => {}, subscribeOperationTerminals: () => () => {} };
  const commands = [{ id: action, args: options.validate ? [{ id: "fileValidateGlb" }] : [{ id: "fileReferenceAbove", schema: { max: ABOVE } }, { id: MODEL_FILE_GLB_ARG }, ...(options.set ? [{ id: MODEL_FILE_SET_GLB_ARG }] : [])] }];
  const session = { pluginId: "p", instanceId: 1, app: { id: "a", actions: [], windowKinds: [], commands }, viewState: { windowId: "w" } };
  const effectOwner = { inputSeq: 3, plugin: handle, session };
  const core = { openDocumentSessionsRef: { current: new Map() }, sessionWorkRef: { current: { begin: () => release } }, documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: abort.signal, progress: (value: number) => progress.push(value), finish: vi.fn() }), notifyDocumentTransfer: notify } } };
  const maximum = options.maximum ?? MAXIMUM;
  const effect = options.drop
    ? droppedFileImportEffectV1({ action, accept: [".gltf", ".obj"], maximumBytes: maximum }, options.files ?? [])
    : { requestFileOpen: { accept: ".glb", readAs: "dataUrl", importAction: action, multiple: options.set ?? false, maxFileBytes: maximum } };
  await applyRequestFileOpenEffect({ originWindow: null, loadedPlugins: [{ handle }], isCurrentEffectOwner: () => true, resolvedTargetViewState: () => session.viewState, effect, baseSession: session, core, applyDeferredResponse: vi.fn(async () => {}), effectOwner } as never);
  if (options.drop) expect(mocks.selection).not.toHaveBeenCalled();
  const chunks = mocks.dispatch.mock.calls.map(([, args]) => args as { name: string; payload: string });
  return { notify, release, submissions: chunks, chunks: chunks.length, progress, name: chunks[0]?.name, payload: chunks.length === 0 ? undefined : chunks.map((chunk) => chunk.payload).join("") };
}

const gltfSetFixture = JSON.parse(readFileSync(new URL("../../../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📥️import/🧪️tests/file-set.json", import.meta.url), "utf8"));
const texturedSetFixture = JSON.parse(readFileSync(new URL("../../../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📥️import/🧪️tests/file-set-texture.json", import.meta.url), "utf8"));

const companionEncodings = JSON.parse(readFileSync(new URL("../../../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📥️import/🧪️tests/file-set-image-encoding.json", import.meta.url), "utf8")) as {
  name: string; mime: string | null; file: string; take: number | null; accepted: boolean;
}[];

test.each(companionEncodings)("selected glTF image encoding: $name", async law => {
  const [binary, texture] = texturedSetFixture.resources;
  const document = structuredClone(texturedSetFixture.document);
  document.images[0].uri = law.file;
  if (law.mime === null) delete document.images[0].mimeType;
  else document.images[0].mimeType = law.mime;
  const image = Uint8Array.from(texture.bytes).subarray(0, law.take ?? undefined);
  const files = [new File([JSON.stringify(document)], "triangle.gltf"), new File([Uint8Array.from(binary.bytes)], binary.path), new File([image], law.file)];
  const preview = vi.fn();
  const [result] = await modelFileSetV1(files, MAXIMUM, { signal: new AbortController().signal, progress() {}, preview });
  if (!law.accepted) {
    expect(result).toEqual({ name: "triangle.gltf", refusal: "semio-refused:malformed:" + law.file });
    expect(preview).not.toHaveBeenCalled();
    return;
  }
  expect(result).toHaveProperty("file");
  if (!result || !("file" in result)) return;
  expect(preview).toHaveBeenCalledWith(result.file);
  const body = Buffer.from(await result.file.arrayBuffer());
  const end = 20 + body.readUInt32LE(12);
  const packed = JSON.parse(body.subarray(20, end).toString("utf8"));
  expect(packed.images[0].mimeType).toBe("image/png");
  const span = packed.bufferViews[packed.images[0].bufferView];
  const at = end + 8 + (span.byteOffset ?? 0);
  expect([...PNG.sync.read(body.subarray(at, at + span.byteLength)).data]).toEqual(texturedSetFixture.image.rgba);
});

const literalSetNames = JSON.parse(readFileSync(new URL("../../../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📥️import/🧪️tests/file-set-literal-names.json", import.meta.url), "utf8")) as { documentFile: string; references: { uri: string; file: string }[]; refused: string[] };

test("decodes authored resource URIs once and keeps literal filename punctuation", async () => {
  const root = "example 10%/";
  const selected = literalSetNames.references.map((row, index) => new File([Uint8Array.from(texturedSetFixture.resources[index].bytes)], root + row.file));
  const document = structuredClone(texturedSetFixture.document);
  document.buffers[0].uri = literalSetNames.references[0]!.uri;
  document.images[0].uri = literalSetNames.references[1]!.uri;
  const name = root + literalSetNames.documentFile;
  const control = { signal: new AbortController().signal, progress() {} };
  const convert = () => modelFileSetV1([new File([JSON.stringify(document)], name), ...selected], MAXIMUM, control);
  const [result] = await convert();
  const ordinary = [new File([JSON.stringify(texturedSetFixture.document)], "model.gltf"), ...texturedSetFixture.resources.map((file: { path: string; bytes: number[] }) => new File([Uint8Array.from(file.bytes)], file.path))];
  const [expected] = await modelFileSetV1(ordinary, MAXIMUM, control);
  if (!result || !("file" in result) || !expected || !("file" in expected)) throw new Error(JSON.stringify(result));
  expect(await result.file.arrayBuffer()).toEqual(await expected.file.arrayBuffer());
  for (const uri of literalSetNames.refused) {
    document.buffers[0].uri = uri;
    expect(await convert()).toEqual([{ name, refusal: "semio-refused:external:" + uri }]);
  }
});

const meshoptSet = JSON.parse(readFileSync(new URL("../../../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📥️import/🧪️tests/file-set-meshopt.json", import.meta.url), "utf8"));

test.each([false, true])("packs a relocatable compressed companion buffer (required: %s)", async (required) => {
  const { MeshoptEncoder, MeshoptDecoder } = await import("meshoptimizer");
  await Promise.all([MeshoptEncoder.ready, MeshoptDecoder.ready]);
  const extension = "EXT_meshopt_compression";
  const { positions, count, stride, prefixBytes } = meshoptSet;
  const raw = new Uint8Array(Float32Array.from(positions).buffer);
  const bytes = MeshoptEncoder.encodeGltfBuffer(raw, count, stride, "ATTRIBUTES");
  const document = {
    ...meshoptSet.document,
    extensionsRequired: required ? [extension] : [],
    buffers: [
      required ? { byteLength: raw.length, extensions: { [extension]: { fallback: true } } } : { byteLength: raw.length + prefixBytes, uri: "positions.bin" },
      { byteLength: bytes.length + prefixBytes, uri: "compressed.bin" },
    ],
    bufferViews: [{
      buffer: 0, byteLength: raw.length, byteOffset: required ? 0 : prefixBytes, byteStride: stride,
      extensions: { [extension]: { buffer: 1, byteOffset: prefixBytes, byteLength: bytes.length, byteStride: stride, count, mode: "ATTRIBUTES" } },
    }],
  };
  const compressed = new File([new Uint8Array(prefixBytes), Uint8Array.from(bytes)], "compressed.bin");
  const plain = new File([new Uint8Array(prefixBytes), raw], "positions.bin");
  const control = { signal: new AbortController().signal, progress() {} };
  const load = () => modelFileSetV1([new File([JSON.stringify(document)], "triangle.gltf"), compressed, ...(required ? [] : [plain])], MAXIMUM, control);
  const [result] = await load();
  if (!result || !("file" in result)) throw new Error(JSON.stringify(result));
  const glb = Buffer.from(await result.file.arrayBuffer());
  const destination = new Uint8Array(count * stride);
  const jsonLength = glb.readUInt32LE(12);
  const packed = JSON.parse(glb.subarray(20, 20 + jsonLength).toString("utf8"));
  const compressedView = packed.bufferViews[0].extensions[extension];
  expect(compressedView.buffer).toBe(0);
  expect(packed.bufferViews[0].buffer).toBe(required ? 1 : 0);
  const start = 28 + jsonLength + compressedView.byteOffset;
  MeshoptDecoder.decodeGltfBuffer(destination, count, stride, glb.subarray(start, start + compressedView.byteLength), "ATTRIBUTES");
  expect(Array.from(new Float32Array(destination.buffer))).toEqual(positions);
  const checked = modelGlbStepsV1("triangle.glb", "model/gltf-binary", Uint8Array.from(glb), MAXIMUM);
  let frame = checked.next();
  while (!frame.done) frame = checked.next();
  expect(frame.value).toEqual(Uint8Array.from(glb));
  document.bufferViews[0]!.extensions[extension].byteLength += prefixBytes + 1;
  expect(await load()).toEqual([{ name: "triangle.gltf", refusal: "semio-refused:malformed" }]);
  const view = document.bufferViews[0]!;
  const packedView = view.extensions[extension];
  packedView.byteLength = bytes.length;
  if (required) {
    packedView.buffer = 0;
    expect(await load()).toEqual([{ name: "triangle.gltf", refusal: "semio-refused:malformed" }]);
    packedView.buffer = 1;
    packedView.count = Math.floor(MAXIMUM / stride) + 1;
    view.byteLength = packedView.count * stride;
    document.buffers[0]!.byteLength = view.byteLength;
    expect(await load()).toEqual([{ name: "triangle.gltf", refusal: "semio-refused:too-large" }]);
  }
});

test.each([false, true])("a glTF texture and binary reach the action with exact image and UVs (drop: %s)", async (drop) => {
  const document = encoder.encode(JSON.stringify(texturedSetFixture.document));
  const files = [new File([document], "model.gltf"), ...texturedSetFixture.resources.map((resource: { path: string; bytes: number[] }) => new File([Uint8Array.from(resource.bytes)], resource.path))];
  const missingTexture = await modelFileSetV1(files.slice(0, 2), MAXIMUM, { signal: new AbortController().signal, progress() {} });
  expect(missingTexture).toEqual([{ name: "model.gltf", refusal: "semio-refused:external:texture%20colors.png" }]);
  const path = drop ? "nested/" : "";
  const selected = files.map(file => new File([file], path + file.name));
  const result = await imported(path + "model.gltf", document, { action: "importMesh", files: selected, set: true, drop });
  expect(result.chunks).toBe(1);
  const bytes = Buffer.from(result.payload!.split(",")[1]!, "base64");
  expect(bytes.readUInt32LE(0)).toBe(0x46546c67);
  const jsonLength = bytes.readUInt32LE(12);
  const gltf = JSON.parse(bytes.subarray(20, 20 + jsonLength).toString("utf8"));
  const binaryStart = 20 + jsonLength + 8;
  const image = gltf.images[0];
  expect(image.mimeType).toBe("image/png");
  const view = gltf.bufferViews[image.bufferView];
  const pngBytes = bytes.subarray(binaryStart + (view.byteOffset ?? 0), binaryStart + (view.byteOffset ?? 0) + view.byteLength);
  expect([...pngBytes]).toEqual(texturedSetFixture.resources[1].bytes);
  const decoded = PNG.sync.read(pngBytes);
  expect([decoded.width, decoded.height]).toEqual([texturedSetFixture.image.width, texturedSetFixture.image.height]);
  expect([...decoded.data]).toEqual(texturedSetFixture.image.rgba);
  expect(gltf.textures[gltf.materials[0].pbrMetallicRoughness.baseColorTexture.index].source).toBe(0);
  const selfDescriptor = Object.getOwnPropertyDescriptor(globalThis, "self");
  Object.defineProperty(globalThis, "self", { value: globalThis, configurable: true });
  const loader = new GLTFLoader();
  loader.register((parser) => {
    (parser as unknown as { textureLoader: unknown }).textureLoader = { load: (_url: string, done: (texture: Texture) => void) => done(new Texture()) };
    return { name: "test-texture" };
  });
  const parsed = await loader.parseAsync(Uint8Array.from(bytes).buffer, "").finally(() => {
    if (selfDescriptor) Object.defineProperty(globalThis, "self", selfDescriptor);
    else Reflect.deleteProperty(globalThis, "self");
  });
  const mesh = parsed.scene.children[0] as unknown as { geometry: { attributes: { position: { array: ArrayLike<number> }; uv: { array: ArrayLike<number> } } }; material: { map: Texture | null } };
  expect(Array.from(mesh.geometry.attributes.position.array)).toEqual(texturedSetFixture.positions);
  expect(Array.from(mesh.geometry.attributes.uv.array)).toEqual(texturedSetFixture.uv);
  expect(mesh.material.map).toBeInstanceOf(Texture);
});

test("a directory-provided glTF imports its exact nested texture instead of a matching basename", async () => {
  const { root, textureFolder, decoyFolder, decoyByte } = gltfDirectory;
  const [binary, texture] = texturedSetFixture.resources;
  const document = structuredClone(texturedSetFixture.document);
  document.images[0].uri = `${textureFolder}/${document.images[0].uri}`;
  const bytes = encoder.encode(JSON.stringify(document));
  const relative = (file: File, path: string) => Object.defineProperty(file, "webkitRelativePath", { value: `${root}/${path}` });
  const primary = relative(new File([bytes], "model.gltf"), "model.gltf");
  const bin = relative(new File([Uint8Array.from(binary.bytes)], binary.path), binary.path);
  const image = relative(new File([Uint8Array.from(texture.bytes)], texture.path), `${textureFolder}/${texture.path}`);
  const decoy = relative(new File([Uint8Array.of(decoyByte)], texture.path), `${decoyFolder}/${texture.path}`);
  const result = await imported(primary.name, bytes, { action: "importMesh", files: [primary, decoy, bin, image], set: true, drop: true });
  expect(result.name).toBe(primary.name);
  expect(result.payload).toMatch(/^data:model\/gltf-binary;base64,/u);
  const glb = Buffer.from(result.payload!.split(",")[1]!, "base64");
  const jsonEnd = 20 + glb.readUInt32LE(12);
  const packed = JSON.parse(glb.subarray(20, jsonEnd).toString("utf8"));
  const span = packed.bufferViews[packed.images[0].bufferView];
  const start = jsonEnd + 8 + (span.byteOffset ?? 0);
  const picture = PNG.sync.read(glb.subarray(start, start + span.byteLength));
  expect([picture.width, picture.height]).toEqual([texturedSetFixture.image.width, texturedSetFixture.image.height]);
  expect(Array.from(picture.data)).toEqual(texturedSetFixture.image.rgba);
});

test("a glTF companion set reaches the mounted action as one self-contained GLB", async () => {
  const document = encoder.encode(JSON.stringify(gltfSetFixture.document));
  const files = [new File([document], "model.gltf"), new File([new Uint8Array(gltfSetFixture.resources[0].bytes)], gltfSetFixture.resources[0].path)];
  const result = await imported("model.gltf", document, { action: "importMesh", files, set: true });
  expect(result.chunks).toBe(1);
  const bytes = Buffer.from(result.payload!.split(",")[1]!, "base64");
  const gltf = await new GLTFLoader().parseAsync(Uint8Array.from(bytes).buffer, "");
  const mesh = gltf.scene.children[0] as unknown as { geometry: { attributes: { position: { array: ArrayLike<number> } } } };
  expect(Array.from(mesh.geometry.attributes.position.array)).toEqual(gltfSetFixture.positions);
});

test("independent models selected together reach the action in picker order", async () => {
  const bytes = encoder.encode(obj(1));
  const result = await imported("a.obj", bytes, { files: [new File([bytes], "a.obj"), new File([bytes], "b.obj")], set: true });
  expect(result.submissions.map(({ name, payload }) => [name, Buffer.from(payload.split(",")[1]!, "base64").toString()])).toEqual([["a.obj", obj(1)], ["b.obj", obj(1)]]);
  expect(result.progress).toEqual([...result.progress].sort((a, b) => a - b));
});

test("companions and independent models share one selection without changing input order", async () => {
  const bytes = encoder.encode(obj(1));
  const document = new File([JSON.stringify(gltfSetFixture.document)], "model.GLTF");
  const resource = new File([new Uint8Array(gltfSetFixture.resources[0].bytes)], gltfSetFixture.resources[0].path);
  const files = [resource, new File([bytes], "before.obj"), document, new File([bytes], "after.obj")];
  const result = await imported("model.GLTF", bytes, { files, set: true });
  expect(result.submissions.map(({ name }) => name)).toEqual(["before.obj", "model.GLTF", "after.obj"]);
  const encoded = result.submissions[1]!.payload.split(",")[1]!;
  const gltf = await new GLTFLoader().parseAsync(Uint8Array.from(Buffer.from(encoded, "base64")).buffer, "");
  const mesh = gltf.scene.children[0] as unknown as { geometry: { attributes: { position: { array: ArrayLike<number> } } } };
  expect(Array.from(mesh.geometry.attributes.position.array)).toEqual(gltfSetFixture.positions);
  expect(result.progress).toEqual([...result.progress].sort((a, b) => a - b));

  const ambiguous = await imported("model.GLTF", bytes, { files: [...files, new File([document], "other.gltf")], set: true });
  expect(ambiguous.submissions).toMatchObject([{ name: "model.GLTF", payload: "semio-refused:malformed" }]);
});

test("two independently named files with the same stored model both reach the action", async () => {
  const bytes = encoder.encode(obj(8_000));
  const result = await imported("a.obj", bytes, { files: [new File([bytes], "a.obj"), new File([bytes], "b.obj")], set: true });
  const [first, second] = result.submissions;
  expect(result.chunks).toBe(2);
  expect([first!.name, second!.name]).toEqual(["a.obj", "b.obj"]);
  expect(first!.payload).toBe(second!.payload);
  expect((await keptBytes(first!.payload)).equals(converted("a.obj", bytes))).toBe(true);
});

test("cancel while reading a companion prevents dispatching the selection", async () => {
  const abort = new AbortController();
  const document = new File([JSON.stringify(gltfSetFixture.document)], "model.gltf");
  const resource = new File([new Uint8Array(gltfSetFixture.resources[0].bytes)], gltfSetFixture.resources[0].path);
  vi.spyOn(resource, "slice").mockImplementation(() => ({
    arrayBuffer: async () => {
      abort.abort();
      return Uint8Array.from(gltfSetFixture.resources[0].bytes).buffer;
    },
  }) as Blob);
  const result = await imported("model.gltf", encoder.encode(""), { files: [document, resource], set: true, signal: abort });
  expect(result.submissions).toEqual([]);
  expect(result.notify).toHaveBeenCalledWith("import-cancelled", "model.gltf", "info");
});

test("a glTF set refuses missing, unsafe and oversized companions and honors cancellation", async () => {
  const document = new File([JSON.stringify({ asset: { version: "2.0" }, buffers: [{ uri: "../missing.bin", byteLength: 1 }] })], "model.gltf");
  const control = { signal: new AbortController().signal, progress: vi.fn() };
  expect(await modelFileSetV1([document, new File(["x"], "missing.bin")], 1024, control)).toEqual([{ name: "model.gltf", refusal: "semio-refused:external:../missing.bin" }]);
  expect(await modelFileSetV1([document, new File(["x"], "missing.bin")], 1, control)).toEqual([{ name: "model.gltf", refusal: "semio-refused:too-large" }]);
  const abort = new AbortController(); abort.abort();
  await expect(modelFileSetV1([document, new File(["x"], "missing.bin")], 1024, { ...control, signal: abort.signal })).rejects.toThrow();
});

function converted(name: string, bytes: Uint8Array<ArrayBuffer>): Buffer {
  const steps = modelGlbStepsV1(name, "", bytes, MAXIMUM);
  let step = steps.next();
  while (!step.done) step = steps.next();
  return Buffer.from(step.value);
}

const keptBytes = async (url: string): Promise<Buffer> => {
  const store = browserBlobStore({ factory });
  return Buffer.from(await readByteFile(parseByteFileUrl(url)!, async (hash) => (await store.get(hash))?.bytes));
};

for (const format of Object.keys(SIZES)) {
  test(`a ${format} inline file above the unknown-plugin wire cap is refused`, async () => {
    const bytes = SIZES[format]!(false);
    expect(bytes.length).toBeLessThanOrEqual(ABOVE);
    const result = await imported(`part.${format}`, bytes);
    expect(result.payload).toBeUndefined();
    expect(result.notify).toHaveBeenCalledWith("import-command-limit", `part.${format}`, "error", expect.any(Object));
  });

  test(`a ${format} file above the kept size follows converted-size admission`, async () => {
    const bytes = SIZES[format]!(true);
    expect(bytes.length).toBeGreaterThan(ABOVE);
    const glbBytes = converted(`part.${format}`, bytes);
    const result = await imported(`part.${format}`, bytes);
    if (glbBytes.length > ABOVE) {
      expect(result.name).toBe(`part.${format}`);
      expect((await keptBytes(result.payload!)).equals(glbBytes)).toBe(true);
      expect(result.notify).not.toHaveBeenCalled();
    } else {
      expect(result.payload).toBeUndefined();
      expect(result.notify).toHaveBeenCalledWith("import-command-limit", `part.${format}`, "error", expect.any(Object));
    }
    expect(result.progress).toEqual([...result.progress].sort((a, b) => a - b));
  });
}

test("a converted model above the kept size is stored as GLB beside the document, also when it replaces one", async () => {
  const bytes = encoder.encode(obj(8_000));
  for (const action of ["importAsset", "replaceAsset"]) {
    const result = await imported("big.obj", bytes, { action });
    const kept = await keptBytes(result.payload!);
    expect(kept.subarray(0, 4).toString()).toBe("glTF");
    expect(kept.equals(converted("big.obj", bytes))).toBe(true);
  }
});

test("a small file whose GLB is above the kept size is kept too", async () => {
  const bytes = encoder.encode("v 0 0 0\nv 1 0 0\nv 0 1 0\n" + "f 1 2 3\n".repeat(20_000));
  expect(bytes.length).toBeLessThan(ABOVE);
  const result = await imported("fan.obj", bytes);
  expect((await keptBytes(result.payload!)).equals(converted("fan.obj", bytes))).toBe(true);
});

test("a refused large file tells the command why and stores nothing", async () => {
  const holders = async () => (await browserBlobStore({ factory }).holders()).length;
  const before = await holders();
  const cases: readonly (readonly [string, string, string])[] = [
    ["cut.glb", "semio-refused:malformed", "glTF".padEnd(ABOVE + 1, "x")],
    ["bad.obj", "semio-refused:malformed:2", "v 0 0 0\nf 1 2 3\n".padEnd(ABOVE + 1, "\n")],
    ["none.obj", "semio-refused:empty", "v 0 0 0\n".padEnd(ABOVE + 1, "\n")],
    ["ext.gltf", "semio-refused:external:tri.bin", '{"asset":{"version":"2.0"},"buffers":[{"byteLength":1,"uri":"tri.bin"}]}'.padEnd(ABOVE + 1)],
  ];
  for (const [name, payload, text] of cases) {
    const result = await imported(name, encoder.encode(text));
    expect([result.name, result.payload]).toEqual([name, payload]);
  }
  const huge = await imported("fan.obj", encoder.encode("v 0 0 0\nv 1 0 0\nv 0 1 0\n" + "f 1 2 3\n".repeat(25_000)), { maximum: 250_000 });
  expect(huge.payload).toBe("semio-refused:too-large");
  expect(await holders()).toBe(before);
});

test("a file above the picker limit is told by the shell and never converted", async () => {
  const result = await imported("big.obj", encoder.encode(obj(8_000)), { maximum: 250_000 });
  expect(result.payload).toBeUndefined();
  expect(result.notify).toHaveBeenCalledWith("import-size-limit", "big.obj", "error", { maximumBytes: 250_000 });
});

test("a cancelled conversion reports the cancel and hands the command nothing", async () => {
  const abort = new AbortController();
  vi.spyOn(performance, "now").mockImplementation(() => {
    abort.abort();
    return Math.random() * 1e9;
  });
  const result = await imported("big.obj", encoder.encode(obj(8_000)), { signal: abort });
  vi.mocked(performance.now).mockRestore();
  expect(result.payload).toBeUndefined();
  expect(result.notify).toHaveBeenCalledWith("import-cancelled", "big.obj", "info");
});

async function pickedOriginal(file: File, { normalize = true, abortOnPage = false, rejectPublish = false, attachedDocumentId } : { normalize?: boolean; abortOnPage?: boolean; rejectPublish?: boolean; attachedDocumentId?: string } = {}) {
  vi.clearAllMocks();
  mocks.selection.mockResolvedValue([file]);
  const abort = new AbortController();
  const notify = vi.fn();
  const progress: number[] = [];
  const frames: SignedOriginalMediaInput["frame"][] = [];
  const loan = { operationId: "0000000000000001", generation: "0000000000000002", instanceId: 0, documentId: "d", baseRevision: "a".repeat(64) };
  const handle = { pluginId: "p" };
  const action = "importOriginalMesh";
  const session = { pluginId: "p", instanceId: 0, app: { id: "a", actions: [], windowKinds: [], commands: [{ id: action, args: normalize ? [{ id: MODEL_FILE_GLB_ARG }] : [] }] }, viewState: { windowId: "w" } };
  const actor = { retained: { scope: { documentId: loan.documentId } }, current: () => true };
  const attached = attachedDocumentId === undefined ? undefined : {
    documentId: attachedDocumentId, session, persistenceBindings: [{ kind: "browser", epoch: 1 }],
  };
  const effectOwner = { inputSeq: 3, plugin: handle, session, browserActor: { current: () => true, crossOriginalMedia: async (input: SignedOriginalMediaInput) => {
    frames.push(input.frame);
    if (abortOnPage && input.frame.phase === "page") abort.abort();
    return { originalMediaReceipt: { operationId: loan.operationId, phase: input.frame.phase, ...(input.frame.phase === "page" ? { pageIndex: input.frame.index } : {}), result: "accepted" } };
  } } };
  const core = {
    openDocumentSessionsRef: { current: new Map(attached === undefined ? [] : [[attached.documentId, attached]]) },
    directBrowserActorForSession: () => actor,
    publishBrowserActorResult: async () => rejectPublish && frames.at(-1)?.phase === "complete" ? "unavailable" : "applied",
    documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: abort.signal, progress: (done: number, total: number | null) => { if (total) progress.push(done / total); }, finish: vi.fn() }), notifyDocumentTransfer: notify } },
  };
  await applyRequestFileOpenEffect({ originWindow: null, loadedPlugins: [{ handle }], isCurrentEffectOwner: () => true, resolvedTargetViewState: () => session.viewState, effect: { requestFileOpen: { accept: ".obj,.sbrep", importAction: action, multiple: false, args: { originalMedia: { loan, kind: 7, maximumFileBytes: ACTOR_BYTE_PAGE_BYTES * SHARD_COMMAND_MAXIMUM_PAGES } } } }, baseSession: session, core, applyDeferredResponse: vi.fn(async () => {}), effectOwner } as never);
  const bytes = Buffer.concat(frames.flatMap(frame => frame.phase === "page" ? [Buffer.from(frame.bytes)] : []));
  return { frames, bytes, notify, progress, attached, documentId: loan.documentId };
}

test("the signed original model selection pins the exact normalized GLB it crosses", async () => {
  const store = browserBlobStore({ factory });
  const held = await store.holders();
  const result = await pickedOriginal(new File([obj(1)], "triangle.obj"));
  expect(result.frames[0]).toEqual({ phase: "begin", extent: result.bytes.length, mediaType: "model/gltf-binary", name: "triangle.obj" });
  expect(result.frames.at(-1)).toEqual({ phase: "complete" });
  expect(result.progress).toEqual([...result.progress].sort((a, b) => a - b));
  expect(result.notify).not.toHaveBeenCalled();
  const gltf = await new GLTFLoader().parseAsync(Uint8Array.from(result.bytes).buffer, "");
  const mesh = gltf.scene.children[0] as unknown as { geometry: { attributes: { position: { array: ArrayLike<number> } } } };
  expect(Array.from(mesh.geometry.attributes.position.array)).toEqual(corners(1).flat());
  const digest = Buffer.from(blake3(result.bytes)).toString("hex");
  expect((await store.get(digest))?.bytes).toEqual(new Uint8Array(result.bytes));
  expect((await store.get(digest))?.pinned).toBe(true);
  for (const owner of (await store.holders()).filter(holder => !held.includes(holder))) await store.acknowledge(owner);
});

test("a GLB larger than the legacy catalog member limit crosses as bounded pages and keeps its exact tree", async () => {
  const store = browserBlobStore({ factory });
  const held = await store.holders();
  const bytes = glb(1_440_388);
  const result = await pickedOriginal(new File([bytes], "large.glb", { type: "model/gltf-binary" }));
  const pages = result.frames.flatMap(frame => frame.phase === "page" ? [frame.bytes.length] : []);
  expect(pages).toHaveLength(Math.ceil(bytes.length / ACTOR_BYTE_PAGE_BYTES));
  expect(pages.every(length => length > 0 && length <= ACTOR_BYTE_PAGE_BYTES)).toBe(true);
  expect(result.bytes.equals(Buffer.from(bytes))).toBe(true);
  const hashes: Uint8Array[] = [];
  for (let at = 0; at < bytes.length; at += 65_536) hashes.push(blake3(bytes.subarray(at, at + 65_536)));
  const root = Buffer.from(blake3(Buffer.concat(hashes))).toString("hex");
  expect((await keptBytes(`semio-blob:${root}:${bytes.length}b`)).equals(result.bytes)).toBe(true);
  for (const owner of (await store.holders()).filter(holder => !held.includes(holder))) await store.acknowledge(owner);
});

test("an empty selected original model is refused without keeping a file or crossing bytes", async () => {
  const store = browserBlobStore({ factory });
  const held = await store.holders();
  const result = await pickedOriginal(new File([], "empty.obj"));
  expect(result.frames).toEqual([{ phase: "cancel" }]);
  expect(result.notify).toHaveBeenCalledWith("import-empty-file", "empty.obj", "error", undefined);
  expect(await store.holders()).toEqual(held);
});

test("cancelled signed originals release provisional mesh custody", async () => {
  const store = browserBlobStore({ factory });
  const held = await store.holders();
  const result = await pickedOriginal(new File([obj(200)], "many.obj"), { abortOnPage: true });
  expect(result.frames.at(-1)).toEqual({ phase: "cancel" });
  expect(result.frames.some(frame => frame.phase === "complete")).toBe(false);
  expect(await store.holders()).toEqual(held);
});

test("ambiguous completion preserves the staged original until publication can be resolved", async () => {
  const store = browserBlobStore({ factory });
  const held = await store.holders();
  const result = await pickedOriginal(new File([obj(1)], "ambiguous.obj"), { rejectPublish: true });
  expect(result.frames.at(-1)).toEqual({ phase: "complete" });
  expect((await store.get(Buffer.from(blake3(result.bytes)).toString("hex")))?.pinned).toBe(true);
  expect(result.notify).toHaveBeenCalledWith("import-media-failed", "ambiguous.obj", "error", undefined);
  for (const owner of (await store.holders()).filter(holder => !held.includes(holder))) await store.acknowledge(owner);
});

test("a signed original whose action does not request model normalization crosses unchanged", async () => {
  const store = browserBlobStore({ factory });
  const held = await store.holders();
  const bytes = encoder.encode("source bytes");
  const result = await pickedOriginal(new File([bytes], "part.sbrep"), { normalize: false });
  expect(result.frames[0]).toEqual({ phase: "begin", extent: bytes.length, mediaType: "application/octet-stream", name: "part.sbrep" });
  expect(result.bytes.equals(Buffer.from(bytes))).toBe(true);
  expect(await store.holders()).toEqual(held);
});

test("the normalized original hands off temporary custody only to the same saved document", async () => {
  const store = browserBlobStore({ factory });
  const held = await store.holders();
  const foreign = await pickedOriginal(new File([obj(1)], "foreign.obj"), { attachedDocumentId: "other" });
  const hash = Buffer.from(blake3(foreign.bytes)).toString("hex");
  await store.hold("browser:other", [hash]);
  await retireSavedByteFilesV1(foreign.attached!, async () => [hash], () => true, acceptedCustody);
  expect((await store.holders()).length).toBe(held.length + 2);

  const actual = await pickedOriginal(new File([obj(1)], "owned.obj"), { attachedDocumentId: foreign.documentId });
  expect(actual.bytes.equals(foreign.bytes)).toBe(true);
  await store.hold("browser:owner", [hash]);
  const before = await store.holders();
  await retireSavedByteFilesV1(actual.attached!, async () => [hash], () => true, acceptedCustody);
  expect((await store.holders()).length).toBe(before.length - 1);
  for (const owner of (await store.holders()).filter(holder => !held.includes(holder))) await store.acknowledge(owner);
});


test("standalone picker conversion aborts an active bounded file read", async () => {
  const file = new File([obj(1), "#" + "x".repeat(800_000)], "triangle.obj");
  const read = file.slice.bind(file);
  const controller = new AbortController();
  let release!: (buffer: ArrayBuffer) => void;
  const late = new Promise<ArrayBuffer>((resolve) => { release = resolve; });
  const slice = vi.spyOn(file, "slice").mockImplementation((start, end, type) => {
    if (start !== 256 * 1024) return read(start, end, type);
    queueMicrotask(() => controller.abort());
    return { arrayBuffer: () => late } as Blob;
  });
  const pending = modelFilesV1([file], 64, MAXIMUM, { signal: controller.signal, progress: () => {} });
  try {
    await expect(pending).rejects.toMatchObject({ name: "AbortError" });
    expect(slice.mock.calls.map(([start, end]) => [start, end])).toEqual([[0, 262144], [262144, 524288]]);
  } finally {
    release(new ArrayBuffer(256 * 1024));
  }
});

test("reserved model normalization cancels an in-flight slice read", async () => {
  let release!: (value: ArrayBuffer) => void, started!: () => void;
  const held = new Promise<ArrayBuffer>((resolve) => { release = resolve; });
  const begun = new Promise<void>((resolve) => { started = resolve; });
  const file = new File(["v 0 0 0"], "pending.obj");
  vi.spyOn(file, "slice").mockImplementation(() => ({ arrayBuffer: () => { started(); return held; } }) as Blob);
  const controller = new AbortController();
  const pending = normalizedOriginalModelV1(file, MAXIMUM, { signal: controller.signal, progress: () => {} });
  await begun;
  controller.abort();
  try {
    const outcome = await Promise.race([pending.then(() => "success", (error) => error), new Promise<string>((resolve) => setTimeout(() => resolve("timeout"), 100))]);
    expect(outcome).toMatchObject({ name: "AbortError" });
  } finally {
    release(new Uint8Array(7).buffer);
    await pending.catch(() => {});
  }
});

test("reserved model normalization reports bounded read progress", async () => {
  const text = obj(1) + "#" + "x".repeat(800_000);
  const file = new File([text], "large.obj");
  const slice = vi.spyOn(file, "slice"), progress: number[] = [];
  const output = await normalizedOriginalModelV1(file, MAXIMUM, { signal: new AbortController().signal, progress: (completed, total) => progress.push(completed / total) });
  expect(slice.mock.calls.length).toBeGreaterThan(1);
  expect(slice.mock.calls.every(([start, end]) => (end ?? file.size) - (start ?? 0) <= 256 * 1024)).toBe(true);
  expect(progress.some((value) => value > 0 && value < 0.5)).toBe(true);
  expect(progress.at(-1)).toBe(1);
  expect(progress).toEqual([...progress].sort((a, b) => a - b));
  const bytes = await output.arrayBuffer();
  const gltf = await new GLTFLoader().parseAsync(bytes, "");
  expect(gltf.scene.children.length).toBeGreaterThan(0);
});


test("glTF set normalization cancels a pending selected-file read", async () => {
  let release!: (value: ArrayBuffer) => void, started!: () => void;
  const held = new Promise<ArrayBuffer>((resolve) => { release = resolve; });
  const begun = new Promise<void>((resolve) => { started = resolve; });
  const file = new File([JSON.stringify(gltfSetFixture.document)], "model.gltf");
  vi.spyOn(file, "slice").mockImplementation(() => ({ arrayBuffer: () => { started(); return held; } }) as Blob);
  const resource = new File([new Uint8Array(gltfSetFixture.resources[0].bytes)], gltfSetFixture.resources[0].path);
  const controller = new AbortController();
  const pending = modelFileSetV1([file, resource], MAXIMUM, { signal: controller.signal, progress: () => {} });
  await begun; controller.abort();
  try {
    const outcome = await Promise.race([pending.then(() => "success", (error) => error), new Promise<string>((resolve) => setTimeout(() => resolve("timeout"), 100))]);
    expect(outcome).toMatchObject({ name: "AbortError" });
  } finally { release(new ArrayBuffer(file.size)); await pending.catch(() => {}); }
});

test("a multi-file model selection is refused before reading if its inputs exceed the request budget", async () => {
  const mesh = encoder.encode(obj(1));
  const first = new File([mesh], "first.obj");
  const second = new File([mesh], "second.obj");
  const firstRead = vi.spyOn(first, "slice");
  const secondRead = vi.spyOn(second, "slice");
  const result = await modelSelectionV1([first, second], ABOVE, mesh.length + 1, {
    signal: new AbortController().signal,
    progress: vi.fn(),
  });
  expect(result).toEqual([{ name: "first.obj", refusal: "semio-refused:too-large" }]);
  expect(firstRead).not.toHaveBeenCalled();
  expect(secondRead).not.toHaveBeenCalled();
});

test("normalized meshes cannot collectively exceed the file selection budget", async () => {
  const primary = new File([JSON.stringify(gltfSetFixture.document)], "triangle.gltf");
  const resource = new File([new Uint8Array(gltfSetFixture.resources[0].bytes)], gltfSetFixture.resources[0].path);
  const mesh = new File([obj(1)], "second.obj");
  const control = { signal: new AbortController().signal, progress: vi.fn() };
  const [first] = await modelFileSetV1([primary, resource], MAXIMUM, control);
  const [second] = await modelFilesV1([mesh], 0, MAXIMUM, control);
  if (!first || !second || !("file" in first) || !("file" in second)) throw new Error("neutral meshes failed to normalize");
  const maximum = Math.max(first.file.size, second.file.size) + 64;
  expect(primary.size + resource.size + mesh.size).toBeLessThan(maximum);
  expect(first.file.size + second.file.size).toBeGreaterThan(maximum);
  expect(await modelFilesV1([mesh], 0, maximum, control)).toMatchObject([{ file: expect.any(File) }]);
  const result = await modelSelectionV1([primary, resource, mesh], 0, maximum, control);
  expect(result).toEqual([{ name: "triangle.gltf", refusal: "semio-refused:too-large" }]);
});

test("a small glTF without the selected resource reports the missing companion", async () => {
  const name = "model.gltf";
  const bytes = encoder.encode(JSON.stringify(gltfSetFixture.document));
  const result = await imported(name, bytes, { set: true });
  expect(result.submissions).toMatchObject([{ name, payload: "semio-refused:external:mesh%20data.bin" }]);
});

test("glTF set normalization keeps exact fixture bytes and reports monotonic byte progress", async () => {
  const document = encoder.encode(JSON.stringify(gltfSetFixture.document));
  const resource = new Uint8Array(gltfSetFixture.resources[0].bytes);
  const files = [new File([document], "model.gltf"), new File([resource], gltfSetFixture.resources[0].path)];
  const progress: number[] = [];
  const output = await modelFileSetV1(files, MAXIMUM, { signal: new AbortController().signal, progress: (done, total) => progress.push(done / total) });
  const result = output[0]!;
  expect("file" in result).toBe(true);
  if (!("file" in result)) throw new Error("fixture was refused");
  const steps = modelGltfFileSetStepsV1([{ name: "model.gltf", bytes: document }, { name: gltfSetFixture.resources[0].path, bytes: resource }], MAXIMUM);
  let next = steps.next(); while (!next.done) next = steps.next();
  expect(new Uint8Array(await result.file.arrayBuffer())).toEqual(next.value);
  expect(progress.some((value) => value > 0 && value <= 0.5)).toBe(true);
  expect(progress.at(-1)).toBe(1);
  expect(progress).toEqual([...progress].sort((a, b) => a - b));
});

test.each([false, true])("an OBJ material dependency is refused before publication (drop: %s)", async (drop) => {
  const store = browserBlobStore({ factory });
  const before = (await store.holders()).length;
  const bytes = encoder.encode(materialFixture.obj);
  const result = await imported("material.obj", bytes, { action: "importMesh", set: true, drop, files: [new File([bytes], "material.obj")] });
  expect(result.submissions).toMatchObject([{ name: "material.obj", payload: "semio-refused:external:surface.mtl" }]);
  expect((await store.holders()).length).toBe(before);
});

test.each(logicalLineCases)("OBJ logical line boundary: $case", ({ text, statement }) => {
  expect(new OBJLoader().parse(text).children).toHaveLength(1);
  const convert = () => {
    const steps = modelGlbStepsV1("logical-line.obj", "", encoder.encode(text), MAXIMUM);
    let next = steps.next();
    while (!next.done) next = steps.next();
    return next.value;
  };
  if (statement === null) expect(new TextDecoder().decode(convert().subarray(0, 4))).toBe("glTF");
  else expect(convert).toThrow(expect.objectContaining({ statement }));
});

test("Three readers identify the OBJ material and texture dependency", () => {
  const object = new OBJLoader().parse(materialFixture.obj);
  const material = new MTLLoader().parse(materialFixture.mtl, "").materialsInfo.painted;
  expect(object).toHaveProperty("materialLibraries", ["surface.mtl"]);
  expect(material).toMatchObject({ kd: [0.2, 0.4, 0.6], map_kd: "texture.png" });
});


test("selected textured glTF retains authored clamp sampling in the preview GLB", async () => {
  const document = structuredClone(texturedSetFixture.document);
  document.samplers = [{ wrapS: 33071, wrapT: 33071 }];
  document.textures[0].sampler = 0;
  const bytes = encoder.encode(JSON.stringify(document));
  const files = [new File([bytes], "model.gltf"), ...texturedSetFixture.resources.map((resource: { path: string; bytes: number[] }) => new File([Uint8Array.from(resource.bytes)], resource.path))];
  const result = await imported("model.gltf", bytes, { action: "importMesh", files, set: true });
  const glb = Uint8Array.from(Buffer.from(result.payload!.split(",")[1]!, "base64"));
  const descriptor = Object.getOwnPropertyDescriptor(globalThis, "self");
  Object.defineProperty(globalThis, "self", { value: globalThis, configurable: true });
  const loader = new GLTFLoader();
  loader.register((parser) => {
    (parser as unknown as { textureLoader: unknown }).textureLoader = { load: (_url: string, done: (texture: Texture) => void) => done(new Texture()) };
    return { name: "test-texture" };
  });
  try {
    const parsed = await loader.parseAsync(glb.buffer, "");
    const mesh = parsed.scene.children[0] as unknown as { material: { map: Texture }; geometry: { attributes: { uv: { array: ArrayLike<number> } } } };
    expect(mesh.material.map.wrapS).toBe(ClampToEdgeWrapping);
    expect(mesh.material.map.wrapT).toBe(ClampToEdgeWrapping);
    expect(Array.from(mesh.geometry.attributes.uv.array)).toEqual(texturedSetFixture.uv);
  } finally {
    if (descriptor) Object.defineProperty(globalThis, "self", descriptor);
    else Reflect.deleteProperty(globalThis, "self");
  }
});


test.each(["glb", "gltf"])("dual BRep roots keep their exact independent embedded bytes through %s normalization", async format => {
  const source = new Uint8Array(13 + attachmentFixture.sourceId.length + attachmentFixture.sourcePackBytes), words = new DataView(source.buffer);
  source.set(encoder.encode("SBRP")); source.set([1,1,1],4); words.setUint16(7,attachmentFixture.sourceId.length,true); words.setUint32(9,attachmentFixture.sourcePackBytes,true); source.set(encoder.encode(attachmentFixture.sourceId),13);
  const topology = encoder.encode(attachmentFixture.topology);
  const binary = new Uint8Array(36 + source.length + topology.length);
  binary.set(source,36); binary.set(topology,36+source.length);
  const document = { asset: { version: "2.0" }, meshes: [{ primitives: [{ attributes: { POSITION: 0 } }] }], accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3" }], bufferViews: [{ buffer: 0, byteLength: 36 }, { buffer: 0, byteOffset: 36, byteLength: source.length }, { buffer: 0, byteOffset: 36 + source.length, byteLength: topology.length }], buffers: [{ byteLength: binary.length, ...(format === "gltf" ? { uri: `data:application/octet-stream;base64,${Buffer.from(binary).toString("base64")}` } : {}) }], extensionsUsed: ["SEMIO_brep","SEMIO_brep_topology"], extensions: { SEMIO_brep: { bufferView: 1 }, SEMIO_brep_topology: { bufferView: 2 } } };
  const input = (doc: typeof document, data: Uint8Array): Uint8Array<ArrayBuffer> => {
    if (format === "gltf") return encoder.encode(JSON.stringify(doc));
    const json=encoder.encode(JSON.stringify(doc)), head=Math.ceil(json.length/4)*4, tail=Math.ceil(data.length/4)*4, bytes=new Uint8Array(28+head+tail), view=new DataView(bytes.buffer);
    bytes.set(encoder.encode("glTF")); view.setUint32(4,2,true); view.setUint32(8,bytes.length,true); view.setUint32(12,head,true); bytes.set(encoder.encode("JSON"),16); bytes.fill(32,20,20+head); bytes.set(json,20); view.setUint32(20+head,tail,true); bytes.set(encoder.encode("BIN\0"),24+head); bytes.set(data,28+head); return bytes;
  };
  const convert = (doc: typeof document, data = binary) => converted(`model.${format}`,input(doc,data));
  const output = convert(document);
  if (format === "glb") expect(output).toEqual(Buffer.from(input(document,binary)));
  const parsed = await new GLTFLoader().parseAsync(Uint8Array.from(output).buffer,"");
  expect(parsed.parser.json.extensions).toEqual(document.extensions);
  expect(new Uint8Array(await parsed.parser.getDependency("bufferView",1))).toEqual(source);
  expect(new Uint8Array(await parsed.parser.getDependency("bufferView",2))).toEqual(topology);
  const sourceOnly = structuredClone(document); Reflect.deleteProperty(sourceOnly.extensions,"SEMIO_brep_topology");
  expect(convert(sourceOnly).length).toBeGreaterThan(0);
  const topologyOnly = structuredClone(document); Reflect.deleteProperty(topologyOnly.extensions,"SEMIO_brep");
  expect(convert(topologyOnly).length).toBeGreaterThan(0);
  const oldSource = structuredClone(sourceOnly); oldSource.bufferViews[1]!.byteLength = 3;
  expect(convert(oldSource).length).toBeGreaterThan(0);
  if (format === "gltf") {
    const separate = structuredClone(document);
    separate.buffers = [binary.subarray(0,36),source,topology].map(bytes=>({ byteLength: bytes.length, uri: `data:application/octet-stream;base64,${Buffer.from(bytes).toString("base64")}` }));
    separate.bufferViews[1] = { buffer: 1, byteOffset: 0, byteLength: source.length };
    separate.bufferViews[2] = { buffer: 2, byteOffset: 0, byteLength: topology.length };
    const packed = await new GLTFLoader().parseAsync(Uint8Array.from(convert(separate)).buffer,"");
    expect(new Uint8Array(await packed.parser.getDependency("bufferView",1))).toEqual(source);
    expect(new Uint8Array(await packed.parser.getDependency("bufferView",2))).toEqual(topology);
  }
  const alias = structuredClone(document); alias.extensions.SEMIO_brep_topology.bufferView = 1;
  expect(() => convert(alias)).toThrow();
  const overlap = structuredClone(document); overlap.bufferViews[2]!.byteOffset = 40;
  expect(() => convert(overlap)).toThrow();
  const extended = new Uint8Array(36 + source.length + attachmentFixture.topologyByteLimit + 1); extended.set(binary);
  const large = structuredClone(document); large.bufferViews[2]!.byteLength = attachmentFixture.topologyByteLimit + 1; large.buffers[0]!.byteLength = extended.length;
  if (format === "gltf") large.buffers[0]!.uri = `data:application/octet-stream;base64,${Buffer.from(extended).toString("base64")}`;
  expect(() => convert(large,extended)).toThrow();
  const legacy = structuredClone(document); legacy.bufferViews[1]!.byteLength = 3;
  expect(() => convert(legacy)).toThrow();
  const stride = structuredClone(document); Object.assign(stride.bufferViews[2]!, { byteStride: 4 });
  expect(() => convert(stride)).toThrow();
  const invalid = Uint8Array.from(binary); invalid[36+9]=0;
  const broken = structuredClone(document);
  if (format === "gltf") broken.buffers[0]!.uri = `data:application/octet-stream;base64,${Buffer.from(invalid).toString("base64")}`;
  expect(() => convert(broken, invalid)).toThrow();
});


test("Puzzle mixed picker declarations preserve non-model bytes and cancellation", async () => {
  const roots = ["🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️manifest/🦀️.rs", "🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🚀️app-assembly/🦀️.rs"];
  for (const root of roots) {
    const source = readFileSync(new URL(`../../../../../../../../../../../✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/${root}`, import.meta.url), "utf8");
    const start = source.indexOf('.command_args("importSnapshot"');
    const declaration = source.slice(start, source.indexOf('\n            })', start));
    expect(declaration).toContain('ActionArgDef::text("fileValidateGlb"');
  }
  const zip = Uint8Array.from([80, 75, 3, 4, 1, 2, 3]);
  const ordinary = await imported("puzzle.zip", zip, { action: "importSnapshot", validate: true });
  expect(Buffer.from(ordinary.payload!.split(",")[1]!, "base64")).toEqual(Buffer.from(zip));
  const abort = new AbortController(); abort.abort();
  const cancelled = await imported("model.glb", glb(300), { action: "importSnapshot", validate: true, signal: abort });
  expect(cancelled.chunks).toBe(0);
});

test.each(["glb","gltf"])("assembly BRep view custody survives %s normalization and rejects invalid ownership", async format => {
  const source = new Uint8Array(15); source.set(encoder.encode("SBRP")); source.set([1,1,1],4); const header=new DataView(source.buffer); header.setUint16(7,1,true); header.setUint32(9,1,true); source.set(encoder.encode(assemblyFixture.sourceId),13); source.set(assemblyFixture.pack,14);
  const topology=encoder.encode(JSON.stringify(assemblyFixture.topology));
  const binary=new Uint8Array(36+source.length+2*topology.length); binary.set(source,36); binary.set(topology,36+source.length); binary.set(topology,36+source.length+topology.length);
  const dataUri=(bytes:Uint8Array)=>`data:application/octet-stream;base64,${Buffer.from(bytes).toString("base64")}`;
  const document={asset:{version:"2.0"}, scene:0, scenes:[{nodes:[0,1]}], nodes:[{mesh:0},{mesh:0}], meshes:[{primitives:[{attributes:{POSITION:0}}]}], accessors:[{bufferView:0,componentType:5126,count:3,type:"VEC3"}], bufferViews:[{buffer:0,byteOffset:0,byteLength:36},{buffer:0,byteOffset:36,byteLength:source.length},{buffer:0,byteOffset:36+source.length,byteLength:topology.length},{buffer:0,byteOffset:36+source.length+topology.length,byteLength:topology.length}], buffers:[{byteLength:binary.length,...(format==="gltf"?{uri:dataUri(binary)}:{})}], extensionsUsed:["SEMIO_brep_assembly"], extensions:{SEMIO_brep_assembly:{parts:structuredClone(assemblyFixture.parts)}}};
  const input=(doc:typeof document,data:Uint8Array):Uint8Array<ArrayBuffer>=>{
    if(format==="gltf") return encoder.encode(JSON.stringify(doc));
    const json=encoder.encode(JSON.stringify(doc)),head=Math.ceil(json.length/4)*4,tail=Math.ceil(data.length/4)*4,bytes=new Uint8Array(28+head+tail),view=new DataView(bytes.buffer);
    bytes.set(encoder.encode("glTF")); view.setUint32(4,2,true); view.setUint32(8,bytes.length,true); view.setUint32(12,head,true); bytes.set(encoder.encode("JSON"),16); bytes.fill(32,20,20+head); bytes.set(json,20); view.setUint32(20+head,tail,true); bytes.set(encoder.encode("BIN\0"),24+head); bytes.set(data,28+head); return bytes;
  };
  const convert=(doc:typeof document,data=binary)=>converted(`assembly.${format}`,input(doc,data));
  const result=convert(document); if(format==="glb") expect(result).toEqual(Buffer.from(input(document,binary)));
  const parsed=await new GLTFLoader().parseAsync(Uint8Array.from(result).buffer,"");
  expect(parsed.parser.json.extensions).toEqual(document.extensions);
  expect(new Uint8Array(await parsed.parser.getDependency("bufferView",1))).toEqual(source);
  expect(new Uint8Array(await parsed.parser.getDependency("bufferView",2))).toEqual(topology);
  if (format==="gltf") {
    const separate=structuredClone(document), chunks=[binary.subarray(0,36),source,topology,topology];
    separate.buffers=chunks.map(bytes=>({byteLength:bytes.length,uri:dataUri(bytes)}));
    separate.bufferViews=chunks.map((bytes,buffer)=>({buffer,byteOffset:0,byteLength:bytes.length}));
    const packed=await new GLTFLoader().parseAsync(Uint8Array.from(convert(separate)).buffer,"");
    expect(new Uint8Array(await packed.parser.getDependency("bufferView",1))).toEqual(source);
    expect(new Uint8Array(await packed.parser.getDependency("bufferView",3))).toEqual(topology);
  }
  const missing=structuredClone(document); missing.extensions.SEMIO_brep_assembly.parts[1]!.node=5; expect(()=>convert(missing)).toThrow();
  if (format === "glb") {
    const valid = input(document, binary), picked = await imported("assembly.glb", valid, { action: "importSnapshot", validate: true });
    expect(Buffer.from(picked.payload!.split(",")[1]!, "base64")).toEqual(Buffer.from(valid));
    const refused = await imported("assembly.glb", input(missing, binary), { action: "importSnapshot", validate: true });
    expect(refused.chunks).toBe(0);
    expect(refused.notify).toHaveBeenCalled();
    const disguised = await imported("puzzle.json", input(missing, binary), { action: "importSnapshot", validate: true });
    expect(disguised.chunks).toBe(0);
    const json = encoder.encode("{\"objects\":[]}");
    const ordinary = await imported("puzzle.json", json, { action: "importSnapshot", validate: true });
    expect(Buffer.from(ordinary.payload!.split(",")[1]!, "base64")).toEqual(Buffer.from(json));
  }
  const overlap=structuredClone(document); overlap.bufferViews[3]!.byteOffset=36+source.length; expect(()=>convert(overlap)).toThrow();
  const nested=structuredClone(document); nested.scenes[0]!.nodes=[0]; Object.assign(nested.nodes[0]!,{children:[1]}); expect(()=>convert(nested)).toThrow();
  const mixed=structuredClone(document); Object.assign(mixed.extensions,{SEMIO_brep:{bufferView:1}}); expect(()=>convert(mixed)).toThrow();
  const stride=structuredClone(document); Object.assign(stride.bufferViews[2]!,{byteStride:4}); expect(()=>convert(stride)).toThrow();
  const zeroStride=structuredClone(document); Object.assign(zeroStride.bufferViews[2]!,{byteStride:0}); expect(()=>convert(zeroStride)).toThrow();
  const missingBuffer=structuredClone(document); Reflect.deleteProperty(missingBuffer.bufferViews[2]!,"buffer"); expect(()=>convert(missingBuffer)).toThrow();
  const duplicate=structuredClone(document); duplicate.extensions.SEMIO_brep_assembly.parts[1]!.topologyBufferView=2; expect(()=>convert(duplicate)).toThrow();
  const corrupt=Uint8Array.from(binary); corrupt[36+source.length]=0;
  const bad=structuredClone(document); if(format==="gltf") bad.buffers[0]!.uri=dataUri(corrupt); expect(()=>convert(bad,corrupt)).toThrow();
  const invalid=Uint8Array.from(binary); invalid[36]=0;
  const malformed=structuredClone(document); if(format==="gltf") malformed.buffers[0]!.uri=dataUri(invalid); expect(()=>convert(malformed,invalid)).toThrow();
});
