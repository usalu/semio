/** 🗄️ The document store of the static site: a service worker that answers the shell's document and picture requests from IndexedDB, with the
 * answers of the development server (`🧱️backbone-vite-plugin`, `🫧️blob-vite-plugin`), so that everything stays in the visitor's browser. */
import { blake3Hex } from "semio:blake3";
import texts from "./texts.json";
import { declaredResponseLength, maximumPagesAssetBytes, parseRange, rangeResponse, responseLength } from "./range.mjs";
type Stored = { readonly bytes: ArrayBuffer; readonly changedAtMs: number; readonly mediaType?: string; readonly version?: number };
const worker = globalThis as unknown as { addEventListener(type: string, handler: (event: any) => void): void; skipWaiting(): Promise<void>; clients: { claim(): Promise<void> }; location: Location; navigator?: { languages?: readonly string[] } };
const documents = "documents", pictures = "pictures", noStore = { "cache-control": "no-store" };
type Connection = Readonly<{ db: IDBDatabase; seen: Map<string, number> }>;
class StorageUnavailable extends Error {}
let opened: Promise<Connection> | undefined;

/** 🧭 Shares one physical open across callers, with version observations owned by that connection. */
function database(): Promise<Connection> {
  if (opened) return opened;
  let request: IDBOpenDBRequest;
  try { request = indexedDB.open("semio-site", 1); } catch (error) { return Promise.reject(error); }
  const pending = new Promise<Connection>((resolve, reject) => {
    let refused = false;
    const release = () => { if (opened === pending) opened = undefined; };
    const unavailable = () => {
      refused = true;
      clearTimeout(timer);
      reject(new StorageUnavailable("Document store is not ready"));
    };
    const timer = setTimeout(unavailable, 4000);
    request.onblocked = unavailable;
    request.onupgradeneeded = () => {
      if (refused) { request.transaction?.abort(); return; }
      request.result.createObjectStore(documents);
      request.result.createObjectStore(pictures);
    };
    request.onsuccess = () => {
      clearTimeout(timer);
      const db = request.result;
      if (refused) { db.close(); release(); return; }
      db.onversionchange = () => { release(); db.close(); };
      db.onclose = release;
      resolve({ db, seen: new Map() });
    };
    request.onerror = () => { clearTimeout(timer); release(); reject(request.error); };
  });
  opened = pending;
  return pending;
}
const read = async (store: string, key: string, connection?: Connection) => { const { db } = connection ?? await database(); return new Promise<Stored | undefined>((resolve, reject) => { const request = db.transaction(store).objectStore(store).get(key); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); }); };
const write = async (store: string, key: string, value: Stored) => { const { db } = await database(); return new Promise<void>((resolve, reject) => { const change = db.transaction(store, "readwrite", { durability: "strict" }); change.objectStore(store).put(value, key); change.oncomplete = () => resolve(); change.onerror = change.onabort = () => reject(change.error); }); };
/** 🔏️ Replaces a document only if it is still the version this tab saw, compared and written in one transaction, so two tabs never overwrite each other. */
const replace = async (key: string, mine: string, bytes: ArrayBuffer) => { const { db, seen } = await database(); return new Promise<boolean>((resolve, reject) => { const change = db.transaction(documents, "readwrite", { durability: "strict" }), store = change.objectStore(documents), request = store.get(key); let next: number | null = null; request.onsuccess = () => { const kept = request.result as Stored | undefined; if (kept && (kept.version ?? 0) !== seen.get(mine)) return; next = (kept?.version ?? 0) + 1; store.put({ bytes, changedAtMs: Date.now(), version: next }, key); }; change.oncomplete = () => { if (next !== null) seen.set(mine, next); resolve(next !== null); }; change.onerror = change.onabort = () => reject(change.error); }); };
const refuse = (status: number, code: string) => new Response(JSON.stringify({ code }), { status, headers: { "content-type": "application/json" } });
const failed = (error: unknown) => error instanceof StorageUnavailable ? refuse(503, "storage.unavailable") : (error as { name?: string } | null)?.name === "QuotaExceededError" ? refuse(507, "storage.full") : new Response(String(error), { status: 500 });

