import { staticSitePartSizeV1 } from "../📐️policy/🟦️.ts";
import packedSchema from "../../../../🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🧬️schema/🔣️.json" with { type: "json" };
import { PACKED_LOAD_SCOPE_PREFIX, type PackedLoadCode, type PackedLoadEvent, type PackedLoadStage } from "../../../../🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/📥️loader/🟦️.ts";

/** 🛰️ The local routes of a static site, installed in the page and in every worker: documents and blobs live in IndexedDB and large program files are joined from compressed parts. No server and no service worker is involved. */

export type StaticSitePart = Readonly<{ path: string; bytes: number }>;
export type StaticSiteSplitFile = Readonly<{ path: string; type: string; encoding?: "identity"; load?: "startup" | "on-demand"; bytes: number; sha256: string; parts: readonly StaticSitePart[] }>;
export type StaticSiteManifest = Readonly<{ version: 1; release?: string; files: readonly StaticSiteSplitFile[]; entries: readonly string[]; documentStorage?: "application" }>;

export const STATIC_SITE_DATABASE = "semio-static-store";
export const STATIC_SITE_PARTS_CACHE = "semio-parts";
const LIMIT = 256 * 1024 * 1024;
const STORES = ["documents", "owners", "blobs"];

/** 🏷️ Reads the digest from the static packer's immutable part address. */
export function staticSitePartDigestV1(path: string): string | undefined {
  return /^(?:\/r\/[a-f0-9]{12})?\/semio-parts\/([a-f0-9]{64})\.gzpart$/u.exec(path)?.[1];
}

/** 🧰️ Cache entries for versioned parts share the digest across releases, while network requests keep their release path. */
export function staticSitePartCacheV1(path: string): Readonly<{ name: string; key: string }> {
  const name = path.startsWith("/r/") ? "semio-versioned-parts" : STATIC_SITE_PARTS_CACHE;
  return { name, key: path.replace(/^\/r\/[a-f0-9]{12}(?=\/semio-parts\/)/u, "") };
}

/** 🗃️ Opens the optional part cache, allowing network fallback when access is refused. */
export async function openStaticSitePartCacheV1(scope: Pick<typeof globalThis, "caches">, name: string): Promise<Cache | undefined> {
  try { return await scope.caches?.open(name); } catch { return undefined; }
}

/** 🧾️ Checks manifest authority separately from the contents of any cache entry. */
function staticSitePartDigestRequiredV1(part: StaticSitePart): string {
  const expected = staticSitePartDigestV1(part.path);
  if (!expected) throw new Error(`Invalid static site part address: ${part.path}`);
  if (!staticSitePartSizeV1(part.bytes)) throw new Error(`Invalid static site part size: ${part.path}`);
  return expected;
}

/** 🧾️ Reads a bounded part and verifies its bytes before they enter the content-addressed cache. */
export async function readStaticSitePartV1(part: StaticSitePart, response: Response, progress?: (bytes: number) => void, crypto: Crypto = globalThis.crypto, signal?: AbortSignal): Promise<Blob> {
  if (!response.ok || !response.body) throw new Error(`Static site part ${part.path} answered ${response.status} without a usable body`);
  const expected = staticSitePartDigestRequiredV1(part);
  const reader = response.body.getReader();
  let bytes = 0, body: Uint8Array;
  const cancel = (): void => { void reader.cancel(signal?.reason).catch(() => undefined); };
  signal?.addEventListener("abort", cancel, { once: true });
  try {
    if (signal?.aborted) cancel();
    signal?.throwIfAborted();
    body = new Uint8Array(part.bytes);
    for (let step = await reader.read(); !step.done; step = await reader.read()) {
      signal?.throwIfAborted();
      if (step.value.byteLength > part.bytes - bytes) {
        const error = new Error(`Static site part exceeds its declared size: ${part.path}`);
        void reader.cancel(error).catch(() => undefined);
        throw error;
      }
      body.set(step.value, bytes);
      bytes += step.value.byteLength;
      progress?.(step.value.byteLength);
    }
    signal?.throwIfAborted();
  } finally {
    signal?.removeEventListener("abort", cancel);
    reader.releaseLock();
  }
  if (bytes !== part.bytes) throw new Error(`Invalid static site part size: ${part.path}`);
  const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", body.buffer as ArrayBuffer));
  signal?.throwIfAborted();
  const hex = Array.from(digest, byte => byte.toString(16).padStart(2, "0")).join("");
  if (hex !== expected) throw new Error(`Invalid static site part checksum: ${part.path}`);
  return new Blob([body.buffer as ArrayBuffer]);
}

