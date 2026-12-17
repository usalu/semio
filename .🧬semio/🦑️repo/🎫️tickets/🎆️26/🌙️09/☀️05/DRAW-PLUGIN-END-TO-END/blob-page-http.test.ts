import { afterAll, beforeAll, expect, test } from "bun:test";
import { createServer, type IncomingMessage, type ServerResponse } from "node:http";
import { mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { once } from "node:events";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";
import { blake3Hex } from "@semio-tech/framework-hash";
import { decodePackValue, decodePackWire, encodePackValue } from "@semio-tech/framework/packs";
import { encodeDocumentArchiveBytes, decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { createActorInputWireV1 } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/📨️actor-input-wire/🟦️.ts";
import law from "./blob-page-http-contract.json";

const workspace = new URL("../../../../../../../", import.meta.url);
const { semioBlobVitePlugin } = await import(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🫧️blob-vite-plugin/🟦️.ts", workspace).href);
const { writePagedBlob, readPagedBlob, beginBlobPagePublication } = await import(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️blob/📄️pages/🟦️.ts", workspace).href);
const { browserBlobPageStore } = await import(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️blob/📄️pages/http.ts", workspace).href);
const { openBlobPageEffectOwner, openBlobPageReadOwner, openBlobPagePlanOwner, routeBlobPageHostEffect, completeBlobPagePollEffect, settleScopedBlobPageReads } = await import(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/blob-page-effect.ts", workspace).href);
const { readBlobClosure, writeBlobClosure } = await import(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️blob/📄️pages/closure.ts", workspace).href);
const { publishPortableArchive, stagePortableArchive, receivePortableArchive, openPortableArchive } = await import(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/📦️portable/🟦️.ts", workspace).href);
const { registerSnapshotBlobActor } = await import(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/snapshot-blob-owner.ts", workspace).href);
const directory = fileURLToPath(new URL("🗑️generated/blob-page-http/", import.meta.url));
const databasePath = join(directory, "pages.db");
let origin: string;
let handle: (request: IncomingMessage, response: ServerResponse, next: () => void) => void;

const server = createServer((request, response) => handle(request, response, () => {
  response.statusCode = 404;
  response.end();
}));

beforeAll(async () => {
  mkdirSync(directory, { recursive: true });
  const plugin = semioBlobVitePlugin(databasePath);
  plugin.configureServer({ middlewares: { use: (fn: typeof handle) => { handle = fn; } } });
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  const address = server.address();
  if (!address || typeof address === "string") throw Error("Blob test listener unavailable");
  origin = "http://127.0.0.1:" + address.port;
});

afterAll(async () => {
  server.close();
  if (server.listening) await once(server, "close");
  rmSync(directory, { force: true, recursive: true });
});

test("bounded page puts accept only the corresponding BLAKE3 content", async () => {
  for (const row of law.cases) {
    const bytes = Uint8Array.from({ length: row.bytes }, (_, at) => (at * 37 + row.bytes) & 255);
    const digest = row.name === "wrong-digest" ? "00".repeat(32) : blake3Hex(bytes);
    const url = new URL("/semio-blob", origin);
    url.searchParams.set("mediaType", law.mediaType);
    url.searchParams.set("hash", digest);
    const response = await fetch(url, { method: "PUT", body: bytes });
    expect(response.status, row.name).toBe(row.expectedStatus);
    if (!response.ok) continue;
    expect(await response.json()).toEqual({ hash: digest });
    const read = await fetch(new URL("/semio-blob/" + digest + "?page=1", origin));
    expect(read.status).toBe(200);
    expect(new Uint8Array(await read.arrayBuffer())).toEqual(bytes);
  }
  expect((await fetch(new URL("/semio-blob/" + "00".repeat(32) + "?page=1", origin))).status).toBe(404);
});

test("a fresh browser page store replays the committed chain from SQLite", async () => {
  const signal = new AbortController().signal;
  const bytes = Uint8Array.from({ length: 200000 }, (_, at) => at * 101 + (at >>> 8));
  const reference = await writePagedBlob({ size: bytes.length, current: () => true, async read(offset: number, length: number) {
    return bytes.subarray(offset, offset + length);
  } }, browserBlobPageStore(origin), signal);
  const reopened = browserBlobPageStore(origin);
  const restored = new Uint8Array(bytes.length);
  let pages = 0;
  await readPagedBlob(reference, reopened, signal, async (offset: number, page: Uint8Array) => {
    restored.set(page, offset);
    pages++;
  });
  expect(restored).toEqual(bytes);
  expect(pages).toBe(reference.pages);
  const nativeOracle = new Database(databasePath, { readonly: true });
  try {
    expect(nativeOracle.query("SELECT hash, media_type, size, length(bytes) AS physical FROM blob WHERE hash=?").get(reference.root)).toEqual({
      hash: reference.root, media_type: law.mediaType, size: law.maximumPageBytes, physical: law.maximumPageBytes,
    });
  } finally { nativeOracle.close(); }
  const interrupted = new AbortController();
  interrupted.abort(new Error("cancelled"));
  await expect(reopened.get(reference.root, interrupted.signal)).rejects.toThrow("cancelled");
});

test("publication releases its root only after every matching durable page receipt", async () => {
  const size = 200000;
  const bytes = Uint8Array.from({ length: size }, (_, at) => at * 71 + (at >>> 8));
  const encoded: { hash: string; page: Uint8Array }[] = [];
  const control = new AbortController();
  const reference = await writePagedBlob({
    size, current: () => true, async read(offset: number, length: number) { return bytes.subarray(offset, offset + length); },
  }, {
    async put(hash: string, page: Uint8Array) { encoded.push({ hash, page }); },
    async get() { return undefined; },
  }, control.signal);
  const stored = browserBlobPageStore(origin);
  let current = true;
  const publication = beginBlobPagePublication(size, stored, control.signal, () => current);
  expect(publication.reference()).toBeUndefined();
  await expect(publication.accept(encoded[1]!.hash, encoded[1]!.page)).rejects.toThrow("Unexpected blob page");
  const first = encoded[0]!;
  const receipt = await publication.accept(first.hash, first.page);
  expect(await publication.accept(first.hash, first.page)).toEqual(receipt);
  for (const { hash, page } of encoded.slice(1)) {
    expect(publication.reference()).toBeUndefined();
    await publication.accept(hash, page);
  }
  expect(publication.reference()).toEqual(reference);
  current = false;
  expect(publication.reference()).toBeUndefined();
  await expect(publication.accept(first.hash, first.page)).rejects.toThrow("Blob page publication lost its owner");
});

test("cancelled or stale storage completion cannot reveal an image root", async () => {
  const size = 0;
  let content: { hash: string; page: Uint8Array } | undefined;
  const control = new AbortController();
  await writePagedBlob({ size, current: () => true, async read() { return new Uint8Array(); } }, {
    async put(hash: string, page: Uint8Array) { content = { hash, page }; },
    async get() { return undefined; },
  }, control.signal);
  let finish: (() => void) | undefined;
  const storage = {
    put: () => new Promise<void>(resolve => { finish = resolve; }),
    async get() { return undefined; },
  };
  const publication = beginBlobPagePublication(size, storage, control.signal, () => true);
  const committing = publication.accept(content!.hash, content!.page);
  expect(publication.reference()).toBeUndefined();
  await expect(publication.accept(content!.hash, content!.page)).rejects.toThrow("Blob page publication is busy");
  control.abort(new Error("cancelled"));
  finish!();
  await expect(committing).rejects.toThrow("cancelled");
  expect(publication.reference()).toBeUndefined();
});

test("the browser host effect returns a matching receipt only to the scoped actor", async () => {
  const size = 80000;
  const bytes = Uint8Array.from({ length: size }, (_, at) => at * 71 + (at >>> 8));
  const content: { hash: string; page: Uint8Array }[] = [];
  const control = new AbortController();
  const expected = await writePagedBlob({
    size, current: () => true, async read(offset: number, length: number) { return bytes.subarray(offset, offset + length); },
  }, {
    async put(hash: string, page: Uint8Array) { content.push({ hash, page }); },
    async get() { return undefined; },
  }, control.signal);
  const scope = openBlobPageEffectOwner("draw#1", () => true, browserBlobPageStore(origin));
  try {
    const mediaType = Uint8Array.from(Buffer.from(law.blobWriteMediaTypePackHex, "hex"));
    expect(encodePackValue({ class: "data", form: "value" })).toEqual(mediaType);
    const params = (bytes: Uint8Array) => ({ bytes, mediaType });
    await expect(routeBlobPageHostEffect("other#1", "blob-write", params(content[0]!.page), control.signal)).rejects.toThrow("no owner");
    for (const [at, { hash, page }] of content.entries()) {
      const result = await routeBlobPageHostEffect("draw#1", "blob-write", params(page), control.signal);
      expect(result.tag).toBe("ok");
      expect(JSON.parse(new TextDecoder().decode(result.val))).toEqual({ index: content.length - at - 1, hash });
    }
    expect(scope.reference()).toEqual(expected);
  } finally { scope.release(); }
  await expect(routeBlobPageHostEffect("draw#1", "blob-write", { bytes: content[0]!.page }, control.signal)).rejects.toThrow("no owner");
});

test("a same-length source replacement cannot publish a mixed-version blob", async () => {
  const size = 80000;
  let generation = 1;
  let persisted = 0;
  const signal = new AbortController().signal;
  await expect(writePagedBlob({
    size, current: () => generation === 1,
    async read(_offset: number, length: number) { return new Uint8Array(length); },
  }, {
    async put() { persisted++; generation++; },
    async get() { return undefined; },
  }, signal)).rejects.toThrow("Blob source changed");
  expect(persisted).toBe(1);
});

test("poll-backed guest writes receive the same request-id completion as the asynchronous port", async () => {
  const size = 0;
  let page: Uint8Array | undefined;
  const control = new AbortController();
  const expected = await writePagedBlob({ size, current: () => true, async read() { return new Uint8Array(); } }, {
    async put(_hash: string, offered: Uint8Array) { page = offered; },
    async get() { return undefined; },
  }, control.signal);
  const scope = openBlobPageEffectOwner("draw#2", () => true, browserBlobPageStore(origin));
  try {
    const params = { bytes: Array.from(page!), mediaType: Array.from(Buffer.from(law.blobWriteMediaTypePackHex, "hex")) };
    const effect = { tag: "blob-write", val: { req: 17n, params } };
    const reply = await completeBlobPagePollEffect("draw#2", effect, scope.signal);
    expect(reply.kind).toBe("completed");
    expect(reply.payload.req).toBe(17n);
    expect(reply.payload.outcome.tag).toBe("ok");
    expect(JSON.parse(new TextDecoder().decode(Uint8Array.from(reply.payload.outcome.val)))).toEqual({ index: 0, hash: expected.root });
    const foreign = await completeBlobPagePollEffect("draw#3", effect, scope.signal);
    expect(foreign.payload.outcome.tag).toBe("fault");
  } finally { scope.release(); }
});

test("the native closure imports and reexports byte-for-byte through the browser CAS", async () => {
  const blob = new Uint8Array(await Bun.file(new URL("🗑️generated/blob-closure.bin", import.meta.url)).arrayBuffer());
  const store = browserBlobPageStore(origin);
  const control = new AbortController();
  const window = (bytes: Uint8Array) => ({
    size: bytes.length, current: () => true,
    async read(offset: number, length: number) { return bytes.subarray(offset, offset + length); },
  });
  const progress: number[] = [];
  const roots = await readBlobClosure(window(blob), store, control.signal, (completed: number) => progress.push(completed));
  expect(roots).toHaveLength(1);
  expect(roots[0]!.size).toBe(200000);
  expect(roots[0]!.pages).toBe(4);
  expect(progress.at(-1)).toBe(200000);
  const chunks: Uint8Array[] = [];
  await writeBlobClosure(roots, store, control.signal, async (chunk: Uint8Array) => { chunks.push(chunk); });
  expect(Buffer.concat(chunks)).toEqual(Buffer.from(blob));
  await expect(readBlobClosure(window(blob.subarray(0, blob.length - 1)), store, control.signal)).rejects.toThrow("Truncated blob closure");
  const corrupt = blob.slice();
  corrupt[corrupt.length - 1] ^= 1;
  await expect(readBlobClosure(window(corrupt), store, control.signal)).rejects.toThrow("blob page");
  const interrupted = new AbortController();
  await expect(readBlobClosure(window(blob), store, interrupted.signal, () => interrupted.abort(new Error("cancelled")))).rejects.toThrow("cancelled");
});

test("a conflicting durable row cannot acknowledge a new page receipt", async () => {
  const size = 0;
  let content: { hash: string; page: Uint8Array } | undefined;
  const control = new AbortController();
  await writePagedBlob({ size, current: () => true, async read() { return new Uint8Array(); } }, {
    async put(hash: string, page: Uint8Array) { content = { hash, page }; },
    async get() { return undefined; },
  }, control.signal);
  const { hash, page } = content!;
  const store = browserBlobPageStore(origin);
  await store.put(hash, page, control.signal);
  const database = new Database(databasePath);
  try {
    database.query("UPDATE blob SET bytes=? WHERE hash=?").run(new Uint8Array(page.length), hash);
    await expect(store.put(hash, page, control.signal)).rejects.toThrow("409");
    await expect(store.get(hash, control.signal)).rejects.toThrow("422");
  } finally { database.close(); }
});

test("portable archive reopens its authenticated closure before releasing the canonical archive", async () => {
  const carrier = encodeDocumentArchiveBytes({ parent_pack: [1, 0, 7, 0, 5], parent_spr: [2, 4], members: [] });
  const source = (bytes: Uint8Array) => ({
    size: bytes.length, current: () => true,
    async read(offset: number, length: number) { return bytes.subarray(offset, offset + length); },
  });
  const control = new AbortController();
  const store = browserBlobPageStore(origin);
  const reference = await writePagedBlob(source(new Uint8Array(66000).fill(42)), store, control.signal);
  const second = await writePagedBlob(source(new Uint8Array(100).fill(81)), store, control.signal);
  const staged: Uint8Array[] = [];
  await expect(stagePortableArchive(source(carrier), [reference, reference], store, control.signal,
    async (chunk: Uint8Array) => { staged.push(chunk); })).rejects.toThrow("Duplicate blob closure root");
  expect(staged).toEqual([]);
  await stagePortableArchive(source(carrier), [reference, second], store, control.signal, async (chunk: Uint8Array) => { staged.push(chunk); });
  const packed = Buffer.concat(staged);
  expect(packed.subarray(0, 8).toString()).toBe("SEMIOAP1");
  expect(packed.readBigUInt64BE(8)).toBe(BigInt(carrier.length));
  expect(packed.readBigUInt64BE(16)).toBe(BigInt(packed.length - 24 - carrier.length));
  const reads: { offset: number; length: number }[] = [];
  let active = true;
  const opened = await openPortableArchive({
    size: packed.length, current: () => active,
    async read(offset: number, length: number) {
      reads.push({ offset, length });
      return packed.subarray(offset, offset + length);
    },
  }, control.signal);
  expect(reads).toEqual([{ offset: 0, length: 24 }]);
  expect(await opened.canonical.read(0, opened.canonical.size, control.signal)).toEqual(carrier);
  expect(reads).toEqual([{ offset: 0, length: 24 }, { offset: 24, length: carrier.length }]);
  active = false;
  await expect(opened.restoreAuthorizedClosure([reference, second], store, control.signal)).rejects.toThrow("Portable archive source changed");
  let inspected = 0;
  const aperture = await receivePortableArchive(source(packed), store, control.signal, async (archive: import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️blob/📄️pages/🟦️.ts").PagedBlobSource, signal: AbortSignal) => {
    inspected++;
    const captured = await archive.read(0, archive.size, signal);
    expect(captured).toEqual(carrier);
    expect(Array.from(decodeDocumentArchiveBytes(captured).parent_pack)).toEqual([1, 0, 7, 0, 5]);
    return [reference, second];
  });
  expect(inspected).toBe(1);
  expect(aperture.blobRoots).toEqual([reference, second]);
  expect(await aperture.read(0, aperture.size, control.signal)).toEqual(carrier);
  await expect(receivePortableArchive(source(packed), store, control.signal, async () => [])).rejects.toThrow("Unexpected blob closure root");
  await expect(receivePortableArchive(source(packed), store, control.signal, async () => [second, reference])).rejects.toThrow("Unexpected blob closure root");
  await expect(receivePortableArchive(source(packed.subarray(0, -1)), store, control.signal, async () => [reference, second])).rejects.toThrow("portable archive extent");
});


test("scoped actor replay borrows only the authorized ordered chain", async () => {
  const store = browserBlobPageStore(origin);
  const controller = new AbortController();
  const raw = Uint8Array.from({ length: law.restore.size }, (_, index) => index % 251);
  const produced: { hash: string; page: Uint8Array }[] = [];
  const reference = await writePagedBlob({ size: raw.length, current: () => true,
    async read(offset: number, length: number) { return raw.subarray(offset, offset + length); },
  }, {
    async put(hash: string, page: Uint8Array, signal: AbortSignal) {
      produced.unshift({ hash, page });
      await store.put(hash, page, signal);
    },
    get: store.get,
  }, controller.signal);
  const outside = await writePagedBlob({ size: law.restore.unauthorizedSize, current: () => true,
    async read() { return new Uint8Array(law.restore.unauthorizedSize).fill(17); },
  }, store, controller.signal);
  expect(reference.pages).toBe(law.restore.pages);
  let current = true;
  const owner = openBlobPageReadOwner("archive-reader", [reference], () => current, store, controller.signal);
  const read = (hash: string, actor = "archive-reader") => routeBlobPageHostEffect(actor, "blob-load", { hash }, controller.signal);
  const req = 41n;
  try {
    await expect(read(reference.root, "other-actor")).rejects.toThrow("no owner");
    await expect(read(outside.root)).rejects.toThrow("Unexpected blob page");
    const rejected = await completeBlobPagePollEffect("archive-reader",
      { tag: "blob-load", val: { req, params: { hash: outside.root } } }, controller.signal);
    expect(rejected.payload.outcome.tag).toBe("fault");
    expect(decodePackWire(Uint8Array.from(rejected.payload.outcome.val))).toEqual({
      retainedProgress: { copiedItems: 0, copiedBytes: 0, retainedCapacityBytes: 0, releasedBytes: 0 },
      origin: "os", severity: "error", code: "raster.blob-page-read", message: "Unexpected blob page read", retryable: false,
    });
    await expect(read(produced[1]!.hash)).rejects.toThrow("Unexpected blob page");
    const first = produced[0]!;
    expect(await read(first.hash)).toEqual({ tag: "ok", val: first.page });
    expect(await read(first.hash)).toEqual({ tag: "ok", val: first.page });
    const second = produced[1]!;
    const effect = { tag: "blob-load", val: { req, params: { hash: second.hash } } };
    const unrelated = { tag: "publish", val: {} };
    const effects = [unrelated, effect];
    const foreign = await settleScopedBlobPageReads("other-actor", effects);
    expect(foreign.effects).toBe(effects);
    expect(foreign.completions).toEqual([]);
    const settled = await settleScopedBlobPageReads("archive-reader", effects);
    expect(settled.effects).toEqual([unrelated]);
    expect(settled.completions).toEqual([{ kind: "completed", payload: { req, outcome: { tag: "ok", val: second.page } } }]);
    const wire = createActorInputWireV1();
    const completion = settled.completions[0]!;
    const packet = wire.encode(wire.event({ tag: completion.kind, val: completion.payload }));
    expect(packet.byteLength).toBeLessThan(second.page.byteLength + 128);
    expect(await read(produced[2]!.hash)).toEqual({ tag: "ok", val: produced[2]!.page });
    await expect(read(first.hash)).rejects.toThrow("Unexpected blob page");
    current = false;
    await expect(read(produced[2]!.hash)).rejects.toThrow("no owner");
  } finally { owner.release(); }
});

test("only an admitted archive operation can deliver its plan and read the authorized blob", async () => {
  const store = browserBlobPageStore(origin);
  const control = new AbortController();
  const raw = Uint8Array.of(71, 13);
  const reference = await writePagedBlob({ size: raw.length, current: () => true, async read() { return raw; } }, store, control.signal);
  let current = true;
  let received: readonly unknown[] | undefined;
  const owner = openBlobPagePlanOwner("planned-archive", () => current, async (roots: readonly unknown[]) => { received = roots; }, store, control.signal);
  const plan = (req: bigint, packet: unknown) => ({ tag: "invoke-extension", val: { req, params: {
    extensionId: "semio.framework", capability: "document-archive.blob-plan", payload: new TextEncoder().encode(JSON.stringify(packet)),
  } } });
  const read = { tag: "blob-load", val: { req: 27n, params: { hash: reference.root } } };
  const entry = { kind: "root", operation: 44, ordinal: 0, root: reference.root, size: reference.size, pages: reference.pages };
  const drained = async (effect: ReturnType<typeof plan> | typeof read) => (await settleScopedBlobPageReads("planned-archive", [effect])).completions[0];
  try {
    expect((await drained(plan(25n, entry)))?.payload.outcome.tag).toBe("fault");
    owner.bindOperation(44);
    expect((await drained(read))?.payload.outcome.tag).toBe("fault");
    expect((await drained(plan(25n, entry)))?.payload).toEqual({ req: 25n, outcome: { tag: "ok", val: [] } });
    expect(received).toBeUndefined();
    expect((await drained(plan(26n, { kind: "complete", operation: 44, roots: 1 })))?.payload.outcome.tag).toBe("ok");
    expect(received).toEqual([reference]);
    expect(owner.complete()).toBe(false);
    expect((await drained(read))?.payload.outcome.tag).toBe("ok");
    expect(owner.complete()).toBe(true);
    current = false;
    expect((await drained(read))?.payload.outcome.tag).toBe("fault");
  } finally { owner.release(); }
});


test("portable archive publication closes only a completely authenticated current stream", async () => {
  const carrier = encodeDocumentArchiveBytes({ parent_pack: [7, 9], parent_spr: [], members: [] });
  const persistentStore = browserBlobPageStore(origin);
  for (const row of law.portablePublication) {
    const control = new AbortController();
    let current = true;
    const source = {
      size: carrier.length, current: () => current,
      async read(offset: number, length: number) { return carrier.subarray(offset, offset + length); },
    };
    const reference = await writePagedBlob(source, persistentStore, control.signal);
    const store = row.mode === "missing-page" ? { ...persistentStore, get: async () => undefined } : persistentStore;
    const chunks: Uint8Array[] = [];
    const progress: [number, number][] = [];
    let closed = 0, aborted = 0;
    const publication = publishPortableArchive(source, [reference], store, control.signal, {
      async write(chunk: Uint8Array) {
        chunks.push(chunk);
        if (row.mode === "retired-during-write") current = false;
        if (row.mode === "cancelled-during-write") control.abort(new Error("Publication cancelled"));
      },
      async close() { closed++; },
      async abort() { aborted++; chunks.length = 0; },
    }, (completed: number, total: number) => progress.push([completed, total]));
    if (row.closed) {
      await publication;
      const packed = Buffer.concat(chunks);
      expect(progress.at(-1)).toEqual([packed.length, packed.length]);
      expect(progress.every(([completed, total], i) => completed <= total && completed > (progress[i - 1]?.[0] ?? 0))).toBe(true);
      expect(Number(packed.readBigUInt64BE(8) + packed.readBigUInt64BE(16)) + 24).toBe(packed.length);
    } else {
      await expect(publication).rejects.toThrow();
      expect(chunks).toHaveLength(0);
    }
    expect({ closed, aborted }).toEqual({ closed: row.closed, aborted: row.aborted });
  }
});


test("snapshot raster reads require the exact actor, an admitted root and a fresh operation", async () => {
  const shape=law.snapshotPlan;
  const store=browserBlobPageStore(origin);
  const control=new AbortController();
  const data = Uint8Array.from({ length: shape.extent }, (_, position) => shape.samples[position % shape.samples.length]!);
  const reference=await writePagedBlob({size:data.length,current:()=>true,
    async read(offset:number,length:number){return data.subarray(offset,offset+length);}},store,control.signal);
  const actor="snapshot-asset-reader";
  const foreign="snapshot-asset-foreign";
  const release=registerSnapshotBlobActor(actor,()=>true,store);
  const releaseForeign=registerSnapshotBlobActor(foreign,()=>true,store);
  const extension=(request:unknown)=>({tag:"invoke-extension",val:{req:31n,params:{
    extensionId:"semio.framework", capability:"snapshot-raster.blob-plan",payload:new TextEncoder().encode(JSON.stringify(request)),
  }}});
  const read={tag:"blob-load",val:{req:32n,params:{hash:reference.root}}};
  const command=(operation:number,kind:"root"|"complete"|"close")=>kind==="root"
    ? {kind,operation,ordinal:0,root:reference.root,size:reference.size,pages:reference.pages}
    : kind==="complete" ? {kind,operation,roots:1} : {kind,operation};
  const outcome=async (key:string,effect:ReturnType<typeof extension>|typeof read)=>
    (await settleScopedBlobPageReads(key,[effect])).completions[0]?.payload.outcome;
  const traverse = async (round: number) => {
    let digest = reference.root;
    const chunks: Uint8Array[] = [];
    for (let index = 0; index < reference.pages; index++) {
      const payload = await outcome(actor, { ...read, val: { req: read.val.req + BigInt(round * reference.pages + index), params: { hash: digest } } });
      if (payload?.tag !== "ok" || !(payload.val instanceof Uint8Array)) throw new Error("Missing authorized snapshot page");
      const bytes = Buffer.from(payload.val);
      chunks.push(bytes.subarray(56));
      digest = bytes.subarray(24, 56).toString("hex");
    }
    expect(Buffer.concat(chunks).equals(Buffer.from(data))).toBe(true);
    expect(digest).toBe("00".repeat(32));
  };

  try {
    expect((await outcome(actor,extension(command(shape.deniedOperation,"root"))))?.tag).toBe("ok");
    expect((await outcome(actor,extension(command(shape.deniedOperation,"complete"))))?.tag).toBe("fault");
    expect((await outcome(actor,extension(command(shape.deniedOperation,"close"))))?.tag).toBe("ok");
    const authorized=openBlobPageReadOwner(actor,[reference],()=>true,store,control.signal);
    await traverse(0);
    expect(authorized.complete()).toBe(true);
    authorized.release();
    expect((await outcome(foreign,extension(command(shape.currentOperation,"root"))))?.tag).toBe("ok");
    expect((await outcome(foreign,extension(command(shape.currentOperation,"complete"))))?.tag).toBe("fault");
    expect((await outcome(actor,extension(command(shape.currentOperation,"root"))))?.tag).toBe("ok");
    expect((await outcome(actor,extension(command(shape.currentOperation,"complete"))))?.tag).toBe("ok");
    const unknownPage = { ...read, val: { ...read.val, params: { hash: "00".repeat(32) } } };
    expect((await outcome(actor, unknownPage))?.tag).toBe("fault");
    expect((await outcome(actor, extension(command(shape.currentOperation + 1, "close"))))?.tag).toBe("fault");
    for (let traversal = 0; traversal < shape.traversals; traversal++) await traverse(traversal + 1);
    expect((await outcome(actor,extension(command(shape.currentOperation,"close"))))?.tag).toBe("ok");
    expect((await outcome(actor,extension(command(shape.currentOperation,"close"))))?.tag).toBe("ok");
    expect((await outcome(actor,extension(command(shape.currentOperation + 1,"close"))))?.tag).toBe("ok");
    expect((await outcome(actor,extension(command(shape.currentOperation + 1,"root"))))?.tag).toBe("fault");
    expect((await outcome(actor,extension(command(shape.currentOperation,"root"))))?.tag).toBe("fault");
    release();
    expect((await outcome(actor,extension(command(shape.currentOperation+1,"root"))))?.tag).toBe("fault");
  } finally {release();releaseForeign();}
});


test("retiring a snapshot root request allows the exact replacement while the old reply is held", async () => {
  const shape = law.snapshotPlan;
  const store = browserBlobPageStore(origin);
  const control = new AbortController();
  const raw = Uint8Array.from({ length: shape.extent }, (_, at) => shape.samples[at % shape.samples.length]!);
  const reference = await writePagedBlob({ size: raw.length, current: () => true,
    async read(offset: number, length: number) { return raw.subarray(offset, offset + length); },
  }, store, control.signal);
  const issued = Promise.withResolvers<AbortSignal>();
  const resume = Promise.withResolvers<void>();
  let block = true;
  const actor = "snapshot-raster-replacement";
  const release = registerSnapshotBlobActor(actor, () => true, {
    ...store,
    async get(hash: string, signal: AbortSignal) {
      const bytes = await store.get(hash, signal);
      if (block) {
        block = false;
        issued.resolve(signal);
        await resume.promise;
      }
      return bytes;
    },
  });
  const result = async (effect: unknown) =>
    (await settleScopedBlobPageReads(actor, [effect])).completions[0]?.payload.outcome;
  const plan = (req: bigint, packet: unknown) => result({ tag: "invoke-extension", val: { req, params: {
    extensionId: "semio.framework", capability: "snapshot-raster.blob-plan",
    payload: new TextEncoder().encode(JSON.stringify(packet)),
  } } });
  const read = (req: bigint, hash: string) => result({ tag: "blob-load", val: { req, params: { hash } } });
  const root = (operation: number) => ({ kind: "root", operation, ordinal: 0,
    root: reference.root, size: reference.size, pages: reference.pages });
  const old = shape.currentOperation;
  const replacement = old + 1;
  let previous: ReturnType<typeof read> | undefined;
  try {
    const source = openBlobPageReadOwner(actor, [reference], () => true, store, control.signal);
    try {
      let digest = reference.root;
      for (let index = 0; index < reference.pages; index++) {
        const response = await read(110n + BigInt(index), digest);
        if (response?.tag !== "ok" || !(response.val instanceof Uint8Array)) throw new Error("Missing archive page receipt");
        digest = Buffer.from(response.val).subarray(24, 56).toString("hex");
      }
      expect(source.complete()).toBe(true);
    } finally { source.release(); }
    expect((await plan(200n, root(old)))?.tag).toBe("ok");
    expect((await plan(201n, { kind: "complete", operation: old, roots: 1 }))?.tag).toBe("ok");
    previous = read(202n, reference.root);
    const signal = await issued.promise;
    expect(signal.aborted).toBe(false);
    expect((await plan(203n, root(replacement)))?.tag).toBe("fault");
    expect((await plan(204n, { kind: "close", operation: old }))?.tag).toBe("ok");
    expect(signal.aborted).toBe(true);
    expect((await plan(205n, root(replacement)))?.tag).toBe("ok");
    expect((await plan(206n, { kind: "complete", operation: replacement, roots: 1 }))?.tag).toBe("ok");
    const fresh = await read(207n, reference.root);
    if (fresh?.tag !== "ok" || !(fresh.val instanceof Uint8Array)) throw new Error("Missing replacement page receipt");
    expect(Buffer.from(fresh.val).subarray(56)).toEqual(Buffer.from(raw).subarray(0, 65480));
    resume.resolve();
    expect((await previous)?.tag).toBe("fault");
    const successor = Buffer.from(fresh.val).subarray(24, 56).toString("hex");
    const tail = await read(208n, successor);
    if (tail?.tag !== "ok" || !(tail.val instanceof Uint8Array)) throw new Error("The stale completion displaced the replacement reader");
    expect(Buffer.concat([Buffer.from(fresh.val).subarray(56), Buffer.from(tail.val).subarray(56)])).toEqual(Buffer.from(raw));
    expect((await plan(209n, { kind: "close", operation: replacement }))?.tag).toBe("ok");
  } finally {
    resume.resolve();
    await previous;
    release();
  }
});