async function documentRequest(request: Request, url: URL, client: string): Promise<Response> {
  const uri = url.searchParams.get("uri");
  if (!uri) return new Response("missing uri", { status: 400 });
  if (url.pathname !== "/semio-backbone") return new Response("no hub on this site", { status: 400 });
  const key = JSON.stringify([uri, url.searchParams.get("documentId")]);
  const mine = `${client}\n${key}`;
  if (request.method === "PUT") { if (!await replace(key, mine, await request.arrayBuffer())) return refuse(409, "document.changed"); return new Response(new Uint8Array(), { status: 200, headers: { "content-type": "application/octet-stream" } }); }
  if (request.method !== "GET" && request.method !== "HEAD") return new Response("method not allowed", { status: 405 });
  const connection = await database();
  const kept = await read(documents, key, connection);
  if (!kept) return new Response(null, { status: 204, headers: noStore });
  if (request.method === "HEAD") return new Response(null, { status: 200, headers: { ...noStore, "x-semio-changed-at-ms": String(kept.changedAtMs) } });
  connection.seen.set(mine, kept.version ?? 0);
  return new Response(kept.bytes, { status: 200, headers: { ...noStore, "content-type": "application/octet-stream" } });
}

async function pictureRequest(request: Request, url: URL): Promise<Response> {
  if (request.method === "PUT") {
    const bytes = await request.arrayBuffer(), hash = blake3Hex(new Uint8Array(bytes)), expected = url.searchParams.get("hash");
    if (expected !== null && expected !== hash) return refuse(422, "blob.hash-mismatch");
    if (!await read(pictures, hash)) await write(pictures, hash, { bytes, changedAtMs: Date.now(), mediaType: url.searchParams.get("mediaType") ?? "application/octet-stream" });
    return new Response(JSON.stringify({ hash }), { status: 200, headers: { "content-type": "application/json" } });
  }
  if (request.method !== "GET") return new Response("method not allowed", { status: 405 });
  const hash = url.pathname.slice("/semio-blob/".length);
  if (!hash) return new Response("missing hash", { status: 400 });
  const kept = await read(pictures, hash);
  return kept ? new Response(kept.bytes, { status: 200, headers: { "content-type": kept.mediaType ?? "application/octet-stream" } }) : new Response("", { status: 404 });
}

/** 🛟️ Every stored document as its raw bytes, so that one the shell cannot read can still be taken out. */
const savedPath = "/semio-documents", rawPath = `${savedPath}/raw`;
type DocumentReference = readonly [uri: string, documentId: string | null];
type SavedArchive = Readonly<{ reference: DocumentReference; size: number; changedAtMs: number }>;
const savedPageSize = 24;

function documentReference(key: IDBValidKey): DocumentReference | null {
  if (typeof key !== "string") return null;
  try {
    const value: unknown = JSON.parse(key);
    if (Array.isArray(value) && value.length === 2 && typeof value[0] === "string" && value[0].length > 0 &&
      (typeof value[1] === "string" || value[1] === null) && JSON.stringify(value) === key) return [value[0], value[1]];
  } catch {}
  return null;
}

/** 🔑 Checks for a saved copy without materializing its archive. */
async function hasSavedArchive(key?: string): Promise<boolean> {
  const { db } = await database();
  return new Promise((resolve, reject) => {
    const transaction = db.transaction(documents), store = transaction.objectStore(documents);
    transaction.onabort = () => reject(transaction.error);
    if (key !== undefined) {
      const request = store.getKey(key);
      request.onsuccess = () => resolve(request.result !== undefined);
      request.onerror = () => reject(request.error);
      return;
    }
    const request = store.openKeyCursor();
    request.onsuccess = () => {
      const cursor = request.result;
      if (!cursor || documentReference(cursor.key)) resolve(Boolean(cursor));
      else cursor.continue();
    };
    request.onerror = () => reject(request.error);
  });
}