/** 🔎️ Validates cached bytes before reuse and discards damaged entries. */
export async function cachedStaticSitePartV1(part: StaticSitePart, cache: Cache | undefined, signal: AbortSignal, crypto: Crypto = globalThis.crypto): Promise<Response | undefined> {
  signal.throwIfAborted();
  staticSitePartDigestRequiredV1(part);
  const { key } = staticSitePartCacheV1(part.path);
  const held = await cache?.match(key).catch(() => undefined);
  signal.throwIfAborted();
  if (!held) return undefined;
  try {
    const body = await readStaticSitePartV1(part, held, undefined, crypto, signal);
    signal.throwIfAborted();
    return new Response(body, { status: held.status, statusText: held.statusText, headers: held.headers });
  } catch {
    signal.throwIfAborted();
    await cache?.delete(key).catch(() => false);
    signal.throwIfAborted();
    return undefined;
  }
}

type Scope = typeof globalThis & { __semioRoutes?: (url: URL) => boolean; __semioStaticDocumentStorage?: StaticSiteManifest["documentStorage"] };
type Row = Readonly<{ revision: number; body: Blob }>;
type Owner = Readonly<{ epoch: number; state: "reserved" | "published" | "retired" | "generic"; capability?: string; archive?: Blob }>;
type Store = Readonly<{ get<T>(store: string, key: string): Promise<T | undefined>; put(store: string, key: string, value: unknown): void; refuse(status: number): never }>;

class Refusal extends Error {
  constructor(readonly status: number) { super(`refused ${status}`); }
}

function splitRoutePath(path: string): string | undefined {
  try { return decodeURIComponent(path); } catch { return undefined; }
}

/** 🧭️ Replaces `fetch` of one page or worker so the site's own addresses are answered locally; installing twice does nothing.
 * A document is overwritten only by a context that has read or written its latest revision, so a second tab never silently destroys the first one's work (`409`). */
