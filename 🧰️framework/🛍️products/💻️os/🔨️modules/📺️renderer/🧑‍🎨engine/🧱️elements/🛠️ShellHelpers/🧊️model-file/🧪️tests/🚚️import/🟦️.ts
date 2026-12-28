// @vitest-environment node
/** 🧪️ One picked model file of each format just below and just above the kept size goes through the real document-load effect
 * to the import command's arguments: the real read, converter and byte store over an in-repo IndexedDB double; only the
 * picker and the dispatch are stubbed. */
import { beforeAll, expect, test, vi } from "vitest";
import { readFileSync } from "node:fs";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { blake3 } from "@noble/hashes/blake3.js";
import { SHARD_COMMAND_MAXIMUM_PAGES } from "@semio-tech/framework/actor/shard-client/wire";
import { ACTOR_BYTE_PAGE_BYTES } from "@semio-tech/framework-actor/page";
import type { SignedOriginalMediaInput } from "@semio-tech/framework/browser-bundle/action-handoff";
import { parseByteFileUrl, readByteFile } from "../../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { browserBlobStore } from "../../../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../../🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { applyRequestFileOpenEffect } from "../../../../🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts";
import { retireSavedByteFilesV1 } from "../../../🗂️byte-file-import/🟦️.ts";
import { modelGlbStepsV1 } from "../../🔄️conversion/🟦️.ts";
import { MODEL_FILE_GLB_ARG, MODEL_FILE_SET_GLB_ARG, modelFileSetV1 } from "../../🟦️.ts";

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

async function imported(name: string, bytes: Uint8Array<ArrayBuffer>, options: Readonly<{ action?: string; maximum?: number; signal?: AbortController; files?: readonly File[]; set?: boolean }> = {}) {
  vi.clearAllMocks();
  const action = options.action ?? "importAsset", abort = options.signal ?? new AbortController();
  mocks.selection.mockResolvedValue(options.files ?? [new File([bytes], name)]);
  const notify = vi.fn(), release = vi.fn(), progress: number[] = [];
  const handle = { pluginId: "p", subscribeOperationCompletions: () => () => {}, subscribeOperationTerminals: () => () => {} };
  const commands = [{ id: action, args: [{ id: "fileReferenceAbove", schema: { max: ABOVE } }, { id: MODEL_FILE_GLB_ARG }, ...(options.set ? [{ id: MODEL_FILE_SET_GLB_ARG }] : [])] }];
  const session = { pluginId: "p", instanceId: 1, app: { id: "a", actions: [], windowKinds: [], commands }, viewState: { windowId: "w" } };
  const effectOwner = { inputSeq: 3, plugin: handle, session };
  const core = { openDocumentSessionsRef: { current: new Map() }, sessionWorkRef: { current: { begin: () => release } }, documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: abort.signal, progress: (value: number) => progress.push(value), finish: vi.fn() }), notifyDocumentTransfer: notify } } };
  await applyRequestFileOpenEffect({ originWindow: null, loadedPlugins: [{ handle }], isCurrentEffectOwner: () => true, resolvedTargetViewState: () => session.viewState, effect: { requestFileOpen: { accept: ".glb", readAs: "dataUrl", importAction: action, multiple: options.set ?? false, maxFileBytes: options.maximum ?? MAXIMUM } }, baseSession: session, core, applyDeferredResponse: vi.fn(async () => {}), effectOwner } as never);
  const chunks = mocks.dispatch.mock.calls.map(([, args]) => args as { name: string; payload: string });
  return { notify, release, submissions: chunks, chunks: chunks.length, progress, name: chunks[0]?.name, payload: chunks.length === 0 ? undefined : chunks.map((chunk) => chunk.payload).join("") };
}

const gltfSetFixture = JSON.parse(readFileSync(new URL("../../../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📥️import/🧪️tests/file-set.json", import.meta.url), "utf8"));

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
  vi.spyOn(resource, "arrayBuffer").mockImplementation(async () => { abort.abort(); return new ArrayBuffer(0); });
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
    return { originalMediaReceipt: { result: "accepted" } };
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
  await retireSavedByteFilesV1(foreign.attached!, async () => [hash], () => true);
  expect((await store.holders()).length).toBe(held.length + 2);

  const actual = await pickedOriginal(new File([obj(1)], "owned.obj"), { attachedDocumentId: foreign.documentId });
  expect(actual.bytes.equals(foreign.bytes)).toBe(true);
  await store.hold("browser:owner", [hash]);
  const before = await store.holders();
  await retireSavedByteFilesV1(actual.attached!, async () => [hash], () => true);
  expect((await store.holders()).length).toBe(before.length - 1);
  for (const owner of (await store.holders()).filter(holder => !held.includes(holder))) await store.acknowledge(owner);
});