/** 📚 Projects one page of archive metadata using a single read-only cursor. */
async function savedArchives(after: string | null): Promise<{archives: readonly SavedArchive[]; next: string | null}> {
  const { db } = await database();
  const archives: SavedArchive[] = [];
  let last: string | null = null, next: string | null = null;
  await new Promise<void>((resolve, reject) => {
    const transaction = db.transaction(documents);
    const request = transaction.objectStore(documents).openCursor(after === null ? undefined : IDBKeyRange.lowerBound(after, true));
    request.onsuccess = () => {
      const cursor = request.result;
      if (!cursor) return;
      const reference = documentReference(cursor.key);
      if (reference) {
        if (archives.length === savedPageSize) { next = last; return; }
        const stored = cursor.value as Stored | undefined;
        if (stored?.bytes instanceof ArrayBuffer) {
          archives.push({ reference, size: stored.bytes.byteLength, changedAtMs: stored.changedAtMs });
          last = cursor.key as string;
        }
      }
      cursor.continue();
    };
    request.onerror = () => reject(request.error);
    transaction.onabort = () => reject(transaction.error);
    transaction.oncomplete = () => resolve();
  });
  return { archives, next };
}
const escaped = (text: string) => text.replace(/[&<>"']/gu, character => `&#${character.charCodeAt(0)};`);

async function savedRequest(request: Request, url: URL): Promise<Response> {
  if (request.method !== "GET" && request.method !== "HEAD") return new Response("method not allowed", { status: 405 });
  if (url.pathname === rawPath) {
    const uri = url.searchParams.get("uri"), documentId = url.searchParams.get("documentId");
    if (!uri) return new Response(null, { status: 404, headers: noStore });
    const key = JSON.stringify([uri, documentId]), filename = (documentId ?? "").replace(/[^A-Za-z0-9._-]+/gu, "-") || "document";
    const headers = { ...noStore, "content-type": "application/vnd.semio.document-archive", "content-disposition": `attachment; filename="${filename}.semio-archive"` };
    if (request.method === "HEAD") return new Response(null, { status: await hasSavedArchive(key) ? 200 : 404, headers });
    const kept = await read(documents, key);
    if (!(kept?.bytes instanceof ArrayBuffer)) return new Response(null, { status: 404, headers: noStore });
    return new Response(kept.bytes, { status: 200, headers });
  }
  if (request.method === "HEAD") return new Response(null, { status: await hasSavedArchive() ? 200 : 204, headers: noStore });
  const after = url.searchParams.get("after");
  if (after !== null && !documentReference(after)) return refuse(400, "document.saved-page-invalid");
  const { archives, next } = await savedArchives(after);
  const wanted = (worker.navigator?.languages ?? []).map(language => language.slice(0, 2).toLowerCase()).find(language => language === "en" || language === "de") as "en" | "de" | undefined;
  const languages = wanted ? [wanted] : ["en", "de"] as const, copy = texts.download, joined = (text: Record<"en" | "de", string>) => escaped(languages.map(language => text[language]).join(" · "));
  const rows = archives.map(({ reference: [uri, documentId], changedAtMs, size }) => {
    const query = new URLSearchParams(documentId === null ? { uri } : { uri, documentId });
    const changedAt = new Date(changedAtMs);
    const when = Number.isFinite(changedAt.getTime()) ? ` <time datetime="${changedAt.toISOString()}">${changedAt.toISOString()}</time>` : "";
    return `<li><a href="${escaped(`${rawPath}?${query}`)}" download>${joined(copy.item)}: ${escaped(documentId ?? uri)}</a>${when} (${size} B)</li>`;
  });
  const links = [
    after !== null ? `<a href="${savedPath}">${joined(copy.first)}</a>` : "",
    next !== null ? `<a href="${escaped(`${savedPath}?${new URLSearchParams({ after: next })}`)}" rel="next">${joined(copy.next)}</a>` : "",
  ].filter(Boolean);
  const page = `<!doctype html><html${wanted ? ` lang="${wanted}"` : ""}><meta charset="utf-8"><meta name="viewport" content="width=device-width"><meta name="color-scheme" content="light dark"><title>${joined(copy.title)}</title><main><h1>${joined(copy.title)}</h1>${languages.map(language => `<p lang="${language}">${escaped(copy.explain[language])}</p>`).join("")}${rows.length ? `<ul>${rows.join("")}</ul>` : `<p>${joined(copy.none)}</p>`}${links.length ? `<nav>${links.join(" · ")}</nav>` : ""}</main></html>`;
  return new Response(page, { status: 200, headers: { ...noStore, "content-type": "text/html; charset=utf-8" } });
}

/** 🧊️ The files of the deployments, kept in the browser for ever: a path below a hashed folder has one content, so the host is not asked again. Large files are kept by their
 * content digest, so an unchanged component or engine is not fetched again after a new deployment. */
declare const SEMIO_RELEASE: { readonly trees: readonly string[]; readonly large: Readonly<Record<string, string>>; readonly aliases?: Readonly<Record<string, string>> } | undefined;
const released: { readonly trees: readonly string[]; readonly large: Readonly<Record<string, string>>; readonly aliases?: Readonly<Record<string, string>> } = typeof SEMIO_RELEASE === "undefined" ? { trees: [], large: {} } : SEMIO_RELEASE;
const releaseCache = "semio-site-release", byContent = "/semio-release/";
const releaseKey = (path: string) => (/^[a-f0-9]{64}$/u.test(released.large[path] ?? "") ? `${byContent}${released.large[path]}` : released.trees.some(tree => path.startsWith(tree)) ? path : null);
/** 🚦 Decodes a published URL path and rejects malformed percent escapes. */
function releasePath(pathname: string): string | null {
  try { return decodeURIComponent(pathname); }
  catch { return null; }
}
const storing = new Map<string, Promise<void>>();

/** ⏳ Keeps optional release-cache work from holding a fetch or worker activation. */
async function cacheWork<T>(operation: () => Promise<T>, delay = 4000): Promise<T> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    const timeout = new Promise<never>((_, reject) => {
      timer = setTimeout(() => reject(new StorageUnavailable("Release cache did not respond")), delay);
    });
    return await Promise.race([Promise.resolve().then(operation), timeout]);
  } finally { clearTimeout(timer); }
}

