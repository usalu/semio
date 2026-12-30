/** 🗄️ The document store of the static site: a service worker that answers the shell's document and picture requests from IndexedDB, with the
 * answers of the development server (`🧱️backbone-vite-plugin`, `🫧️blob-vite-plugin`), so that everything stays in the visitor's browser. */
import { blake3Hex } from "semio:blake3";
import texts from "./texts.json";
import { parseRange, rangeResponse, responseLength } from "./range.mjs";
type Stored = { readonly bytes: ArrayBuffer; readonly changedAtMs: number; readonly mediaType?: string; readonly version?: number };
/** 👀️ The version of each document each tab last read or wrote; empty again after the worker restarts. */
const seen = new Map<string, number>();
const worker = globalThis as unknown as { addEventListener(type: string, handler: (event: any) => void): void; skipWaiting(): Promise<void>; clients: { claim(): Promise<void> }; location: Location; navigator?: { languages?: readonly string[] } };
const documents = "documents", pictures = "pictures", noStore = { "cache-control": "no-store" };
let opened: Promise<IDBDatabase> | undefined;
const database = () => opened ??= new Promise<IDBDatabase>((resolve, reject) => {
  const request = indexedDB.open("semio-site", 1);
  request.onupgradeneeded = () => { request.result.createObjectStore(documents); request.result.createObjectStore(pictures); };
  request.onsuccess = () => { request.result.onversionchange = () => { request.result.close(); opened = undefined; }; request.result.onclose = () => { opened = undefined; }; resolve(request.result); };
  request.onerror = () => { opened = undefined; reject(request.error); };
});
const read = async (store: string, key: string) => { const db = await database(); return new Promise<Stored | undefined>((resolve, reject) => { const request = db.transaction(store).objectStore(store).get(key); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); }); };
const write = async (store: string, key: string, value: Stored) => { const db = await database(); return new Promise<void>((resolve, reject) => { const change = db.transaction(store, "readwrite", { durability: "strict" }); change.objectStore(store).put(value, key); change.oncomplete = () => resolve(); change.onerror = change.onabort = () => reject(change.error); }); };
/** 🔏️ Replaces a document only if it is still the version this tab saw, compared and written in one transaction, so two tabs never overwrite each other. */
const replace = async (key: string, mine: string, bytes: ArrayBuffer) => { const db = await database(); return new Promise<boolean>((resolve, reject) => { const change = db.transaction(documents, "readwrite", { durability: "strict" }), store = change.objectStore(documents), request = store.get(key); let next: number | null = null; request.onsuccess = () => { const kept = request.result as Stored | undefined; if (kept && (kept.version ?? 0) !== seen.get(mine)) return; next = (kept?.version ?? 0) + 1; store.put({ bytes, changedAtMs: Date.now(), version: next }, key); }; change.oncomplete = () => { if (next !== null) seen.set(mine, next); resolve(next !== null); }; change.onerror = change.onabort = () => reject(change.error); }); };
const refuse = (status: number, code: string) => new Response(JSON.stringify({ code }), { status, headers: { "content-type": "application/json" } });
const failed = (error: unknown) => (error as { name?: string } | null)?.name === "QuotaExceededError" ? refuse(507, "storage.full") : new Response(String(error), { status: 500 });

