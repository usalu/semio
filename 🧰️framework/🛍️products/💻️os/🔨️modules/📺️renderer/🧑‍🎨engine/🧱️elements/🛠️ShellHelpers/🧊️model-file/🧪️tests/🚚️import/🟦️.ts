// @vitest-environment node
/** 🧪️ One picked model file of each format just below and just above the kept size goes through the real document-load effect
 * to the import command's arguments: the real read, converter and byte store over an in-repo IndexedDB double; only the
 * picker and the dispatch are stubbed. */
import { beforeAll, expect, test, vi } from "vitest";
import { parseByteFileUrl, readByteFile } from "../../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { browserBlobStore } from "../../../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../../🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { applyRequestFileOpenEffect } from "../../../../🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts";
import { modelGlbStepsV1 } from "../../🔄️conversion/🟦️.ts";
import { MODEL_FILE_GLB_ARG } from "../../🟦️.ts";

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

async function imported(name: string, bytes: Uint8Array<ArrayBuffer>, options: Readonly<{ action?: string; maximum?: number; signal?: AbortController }> = {}) {
  vi.clearAllMocks();
  const action = options.action ?? "importAsset", abort = options.signal ?? new AbortController();
  mocks.selection.mockResolvedValue([new File([bytes], name)]);
  const notify = vi.fn(), release = vi.fn(), progress: number[] = [];
  const handle = { pluginId: "p", subscribeOperationCompletions: () => () => {}, subscribeOperationTerminals: () => () => {} };
  const commands = [{ id: action, args: [{ id: "fileReferenceAbove", schema: { max: ABOVE } }, { id: MODEL_FILE_GLB_ARG }] }];
  const session = { pluginId: "p", instanceId: 1, app: { id: "a", actions: [], windowKinds: [], commands }, viewState: { windowId: "w" } };
  const effectOwner = { inputSeq: 3, plugin: handle, session };
  const core = { openDocumentSessionsRef: { current: new Map() }, sessionWorkRef: { current: { begin: () => release } }, documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: abort.signal, progress: (value: number) => progress.push(value), finish: vi.fn() }), notifyDocumentTransfer: notify } } };
  await applyRequestFileOpenEffect({ loadedPlugins: [{ handle }], isCurrentEffectOwner: () => true, resolvedTargetViewState: () => session.viewState, effect: { requestFileOpen: { accept: ".glb", readAs: "dataUrl", importAction: action, multiple: false, maxFileBytes: options.maximum ?? MAXIMUM } }, baseSession: session, core, applyDeferredResponse: vi.fn(async () => {}), effectOwner } as never);
  const chunks = mocks.dispatch.mock.calls.map(([, args]) => args as { name: string; payload: string });
  return { notify, release, chunks: chunks.length, progress, name: chunks[0]?.name, payload: chunks.length === 0 ? undefined : chunks.map((chunk) => chunk.payload).join("") };
}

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
  test(`a ${format} file just below the kept size reaches the command as it is`, async () => {
    const bytes = SIZES[format]!(false);
    expect(bytes.length).toBeLessThanOrEqual(ABOVE);
    const result = await imported(`part.${format}`, bytes);
    expect(result.name).toBe(`part.${format}`);
    expect(result.payload).toBe(`data:application/octet-stream;base64,${Buffer.from(bytes).toString("base64")}`);
    expect(result.notify).not.toHaveBeenCalled();
    expect(result.release).toHaveBeenCalledTimes(result.chunks);
  });

  test(`a ${format} file just above the kept size reaches the command as a GLB`, async () => {
    const bytes = SIZES[format]!(true);
    expect(bytes.length).toBeGreaterThan(ABOVE);
    const glbBytes = converted(`part.${format}`, bytes);
    const result = await imported(`part.${format}`, bytes);
    expect(result.name).toBe(`part.${format}`);
    if (glbBytes.length > ABOVE) expect((await keptBytes(result.payload!)).equals(glbBytes)).toBe(true);
    else expect(result.payload).toBe(`data:model/gltf-binary;base64,${glbBytes.toString("base64")}`);
    expect(result.notify).not.toHaveBeenCalled();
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