/** 🔬️ A large file is kept only if its bytes are the ones of the deployment; a full or refused cache only costs the next visit its speed. */
async function readReleaseBody(reply: Response, limit: number): Promise<ArrayBuffer> {
  if (!reply.body) return new ArrayBuffer(0);
  const abort = new AbortController();
  let timer: ReturnType<typeof setTimeout> | undefined;
  let expired = false, expire!: () => void;
  const timeout = new Promise<never>((_, reject) => { expire = () => { expired = true; reject(new StorageUnavailable("Release body did not progress")); }; });
  const reset = () => { if (!expired && !abort.signal.aborted) { clearTimeout(timer); timer = setTimeout(expire, 4000); } };
  let received = 0;
  const progress = new TransformStream<Uint8Array, Uint8Array>({
    transform(chunk, output) {
      received += chunk.byteLength;
      if (received > limit) { output.error(new StorageUnavailable("Release body exceeded its length bound")); return; }
      if (chunk.byteLength) reset();
      output.enqueue(chunk);
    },
  });
  reset();
  let complete = false;
  try {
    const bytes = await Promise.race([new Response(reply.body.pipeThrough(progress, { signal: abort.signal })).arrayBuffer(), timeout]);
    complete = true;
    return bytes;
  } finally {
    clearTimeout(timer);
    if (!complete) abort.abort();
  }
}