export function installStaticRoutesV1(site: StaticSiteManifest, scope: Scope = globalThis): void {
  if (scope.__semioRoutes) return;
  scope.__semioStaticDocumentStorage = site.documentStorage;
  const network = scope.fetch.bind(scope), seen = new Map<string, number>();
  const splitFiles = new Map<string, StaticSiteSplitFile>();
  for (const file of site.files) {
    const path = splitRoutePath(file.path);
    if (path !== undefined && !splitFiles.has(path)) splitFiles.set(path, file);
  }
  const splitFile = (pathname: string) => {
    const path = splitRoutePath(pathname);
    return path === undefined ? undefined : splitFiles.get(path);
  };
  const releases = [...new Set(site.entries.flatMap(entry => /^\/r\/([a-f0-9]{12})\//u.exec(entry)?.[1] ?? []))];
  scope.__semioRoutes = (url) => url.origin === scope.location.origin && (splitFile(url.pathname) !== undefined || releases.some(release => url.pathname.startsWith(`/r/${release}/`)));

  const empty = (status: number): Response => new Response(null, { status, headers: { "cache-control": "no-store" } });
  const bytes = (body: BodyInit, type: string): Response => new Response(body, { status: 200, headers: { "content-type": type, "cache-control": "no-store" } });
  const json = (status: number, body: unknown): Response => new Response(`${JSON.stringify(body)}\n`, { status, headers: { "content-type": "application/json", "cache-control": "no-store" } });

  const open = (): Promise<IDBDatabase> => new Promise((resolve, reject) => {
    const request = scope.indexedDB.open(STATIC_SITE_DATABASE, 1);
    request.onupgradeneeded = () => { for (const name of STORES) request.result.createObjectStore(name); };
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });

  /** 🧾️ One transaction, answered once it is durable; a thrown refusal aborts it. */
  async function transact<T>(mode: IDBTransactionMode, body: (store: Store) => Promise<T>): Promise<T> {
    const database = await open();
    try {
      return await new Promise<T>((resolve, reject) => {
        const transaction = database.transaction(STORES, mode, { durability: "strict" });
        let answer: T, complete = false, finished = false;
        const finish = () => { if (complete && finished) resolve(answer); };
        transaction.oncomplete = () => { complete = true; finish(); };
        transaction.onabort = () => reject(transaction.error ?? new DOMException("transaction aborted", "AbortError"));
        const store: Store = {
          get: <V>(name: string, key: string) => new Promise<V | undefined>((ready, fail) => {
            const request = transaction.objectStore(name).get(key);
            request.onsuccess = () => ready(request.result as V | undefined);
            request.onerror = () => fail(request.error ?? new Error("IndexedDB read failed"));
          }),
          put: (name, key, value) => void transaction.objectStore(name).put(value, key),
          refuse: status => { throw new Refusal(status); },
        };
        Promise.resolve().then(() => body(store)).then(value => { answer = value; finished = true; finish(); }, error => {
          try { transaction.abort(); } catch {}
          reject(error);
        });
      });
    } finally { database.close(); }
  }

  const unchanged = (key: string, row: Row | undefined): boolean => (seen.get(key) ?? 0) === (row?.revision ?? 0);

  async function backbone(request: Request, url: URL): Promise<Response> {
    const uri = url.searchParams.get("uri");
    if (!uri) return empty(400);
    const report = url.pathname.slice("/semio-backbone/".length);
    if (report === "aside") return request.method === "GET" ? json(200, []) : empty(405);
    if (report === "opened" || report === "failed" || report === "cancelled") return request.method === "POST" ? empty(204) : empty(405);
    const key = `${uri}\n${url.searchParams.get("documentId") ?? "studio"}`;
    const prefix = "/semio-backbone/canonical-bootstrap/";
    const action = url.pathname.startsWith(prefix) ? url.pathname.slice(prefix.length) : null;
    if (action === null && request.method === "GET") {
      const found = await transact("readonly", async store => ({ owner: await store.get<Owner>("owners", key), row: await store.get<Row>("documents", key) }));
      seen.set(key, found.row?.revision ?? 0);
      const hidden = found.owner && found.owner.state !== "generic" && found.owner.state !== "published";
      return found.row && !hidden ? bytes(found.row.body, "application/octet-stream") : empty(204);
    }
    const body = await request.blob();
    if (body.size > LIMIT) return empty(413);
    if (action === null && request.method === "PUT") {
      const revision = await transact("readwrite", async store => {
        const owner = await store.get<Owner>("owners", key), row = await store.get<Row>("documents", key);
        if (owner?.state === "reserved" || owner?.state === "published" || !unchanged(key, row)) store.refuse(409);
        const next = (row?.revision ?? 0) + 1;
        if (owner?.state === "retired") store.put("owners", key, { epoch: owner.epoch, state: "generic" });
        store.put("documents", key, { revision: next, body });
        return next;
      });
      seen.set(key, revision);
      return bytes(new Uint8Array(), "application/octet-stream");
    }
    if (action === "reserve" && request.method === "POST") {
      const capability = Array.from(scope.crypto.getRandomValues(new Uint8Array(32)), byte => byte.toString(16).padStart(2, "0")).join("");
      const epoch = await transact("readwrite", async store => {
        const owner = await store.get<Owner>("owners", key);
        if (!unchanged(key, await store.get<Row>("documents", key))) store.refuse(409);
        const next = (owner?.epoch ?? 0) + 1;
        store.put("owners", key, { epoch: next, capability, state: "reserved" });
        return next;
      });
      return json(201, { schema: "semio.backbone.canonical-bootstrap-folder-mirror-owner/v1", epoch, capability });
    }
    const steps: Record<string, string> = { stage: "PUT", publish: "POST", retire: "POST" };
    if (action === null || steps[action] !== request.method) return empty(405);
    const epoch = Number(request.headers.get("x-semio-canonical-bootstrap-epoch"));
    const capability = (request.headers.get("authorization") ?? "").replace(/^SemioFolderBootstrap /u, "");
    const revision = await transact("readwrite", async store => {
      const owner = await store.get<Owner>("owners", key);
      if (!owner || owner.epoch !== epoch || owner.capability !== capability || (action === "retire" ? owner.state !== "reserved" && owner.state !== "published" : owner.state !== "reserved")) return store.refuse(409);
      if (action === "stage") store.put("owners", key, { ...owner, archive: body });
      if (action === "retire") store.put("owners", key, { epoch, capability, state: "retired" });
      if (action !== "publish") return undefined;
      if (!owner.archive) return store.refuse(409);
      const row = await store.get<Row>("documents", key), next = (row?.revision ?? 0) + 1;
      store.put("documents", key, { revision: next, body: owner.archive });
      store.put("owners", key, { epoch, capability, state: "published" });
      return next;
    });
    if (revision !== undefined) seen.set(key, revision);
    return empty(204);
  }

  async function blob(request: Request, url: URL): Promise<Response> {
    if (request.method === "PUT") {
      const hash = url.searchParams.get("hash");
      if (!hash) return json(422, { code: "blob.hash-mismatch" });
      const body = await request.blob(), type = url.searchParams.get("mediaType") ?? "application/octet-stream";
      await transact("readwrite", async store => { if (!await store.get("blobs", hash)) store.put("blobs", hash, { type, body }); });
      return json(200, { hash });
    }
    if (request.method !== "GET") return empty(405);
    const hash = url.pathname.slice("/semio-blob/".length);
    if (!hash) return empty(400);
    const row = await transact("readonly", store => store.get<{ type: string; body: Blob }>("blobs", hash));
    return row ? bytes(row.body, row.type) : empty(404);
  }

  let cacheWriting = false;
  let cacheWaiting: { run: () => Promise<void>; signal: AbortSignal; cancel: () => void } | undefined;
  function runCachePart(task: () => Promise<void>): void {
    cacheWriting = true;
    void Promise.resolve().then(task).catch(() => undefined).finally(() => {
      const next = cacheWaiting;
      cacheWaiting = undefined;
      if (next) {
        next.signal.removeEventListener("abort", next.cancel);
        runCachePart(next.run);
      } else cacheWriting = false;
    });
  }
  function cachePart(cache: Cache, key: string, verified: Response, signal: AbortSignal): void {
    if (cacheWriting && cacheWaiting) return;
    const copy = verified.clone();
    const task = async (): Promise<void> => {
      if (signal.aborted) { void copy.body?.cancel().catch(() => undefined); return; }
      await cache.put(key, copy);
    };
    if (!cacheWriting) { runCachePart(task); return; }
    const waiting: { run: () => Promise<void>; signal: AbortSignal; cancel: () => void } = { run: task, signal, cancel: () => {
      signal.removeEventListener("abort", waiting.cancel);
      if (cacheWaiting !== waiting) return;
      cacheWaiting = undefined;
      void copy.body?.cancel().catch(() => undefined);
    } };
    cacheWaiting = waiting;
    signal.addEventListener("abort", waiting.cancel, { once: true });
    if (signal.aborted) waiting.cancel();
  }

  /** 📦️ One verified part of a split file, from the cache or else the network. */
  async function part(row: StaticSitePart, signal: AbortSignal, progress?: (bytes: number) => void): Promise<Response> {
    const { path } = row;
    const { name, key } = staticSitePartCacheV1(path);
    const cache = await openStaticSitePartCacheV1(scope, name);
    const held = await cachedStaticSitePartV1(row, cache, signal, scope.crypto);
    if (held) { progress?.(row.bytes); return held; }
    const payload = await readStaticSitePartV1(row, await network(path, { signal }), progress, scope.crypto, signal);
    signal.throwIfAborted();
    const verified = new Response(payload, { headers: { "content-type": "application/gzip" } });
    if (cache && !signal.aborted) cachePart(cache, key, verified, signal);
    return verified;
  }

  const demand = new Set<AbortController>();
  let channel: BroadcastChannel | undefined;
  const listen = (): BroadcastChannel | undefined => {
    const name = (scope as typeof globalThis & { name?: unknown }).name;
    if (channel || typeof name !== "string" || !name.startsWith(PACKED_LOAD_SCOPE_PREFIX) || name.length === PACKED_LOAD_SCOPE_PREFIX.length || typeof scope.BroadcastChannel !== "function") return channel;
    try { channel = new scope.BroadcastChannel(packedSchema.$defs.PackedSitePolicyV1.const.channel + ":" + name.slice(PACKED_LOAD_SCOPE_PREFIX.length)); } catch { return undefined; }
    channel.onmessage = event => { if (event.data?.kind === "cancel") for (const owner of demand) owner.abort(); };
    return channel;
  };

  /** 🧵️ The original file as one stream, with scoped demand progress through validated cached or network parts. */
  function joined(file: StaticSiteSplitFile, requestSignal: AbortSignal): Response {
    const cancellation = new AbortController();
    const signal = AbortSignal.any([requestSignal, cancellation.signal]);
    const progressChannel = file.load === "on-demand" ? listen() : undefined;
    const fileId = progressChannel ? file.path + "#" + scope.crypto.randomUUID() : file.path;
    const totalBytes = file.parts.reduce((sum, row) => sum + row.bytes, 0);
    let loadedBytes = 0, unpackedBytes = 0, terminal = false, reportedAt = 0;
    let lastStage: PackedLoadStage | undefined;
    const report = (stage: PackedLoadStage, code?: PackedLoadCode): void => {
      if (!progressChannel) return;
      const now = Date.now();
      if ((stage === "loading" || stage === "unpacking") && stage === lastStage && now - reportedAt < 100) return;
      lastStage = stage; reportedAt = now;
      const event: PackedLoadEvent = { kind: "load", file: fileId, stage, loadedBytes, totalBytes, unpackedBytes, sizeBytes: file.bytes, ...(code ? { code } : {}) };
      try { progressChannel.postMessage(event); } catch {}
    };
    const finish = (stage: "ready" | "failed" | "cancelled", code?: PackedLoadCode): void => {
      if (terminal) return;
      terminal = true;
      signal.removeEventListener("abort", aborted);
      demand.delete(cancellation);
      report(stage, code);
    };
    let output: ReadableStreamDefaultReader<Uint8Array> | undefined;
    const aborted = (): void => {
      finish("cancelled", "cancelled");
      void output?.cancel(signal.reason).catch(() => undefined);
    };
    if (progressChannel) {
      demand.add(cancellation);
      report("loading");
    }
    signal.addEventListener("abort", aborted, { once: true });
    if (signal.aborted) aborted();
    let index = 0, reader: ReadableStreamDefaultReader<Uint8Array> | undefined;
    const parts = new ReadableStream<Uint8Array>({
      async pull(controller) {
        for (;;) {
          signal.throwIfAborted();
          if (!reader) {
            if (index === file.parts.length) return controller.close();
            reader = (await part(file.parts[index++]!, signal, bytes => { loadedBytes += bytes; report("loading"); })).body!.getReader();
          }
          const step = await reader.read();
          signal.throwIfAborted();
          if (!step.done) return controller.enqueue(step.value);
          reader.releaseLock();
          reader = undefined;
        }
      },
      cancel(reason) {
        cancellation.abort(reason);
        return reader?.cancel(reason);
      },
    });
    const decoded = file.encoding === "identity" ? parts : parts.pipeThrough(new DecompressionStream("gzip") as unknown as ReadableWritablePair<Uint8Array, Uint8Array>);
    output = decoded.getReader();
    const body = new ReadableStream<Uint8Array>({
      async pull(controller) {
        try {
          signal.throwIfAborted();
          const step = await output!.read();
          signal.throwIfAborted();
          if (step.done) { finish("ready"); controller.close(); return; }
          unpackedBytes += step.value.byteLength;
          report("unpacking");
          controller.enqueue(step.value);
        } catch (error) {
          finish(signal.aborted ? "cancelled" : "failed", signal.aborted ? "cancelled" : "network");
          controller.error(error);
        }
      },
      cancel(reason) {
        cancellation.abort(reason);
        return output?.cancel(reason);
      },
    });
    return new Response(body, { headers: { "content-type": file.type } });
  }

  /** 🚨️ A failed local route as the answer the shell understands; a full browser store is its own status. */
  const failed = (error: unknown): Response => error instanceof Refusal ? empty(error.status) : (error as { name?: string } | null)?.name === "QuotaExceededError" ? json(507, { code: "storage.full" }) : new Response(String(error), { status: 500 });

  function local(url: URL): ((request: Request) => Promise<Response>) | undefined {
    if (url.origin !== scope.location.origin) return undefined;
    if (site.documentStorage !== "application") {
      if (url.pathname === "/semio-backbone" || url.pathname.startsWith("/semio-backbone/")) return request => backbone(request, url).catch(failed);
      if (url.pathname === "/semio-blob" || url.pathname.startsWith("/semio-blob/")) return request => blob(request, url).catch(failed);
    }
    const file = splitFile(url.pathname);
    return file ? async request => joined(file, request.signal) : undefined;
  }

  scope.fetch = ((input: RequestInfo | URL, init?: RequestInit) => {
    const url = new URL(input instanceof Request ? input.url : String(input), scope.location.href);
    const answer = local(url);
    return answer ? answer(new Request(input instanceof Request ? input : url, init)) : network(input, init);
  }) as typeof fetch;
}