async function documentRequest(request: Request, url: URL, client: string): Promise<Response> {
  const uri = url.searchParams.get("uri");
  if (!uri) return new Response("missing uri", { status: 400 });
  if (url.pathname !== "/semio-backbone") return new Response("no hub on this site", { status: 400 });
  const key = JSON.stringify([uri, url.searchParams.get("documentId")]);
  const mine = `${client}\n${key}`;
  if (request.method === "PUT") { if (!await replace(key, mine, await request.arrayBuffer())) return refuse(409, "document.changed"); return new Response(new Uint8Array(), { status: 200, headers: { "content-type": "application/octet-stream" } }); }
  if (request.method !== "GET" && request.method !== "HEAD") return new Response("method not allowed", { status: 405 });
  const kept = await read(documents, key);
  if (!kept) return new Response(null, { status: 204, headers: noStore });
  if (request.method === "HEAD") return new Response(null, { status: 200, headers: { ...noStore, "x-semio-changed-at-ms": String(kept.changedAtMs) } });
  seen.set(mine, kept.version ?? 0);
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

async function savedRequest(request: Request, url: URL): Promise<Response> {
  if (request.method !== "GET" && request.method !== "HEAD") return new Response("method not allowed", { status: 405 });
  if (url.pathname === rawPath) {
    const uri = url.searchParams.get("uri"), documentId = url.searchParams.get("documentId"), kept = uri ? await read(documents, JSON.stringify([uri, documentId])) : undefined;
    if (!kept) return new Response("", { status: 404 });
    const name = `${(documentId ?? "document").replace(/[^A-Za-z0-9._-]+/gu, "-")}.semio-archive`;
    return new Response(kept.bytes, { status: 200, headers: { ...noStore, "content-type": "application/vnd.semio.document-archive", "content-disposition": `attachment; filename="${name}"` } });
  }
  const stored = await keys();
  if (request.method === "HEAD") return new Response(null, { status: stored.length ? 200 : 204, headers: noStore });
  const wanted = (worker.navigator?.languages ?? []).map(language => language.slice(0, 2).toLowerCase()).find(language => language === "en" || language === "de") as "en" | "de" | undefined;
  const languages = wanted ? [wanted] : ["en", "de"] as const, copy = texts.download, joined = (text: Record<"en" | "de", string>) => escaped(languages.map(language => text[language]).join(" · "));
  const rows = await Promise.all(stored.map(async key => {
    const [uri, documentId] = JSON.parse(key) as [string, string | null], kept = (await read(documents, key))!;
    const query = new URLSearchParams(documentId === null ? { uri } : { uri, documentId });
    return `<li><a href="${escaped(`${rawPath}?${query}`)}" download>${joined(copy.item)}: ${escaped(documentId ?? uri)}</a> <time>${new Date(kept.changedAtMs).toISOString()}</time> (${kept.bytes.byteLength} B)</li>`;
  }));
  const page = `<!doctype html><html${wanted ? ` lang="${wanted}"` : ""}><meta charset="utf-8"><meta name="viewport" content="width=device-width"><meta name="color-scheme" content="light dark"><title>${joined(copy.title)}</title><main><h1>${joined(copy.title)}</h1>${languages.map(language => `<p lang="${language}">${escaped(copy.explain[language])}</p>`).join("")}${rows.length ? `<ul>${rows.join("")}</ul>` : `<p>${joined(copy.none)}</p>`}</main></html>`;
  return new Response(page, { status: 200, headers: { ...noStore, "content-type": "text/html; charset=utf-8" } });
}

/** 🧊️ The files of the deployments, kept in the browser for ever: a path below a hashed folder has one content, so the host is not asked again. Large files are kept by their
 * content digest, so an unchanged component or engine is not fetched again after a new deployment. */
declare const SEMIO_RELEASE: { readonly trees: readonly string[]; readonly large: Readonly<Record<string, string>>; readonly aliases?: Readonly<Record<string, string>> } | undefined;
const released: { readonly trees: readonly string[]; readonly large: Readonly<Record<string, string>>; readonly aliases?: Readonly<Record<string, string>> } = typeof SEMIO_RELEASE === "undefined" ? { trees: [], large: {} } : SEMIO_RELEASE;
const releaseCache = "semio-site-release", byContent = "/semio-release/";
const releaseKey = (path: string) => (/^[a-f0-9]{64}$/u.test(released.large[path] ?? "") ? `${byContent}${released.large[path]}` : released.trees.some(tree => path.startsWith(tree)) ? path : null);
const pathOf = (url: string) => decodeURIComponent(new URL(url).pathname);
const storing = new Map<string, Promise<void>>();
/** 🔬️ A large file is kept only if its bytes are the ones of the deployment; a full or refused cache only costs the next visit its speed. */
async function keep(cache: Cache, key: string, reply: Response): Promise<void> {
  const bytes = await reply.arrayBuffer();
  const length = reply.headers.get("content-length");
  if (!reply.headers.has("content-encoding") && length !== null && /^\d+$/u.test(length) && Number(length) !== bytes.byteLength) return;
  if (key.startsWith(byContent)) {
    const hash = [...new Uint8Array(await crypto.subtle.digest("SHA-256", bytes))].map(byte => byte.toString(16).padStart(2, "0")).join("");
    if (key !== `${byContent}${hash}`) return;
  }
  await cache.put(key, new Response(bytes, { headers: { "content-type": reply.headers.get("content-type") ?? "application/octet-stream", "content-length": String(bytes.byteLength) } }));
}
async function releaseRequest(event: any, key: string): Promise<Response> {
  const request: Request = event.request, head = request.method === "HEAD", range = request.headers.get("range");
  const conditional = ["if-match", "if-none-match", "if-modified-since", "if-unmodified-since", "if-range", "authorization", "cookie"].some(name => request.headers.has(name));
  if (conditional || new URL(request.url).search || ["no-store", "reload", "no-cache"].includes(request.cache) || /(?:no-cache|no-store)/iu.test(request.headers.get("cache-control") ?? "") || /no-cache/iu.test(request.headers.get("pragma") ?? "")) return fetch(request);
  const cache = await caches.open(releaseCache).catch(() => null);
  if (!cache) return fetch(request);
  await storing.get(key);
  let hit: Response | undefined;
  try { hit = await cache.match(key); } catch { return fetch(request); }
  if (!hit && key.startsWith(byContent)) {
    const full = key.slice(byContent.length), prefix = released.aliases?.[full];
    if (/^[a-f0-9]{64}$/u.test(full) && prefix === full.slice(0, 16)) {
      try {
        const old = await cache.match(byContent + prefix);
        if (old) {
          const bytes = await old.arrayBuffer();
          const actual = [...new Uint8Array(await crypto.subtle.digest("SHA-256", bytes))].map(byte => byte.toString(16).padStart(2, "0")).join("");
          if (actual === full) {
            hit = new Response(bytes, { headers: { "content-type": old.headers.get("content-type") ?? "application/octet-stream", "content-length": String(bytes.byteLength) } });
            await cache.put(key, hit.clone()).catch(() => {});
          }
        }
      } catch { hit = undefined; }
    }
  }
  if (hit && range && !head && parseRange(range, 0)) {
    const recorded = hit.headers.get("content-length"), hadLength = recorded !== null && /^\d+$/u.test(recorded) && Number.isSafeInteger(Number(recorded)), length = await responseLength(hit);
    if (!hadLength) { try { hit = await cache.match(key); } catch { return fetch(request); } }
    if (!hit) return fetch(request);
    return rangeResponse(hit, parseRange(range, length)!, length);
  }
  if (hit) return head ? new Response(null, { headers: hit.headers }) : hit;
  if (head || range) return fetch(request);
  const active = storing.get(key);
  if (active) {
    await active;
    try { return await cache.match(key) ?? fetch(request); } catch { return fetch(request); }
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
    if (reply.status === 200 && !reply.headers.has("content-range") && safeVary && !/(?:no-store|private|no-cache)/iu.test(reply.headers.get("cache-control") ?? "")) {
      void keep(cache, key, reply.clone()).catch(() => {}).finally(finish);
    } else finish();
    return reply;
  } catch (error) { finish(); throw error; }
}
/** 🧹️ Drops what neither this deployment nor the one before it names. */
async function evict(): Promise<void> {
  const cache = await caches.open(releaseCache), contents = new Set([...Object.values(released.large), ...Object.values(released.aliases ?? {})].map(hash => `${byContent}${hash}`));
  await Promise.all((await cache.keys()).filter(request => { const path = pathOf(request.url); return !contents.has(path) && !released.trees.some(tree => path.startsWith(tree)); }).map(request => cache.delete(request)));
}

worker.addEventListener("install", event => event.waitUntil(worker.skipWaiting()));
worker.addEventListener("activate", event => event.waitUntil(Promise.all([worker.clients.claim(), evict().catch(() => {})])));
worker.addEventListener("message", event => { if (event.data === "semio.release") event.ports[0]?.postMessage(released.trees); });
worker.addEventListener("fetch", event => {
  const url = new URL(event.request.url);
  if (url.origin !== worker.location.origin) return;
  if (url.pathname === savedPath || url.pathname === rawPath) event.respondWith(savedRequest(event.request, url).catch(failed));
  else if (url.pathname.startsWith("/semio-backbone")) event.respondWith(documentRequest(event.request, url, event.clientId).catch(failed));
  else if (url.pathname.startsWith("/semio-blob")) event.respondWith(pictureRequest(event.request, url).catch(failed));
  else if (event.request.method === "GET" || event.request.method === "HEAD") { const key = releaseKey(pathOf(event.request.url)); if (key !== null) event.respondWith(releaseRequest(event, key)); }
});