async function keep(cache: Cache, key: string, reply: Response, expectedLength: number | null, owns: () => boolean): Promise<void> {
  const bytes = await readReleaseBody(reply, expectedLength ?? maximumPagesAssetBytes);
  if (expectedLength !== null && expectedLength !== bytes.byteLength) return;
  if (key.startsWith(byContent)) {
    const hash = [...new Uint8Array(await crypto.subtle.digest("SHA-256", bytes))].map(byte => byte.toString(16).padStart(2, "0")).join("");
    if (key !== `${byContent}${hash}`) return;
  }
  if (!owns()) return;
  const stored = new Response(bytes, { headers: { "content-type": reply.headers.get("content-type") ?? "application/octet-stream", "content-length": String(bytes.byteLength) } });
  await cacheWork(() => cache.put(key, stored));
}
async function releaseRequest(event: any, key: string): Promise<Response> {
  const request: Request = event.request, head = request.method === "HEAD", range = request.headers.get("range");
  const conditional = ["if-match", "if-none-match", "if-modified-since", "if-unmodified-since", "if-range", "authorization", "cookie"].some(name => request.headers.has(name));
  if (conditional || new URL(request.url).search || ["no-store", "reload", "no-cache"].includes(request.cache) || /(?:no-cache|no-store)/iu.test(request.headers.get("cache-control") ?? "") || /no-cache/iu.test(request.headers.get("pragma") ?? "")) return fetch(request);
  const cache = await cacheWork(() => caches.open(releaseCache)).catch(() => null);
  if (!cache) return fetch(request);
  const initial = storing.get(key);
  if (initial) {
    try { await cacheWork(() => initial, 30000); } catch { return fetch(request); }
  }
  let hit: Response | undefined;
  try { hit = await cacheWork(() => cache.match(key)); } catch { return fetch(request); }
  if (!hit && key.startsWith(byContent)) {
    const full = key.slice(byContent.length), prefix = released.aliases?.[full];
    if (/^[a-f0-9]{64}$/u.test(full) && prefix === full.slice(0, 16)) {
      try {
        const old = await cacheWork(() => cache.match(byContent + prefix));
        if (old) {
          const bytes = await cacheWork(async () => {
            const bytes = await old.arrayBuffer();
            const actual = [...new Uint8Array(await crypto.subtle.digest("SHA-256", bytes))].map(byte => byte.toString(16).padStart(2, "0")).join("");
            return actual === full ? bytes : null;
          });
          if (bytes) {
            hit = new Response(bytes, { headers: { "content-type": old.headers.get("content-type") ?? "application/octet-stream", "content-length": String(bytes.byteLength) } });
            const retained = hit.clone();
            event.waitUntil(cacheWork(() => cache.put(key, retained)).catch(() => {}));
          }
        }
      } catch { hit = undefined; }
    }
  }
  if (hit && range && !head && parseRange(range, 0)) {
    const cached = hit, hadLength = declaredResponseLength(cached) !== null;
    let length;
    try {
      length = await cacheWork(() => responseLength(cached));
      if (!hadLength) hit = await cacheWork(() => cache.match(key));
    } catch { return fetch(request); }
    if (!hit) return fetch(request);
    return rangeResponse(hit, parseRange(range, length)!, length);
  }
  if (hit) return head ? new Response(null, { headers: hit.headers }) : hit;
  if (head || range) return fetch(request);
  const active = storing.get(key);
  if (active) {
    try {
      await cacheWork(() => active, 30000);
      return await cacheWork(() => cache.match(key)) ?? fetch(request);
    } catch { return fetch(request); }
  }
  let resolveFill!: () => void;
  const done = new Promise<void>(resolve => { resolveFill = resolve; });
  storing.set(key, done);
  const finish = () => { if (storing.get(key) === done) storing.delete(key); resolveFill(); };
  try {
    event.waitUntil(done);
    const reply = await fetch(request);
    const vary = reply.headers.get("vary"), encodingsOnly = vary !== null && vary.split(",").every(value => value.trim().toLowerCase() === "accept-encoding");
    const safeVary = vary === null || encodingsOnly && /^\/semio-release\/[a-f0-9]{64}$/u.test(key);
    const expectedLength = reply.headers.has("content-encoding") ? null : declaredResponseLength(reply);
    if ((expectedLength === null || expectedLength <= maximumPagesAssetBytes) && reply.status === 200 && !reply.headers.has("content-range") && safeVary && !/(?:no-store|private|no-cache)/iu.test(reply.headers.get("cache-control") ?? "")) {
      void keep(cache, key, reply.clone(), expectedLength, () => storing.get(key) === done).catch(() => {}).finally(finish);
    } else finish();
    return reply;
  } catch (error) { finish(); throw error; }
}
/** 🧹️ Drops what neither this deployment nor the one before it names. */
async function evict(): Promise<void> {
  const cache = await cacheWork(() => caches.open(releaseCache)), contents = new Set([...Object.values(released.large), ...Object.values(released.aliases ?? {})].map(hash => `${byContent}${hash}`));
  const obsolete = (await cacheWork(() => cache.keys())).filter(request => {
    const path = releasePath(new URL(request.url).pathname);
    return path === null || (!contents.has(path) && !released.trees.some(tree => path.startsWith(tree)));
  });
  await Promise.all(obsolete.map(request => cacheWork(() => cache.delete(request))));
}

