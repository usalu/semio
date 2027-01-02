/** 🗄️ The document store of the static site: a service worker that answers the shell's document and picture requests from IndexedDB, with the
 * answers of the development server (`🧱️backbone-vite-plugin`, `🫧️blob-vite-plugin`), so that everything stays in the visitor's browser. */
import { blake3Hex } from "../../../../../🧰️framework/🔨️modules/🔏️hash/🟦️.ts";
import texts from "./texts.json";
import { PLUGIN_MODULE_STORE_V1 } from "@semio-tech/framework/plugin-module/hub-source/schema";
import { serveStoredPluginModuleFileV1 } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/🗄️store/🟦️.ts";
import { PLUGIN_WORKER_CAPABILITY_V1 } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/👷️capability/🟦️.ts";
import { listBrowserBackupEntriesV1, readBrowserBackupBytesV1 } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🛟️backup/🟦️.ts";
type Stored = { readonly bytes: ArrayBuffer; readonly changedAtMs: number; readonly mediaType?: string; readonly version?: number };
const worker = globalThis as unknown as { addEventListener(type: string, handler: (event: any) => void): void; clients: { claim(): Promise<void>; matchAll(options: {type: "all"; includeUncontrolled: true}): Promise<readonly {id: string}[]> }; location: Location; navigator?: { languages?: readonly string[] } };
const documents = "documents", pictures = "pictures", observations = "observations", noStore = { "cache-control": "no-store" };
let opened: Promise<IDBDatabase> | undefined;
const database = () => opened ??= new Promise<IDBDatabase>((resolve, reject) => {
  const request = indexedDB.open("semio-site", 2);
  request.onupgradeneeded = event => {
    if (event.oldVersion === 0) { request.result.createObjectStore(documents); request.result.createObjectStore(pictures); }
    request.result.createObjectStore(observations);
  };
  request.onsuccess = () => { request.result.onversionchange = () => { request.result.close(); opened = undefined; }; request.result.onclose = () => { opened = undefined; }; resolve(request.result); };
  request.onerror = () => { opened = undefined; reject(request.error); };
});
const read = async (store: string, key: string) => { const db = await database(); return new Promise<Stored | undefined>((resolve, reject) => { const request = db.transaction(store).objectStore(store).get(key); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); }); };
const write = async (store: string, key: string, value: Stored) => { const db = await database(); return new Promise<void>((resolve, reject) => { const change = db.transaction(store, "readwrite", { durability: "strict" }); change.objectStore(store).put(value, key); change.oncomplete = () => resolve(); change.onerror = change.onabort = () => reject(change.error); }); };
/** 👀️ Records exactly the version returned to this client, including across worker replacement. */
async function observe(key: string, client: string): Promise<Stored | undefined> {
  const db = await database();
  return new Promise((resolve, reject) => {
    const change = db.transaction([documents, observations], "readwrite");
    const kept = change.objectStore(documents).get(key);
    kept.onsuccess = () => {
      const row = kept.result as Stored | undefined;
      if (row) change.objectStore(observations).put(row.version ?? 0, [client, key]);
    };
    change.oncomplete = () => resolve(kept.result);
    change.onerror = change.onabort = () => reject(change.error);
  });
}
/** 🔏️ Replaces a document only if it is still the version this tab saw, compared and written in one transaction, so two tabs never overwrite each other. */
async function replace(key: string, client: string, bytes: ArrayBuffer): Promise<boolean> {
  const db = await database();
  return new Promise((resolve, reject) => {
    const change = db.transaction([documents, observations], "readwrite", {durability: "strict"});
    const store = change.objectStore(documents), versions = change.objectStore(observations);
    const kept = store.get(key), seen = versions.get([client, key]);
    let replaced = false;
    seen.onsuccess = () => {
      const row = kept.result as Stored | undefined;
      const version = row?.version ?? 0;
      if (row && seen.result !== version) return;
      const next = version + 1;
      store.put({bytes, changedAtMs: Date.now(), version: next}, key);
      versions.put(next, [client, key]);
      replaced = true;
    };
    change.oncomplete = () => resolve(replaced);
    change.onerror = change.onabort = () => reject(change.error);
  });
}
/** 🧹️ Retires observations for clients that have closed before this worker started. */
async function retireObservations(): Promise<void> {
  const db = await database();
  const known = await new Promise<IDBValidKey[]>((resolve, reject) => {
    const request = db.transaction(observations).objectStore(observations).getAllKeys();
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
  if (!known.length) return;
  const live = new Set((await worker.clients.matchAll({type: "all", includeUncontrolled: true})).map(client => client.id));
  const expired = known.filter(key => Array.isArray(key) && typeof key[0] === "string" && !live.has(key[0]));
  if (!expired.length) return;
  await new Promise<void>((resolve, reject) => {
    const change = db.transaction(observations, "readwrite"), store = change.objectStore(observations);
    for (const key of expired) store.delete(key);
    change.oncomplete = () => resolve();
    change.onerror = change.onabort = () => reject(change.error);
  });
}
let retirement: Promise<void> | undefined;
const refuse = (status: number, code: string) => new Response(JSON.stringify({ code }), { status, headers: { "content-type": "application/json" } });
const failed = (error: unknown) => (error as { name?: string } | null)?.name === "QuotaExceededError" ? refuse(507, "storage.full") : new Response(String(error), { status: 500 });

async function documentRequest(request: Request, url: URL, client: string): Promise<Response> {
  const uri = url.searchParams.get("uri");
  if (!uri) return new Response("missing uri", { status: 400 });
  if (url.pathname !== "/semio-backbone") return new Response("no hub on this site", { status: 400 });
  const key = JSON.stringify([uri, url.searchParams.get("documentId")]);
  if (request.method === "PUT") { if (!client || !await replace(key, client, await request.arrayBuffer())) return refuse(409, "document.changed"); return new Response(new Uint8Array(), { status: 200, headers: { "content-type": "application/octet-stream" } }); }
  if (request.method !== "GET" && request.method !== "HEAD") return new Response("method not allowed", { status: 405 });
  const kept = request.method === "GET" && client ? await observe(key, client) : await read(documents, key);
  if (!kept) return new Response(null, { status: 204, headers: noStore });
  if (request.method === "HEAD") return new Response(null, { status: 200, headers: { ...noStore, "x-semio-changed-at-ms": String(kept.changedAtMs) } });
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
const keys = async () => { const db = await database(); return new Promise<string[]>((resolve, reject) => { const request = db.transaction(documents).objectStore(documents).getAllKeys(); request.onsuccess = () => resolve(request.result as string[]); request.onerror = () => reject(request.error); }); };
const escaped = (text: string) => text.replace(/[&<>"']/gu, character => `&#${character.charCodeAt(0)};`);

const archiveResponse = (request: Request, documentId: string | null, bytes: ArrayBuffer | Uint8Array<ArrayBuffer> | null) => {
  if (bytes === null) return new Response(null, {status: 404, headers: noStore});
  const name = `${(documentId ?? "document").replace(/[^A-Za-z0-9._-]+/gu, "-")}.semio-archive`;
  return new Response(request.method === "HEAD" ? null : bytes, {status: 200, headers: {...noStore, "content-type": "application/vnd.semio.document-archive", "content-disposition": `attachment; filename="${name}"`, "content-length": String(bytes.byteLength)}});
};

async function savedRequest(request: Request, url: URL): Promise<Response> {
  if (request.method !== "GET" && request.method !== "HEAD") return new Response("method not allowed", { status: 405 });
  if (url.pathname === rawPath) {
    const uri = url.searchParams.get("uri"), documentId = url.searchParams.get("documentId");
    if (url.searchParams.get("store") === "browser") {
      try { return archiveResponse(request, documentId, documentId ? await readBrowserBackupBytesV1(documentId) : null); }
      catch { return refuse(503, "browser-documents.unavailable"); }
    }
    const kept = uri ? await read(documents, JSON.stringify([uri, documentId])) : undefined;
    return archiveResponse(request, documentId, kept?.bytes ?? null);
  }
  const [stored, library] = await Promise.all([keys(), listBrowserBackupEntriesV1().catch(() => null)]);
  if (request.method === "HEAD") return new Response(null, { status: stored.length || library?.length ? 200 : library === null ? 503 : 204, headers: noStore });
  const wanted = (worker.navigator?.languages ?? []).map(language => language.slice(0, 2).toLowerCase()).find(language => language === "en" || language === "de") as "en" | "de" | undefined;
  const languages = wanted ? [wanted] : ["en", "de"] as const, copy = texts.download, joined = (text: Record<"en" | "de", string>) => escaped(languages.map(language => text[language]).join(" · "));
  const row = (query: URLSearchParams, name: string, changedAtMs: number, bytes: number) => {
    const date = new Date(changedAtMs), time = Number.isFinite(date.getTime()) ? ` <time>${date.toISOString()}</time>` : "";
    return `<li><a href="${escaped(`${rawPath}?${query}`)}" download>${joined(copy.item)}: ${escaped(name)}</a>${time} (${bytes} B)</li>`;
  };
  const rows = (library ?? []).map(entry => row(new URLSearchParams({store: "browser", documentId: entry.id}), entry.name || entry.id, entry.changedAtMs, entry.bytes));
  rows.push(...await Promise.all(stored.map(async key => {
    const [uri, documentId] = JSON.parse(key) as [string, string | null], kept = await read(documents, key);
    return kept ? row(new URLSearchParams(documentId === null ? { uri } : { uri, documentId }), documentId ?? uri, kept.changedAtMs, kept.bytes.byteLength) : "";
  })));
  const existing = rows.filter(Boolean);
  const notice = library === null ? `<div role="alert">${languages.map(language => `<p lang="${language}">${escaped(copy.unavailable[language])}</p>`).join("")}</div>` : "";
  const page = `<!doctype html><html${wanted ? ` lang="${wanted}"` : ""}><meta charset="utf-8"><meta name="viewport" content="width=device-width"><meta name="color-scheme" content="light dark"><title>${joined(copy.title)}</title><main><h1>${joined(copy.title)}</h1>${languages.map(language => `<p lang="${language}">${escaped(copy.explain[language])}</p>`).join("")}${notice}${existing.length ? `<ul>${existing.join("")}</ul>` : library === null ? "" : `<p>${joined(copy.none)}</p>`}</main></html>`;
  return new Response(page, { status: 200, headers: { ...noStore, "content-type": "text/html; charset=utf-8" } });
}

/** 🧊️ The files of the deployments, kept in the browser for ever: a path below a hashed folder has one content, so the host is not asked again. Large files are kept by their
 * content digest, so an unchanged component or engine is not fetched again after a new deployment. */
declare const SEMIO_RELEASE: { readonly trees: readonly string[]; readonly large: Readonly<Record<string, string>> } | undefined;
declare const SEMIO_RELEASE_PAGE: string | undefined;
const released = typeof SEMIO_RELEASE === "undefined" ? { trees: [], large: {} } : SEMIO_RELEASE;
const releasePage = typeof SEMIO_RELEASE_PAGE === "undefined" ? undefined : SEMIO_RELEASE_PAGE;
const releaseCache = "semio-site-release", byContent = "/semio-release/";
const releaseKey = (path: string) => (released.large[path] ? `${byContent}${released.large[path]}` : released.trees.some(tree => path.startsWith(tree)) ? path : null);
const pathOf = (url: string) => decodeURIComponent(new URL(url).pathname);
type StartupTransfer = { stop: AbortController; client: string; downloadId: string | null };
const storing = new Map<string, StartupTransfer & { done: Promise<void> }>();
const awaitingRelease = new Set<StartupTransfer>();
/** 🔬️ A large file is kept only if its bytes are the ones of the deployment; a full or refused cache only costs the next visit its speed. */
async function keep(cache: Cache, key: string, reply: Response): Promise<void> {
  let body: BodyInit | null = reply.body;
  if (key.startsWith(byContent)) {
    const bytes = await reply.arrayBuffer();
    const hash = [...new Uint8Array(await crypto.subtle.digest("SHA-256", bytes)).slice(0, 8)].map(byte => byte.toString(16).padStart(2, "0")).join("");
    if (key !== `${byContent}${hash}`) return;
    body = bytes;
  }
  const retained = new Response(body, { headers: { "content-type": reply.headers.get("content-type") ?? "application/octet-stream" } });
  try {
    await cache.put(key, retained);
  } catch (error) {
    void retained.body?.cancel().catch(() => {});
    throw error;
  }
}
async function releaseRequest(event: any, key: string): Promise<Response> {
  const request: Request = event.request, head = request.method === "HEAD";
  const stop = new AbortController(), downloadId = request.headers.get("x-semio-startup");
  const scope = {stop, client: event.clientId, downloadId};
  const signal = AbortSignal.any([request.signal, stop.signal]);
  signal.throwIfAborted();
  const waiting = downloadId === null ? undefined : Promise.withResolvers<never>();
  const cancelWait = () => waiting?.reject(signal.reason);
  if (waiting) {
    awaitingRelease.add(scope);
    signal.addEventListener("abort", cancelWait, {once: true});
  }
  const receive = <T>(value: Promise<T>) => waiting ? Promise.race([value, waiting.promise]) : value;
  const leave = () => {
    if (!waiting) return;
    signal.removeEventListener("abort", cancelWait);
    awaitingRelease.delete(scope);
  };
  const fetchRelease = () => {
    const headers = new Headers(request.headers);
    headers.delete("x-semio-startup");
    return fetch(request, {headers, signal});
  };
  let forwarding = false;
  const uncached = async () => {
    const response = await receive(fetchRelease());
    if (!waiting || !response.body) return response;
    const stream = new TransformStream<Uint8Array, Uint8Array>();
    const returned = new Response(stream.readable, {
      status: response.status, statusText: response.statusText, headers: response.headers,
    });
    const done = response.body.pipeTo(stream.writable, {signal}).catch(() => {}).finally(leave);
    event.waitUntil(done);
    forwarding = true;
    return returned;
  };
  try {
    const cache = await receive(caches.open(releaseCache).catch(() => null));
    if (!cache) return await uncached();
    for (;;) {
      const current = storing.get(key);
      if (current) await receive(current.done);
      signal.throwIfAborted();
      const hit = await receive(cache.match(key));
      signal.throwIfAborted();
      if (hit) return head ? new Response(null, { headers: hit.headers }) : hit;
      if (head) return await uncached();
      if (storing.has(key)) continue;
      const reply = fetchRelease();
      const done = reply.then(response => response.status === 200 ? keep(cache, key, response.clone()) : undefined).catch(() => {}).finally(() => storing.delete(key));
      storing.set(key, { ...scope, done });
      event.waitUntil(done);
      return reply;
    }
  } finally {
    if (!forwarding) leave();
  }
}
/** 🌡️ Reports which boot assets the editor can read directly from the release cache. */
async function startupAvailability(paths: readonly unknown[]): Promise<boolean[]> {
  const cache = await caches.open(releaseCache);
  const lookups = new Map<string, Promise<boolean>>();
  return Promise.all(paths.map(path => {
    const key = typeof path === "string" ? releaseKey(path) : null;
    if (key === null) return false;
    let lookup = lookups.get(key);
    if (!lookup) {
      lookup = cache.keys(key).then(keys => keys.length > 0);
      lookups.set(key, lookup);
    }
    return lookup;
  }));
}
/** 🧹️ Drops what neither this deployment nor the one before it names. */
async function evict(): Promise<void> {
  const cache = await caches.open(releaseCache), contents = new Set(Object.values(released.large).map(hash => `${byContent}${hash}`));
  await Promise.all((await cache.keys()).filter(request => { const path = pathOf(request.url); return !contents.has(path) && !released.trees.some(tree => path.startsWith(tree)); }).map(request => cache.delete(request)));
}

worker.addEventListener("activate", event => event.waitUntil(Promise.all([worker.clients.claim(), evict().catch(() => {})])));
worker.addEventListener("message", event => {
  if (event.data?.type === "semio.startup-cancel" && typeof event.data.downloadId === "string" && typeof event.source?.id === "string") {
    for (const pending of awaitingRelease) if (pending.client === event.source.id && pending.downloadId === event.data.downloadId) pending.stop.abort();
    for (const active of storing.values()) if (active.client === event.source.id && active.downloadId === event.data.downloadId) active.stop.abort();
    return;
  }
  const port = event.ports[0];
  if (!port) return;
  if (event.data === PLUGIN_WORKER_CAPABILITY_V1) port.postMessage(true);
  else if (event.data === "semio.release") port.postMessage([...released.trees, "semio.startup-cancel"]);
  else if (event.data?.type === "semio.startup-availability" && Array.isArray(event.data.paths)) {
    event.waitUntil(startupAvailability(event.data.paths).catch(() => []).then(available => port.postMessage(available)));
  }
});
worker.addEventListener("fetch", event => {
  const url = new URL(event.request.url);
  if (url.origin !== worker.location.origin) return;
  if (url.pathname.startsWith(`${PLUGIN_MODULE_STORE_V1.serveRoute}/`) && event.request.method === "GET") event.respondWith((async () => { const answer = await serveStoredPluginModuleFileV1(await caches.open(PLUGIN_MODULE_STORE_V1.name), worker.location.origin, url.pathname); return answer.status === 200 ? new Response(answer.body as Uint8Array<ArrayBuffer>, { status: 200, headers: { "content-type": answer.contentType, "content-length": String(answer.body.byteLength), "cache-control": "no-store" } }) : new Response(JSON.stringify({ error: answer.problem }), { status: 404, headers: { "content-type": "application/json", "cache-control": "no-store" } }); })().catch(failed));
  else if (url.pathname === savedPath || url.pathname === rawPath) event.respondWith(savedRequest(event.request, url).catch(failed));
  else if (url.pathname.startsWith("/semio-backbone")) {
    event.waitUntil(retirement ??= retireObservations().catch(() => {}));
    event.respondWith(documentRequest(event.request, url, event.clientId).catch(failed));
  }
  else if (url.pathname.startsWith("/semio-blob")) event.respondWith(pictureRequest(event.request, url).catch(failed));
  else if (releasePage && event.request.method === "GET" && event.request.mode === "navigate" && (url.pathname === "/" || url.pathname === "/index.html")) {
    event.respondWith(new Response(releasePage, {headers: {...noStore, "content-type": "text/html; charset=utf-8"}}));
  }
  else if (event.request.method === "GET" || event.request.method === "HEAD") { const key = releaseKey(pathOf(event.request.url)); if (key !== null) event.respondWith(releaseRequest(event, key)); }
});