worker.addEventListener("install", event => event.waitUntil(worker.skipWaiting()));
worker.addEventListener("activate", event => event.waitUntil(Promise.all([worker.clients.claim(), evict().catch(() => {})])));
/** 📦 Affirms startup assets only by their published cache keys and decoded byte lengths. */
async function cachedStartupAssets(files: unknown): Promise<readonly string[]> {
  if (!Array.isArray(files) || files.length === 0 || files.length > 256) return [];
  const keys = new Map<string, number>();
  const paths = new Map<string, string>();
  for (const file of files) {
    if (!file || typeof file.path !== "string" || file.path.length > 3072 || !file.path.startsWith("/") || file.path.startsWith("//") ||
      !Number.isSafeInteger(file.size) || file.size < 0) return [];
    const url = new URL(file.path, worker.location.origin);
    if (url.origin !== worker.location.origin || url.search || url.hash) return [];
    const path = releasePath(url.pathname);
    const key = path === null ? null : releaseKey(path);
    if (key === null || (keys.has(key) && keys.get(key) !== file.size)) return [];
    keys.set(key, file.size);
    paths.set(file.path, key);
  }
  return cacheWork(async () => {
    const cache = await caches.open(releaseCache);
    const entries = await Promise.all([...keys].map(async ([key, size]) => {
      const entry = await cache.match(key);
      return [key, entry?.status === 200 && entry.headers.get("content-length") === String(size)] as const;
    }));
    const stored = new Map(entries);
    return [...paths].filter(([, key]) => stored.get(key)).map(([path]) => path);
  });
}

worker.addEventListener("message", event => {
  const reply = event.ports[0];
  if (!reply) return;
  if (event.data === "semio.release") reply.postMessage(released.trees);
  else if (event.data?.kind === "semio.release-cache") {
    event.waitUntil(cachedStartupAssets(event.data.files).catch(() => []).then(ready => reply.postMessage(ready)));
  }
});
worker.addEventListener("fetch", event => {
  const url = new URL(event.request.url);
  if (url.origin !== worker.location.origin) return;
  if (url.pathname === savedPath || url.pathname === rawPath) event.respondWith(savedRequest(event.request, url).catch(failed));
  else if (url.pathname.startsWith("/semio-backbone")) event.respondWith(documentRequest(event.request, url, event.clientId).catch(failed));
  else if (url.pathname.startsWith("/semio-blob")) event.respondWith(pictureRequest(event.request, url).catch(failed));
  else if (event.request.method === "GET" || event.request.method === "HEAD") {
    const path = releasePath(url.pathname);
    const key = path === null ? null : releaseKey(path);
    if (key !== null) event.respondWith(releaseRequest(event, key));
  }
});
