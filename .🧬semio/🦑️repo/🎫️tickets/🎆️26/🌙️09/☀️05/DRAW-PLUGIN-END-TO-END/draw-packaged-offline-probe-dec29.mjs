import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { gunzipSync } from "node:zlib";
import { createHash } from "node:crypto";
import { createContext, Script } from "node:vm";
import { JSDOM } from "jsdom";

const root = process.argv[2];
assert(root, "Pass a staged Draw package");
const { files, version } = JSON.parse(await readFile(join(root, "semio-release.json"), "utf8"));
const workerUrl = new URL("https://draw.example/app/semio-offline.js");
const key = file => new URL("__semio/" + file.sha256 + "/" + file.bytes, workerUrl).href;
const publicUrl = file => new URL(file.path.split("/").map(encodeURIComponent).join("/"), workerUrl).href;
const available = new Map(files.map(file => [key(file), new Response(null)]));
let cleanupScans = 0;
const claiming = Promise.withResolvers();
let claimDeadline;
const store = {
  keys: async () => { cleanupScans++; return [...available.keys()].map(url => ({ url })); },
  delete: async request => available.delete(request.url),
  match: async path => available.get(path)?.clone(),
  put: async (path, response) => void available.set(path, response),
};
const owned = [], unrelated = [], calls = new Map();
let toPage = () => {};
const self = {
  location: workerUrl,
  registration: {},
  clients: { claim: () => claiming.promise, matchAll: async () => [
    { url: "https://draw.example/app/", postMessage: message => { owned.push(message); queueMicrotask(() => toPage(message)); } },
    { url: "https://draw.example/other/", postMessage: message => unrelated.push(message) },
  ] },
  addEventListener: (type, listener) => calls.set(type, listener),
};
const receive = async (type, data) => {
  let reply;
  const lifetime = [];
  calls.get(type)({ ...data, respondWith: work => { reply = work; }, waitUntil: work => lifetime.push(work) });
  assert(reply || lifetime.length);
  const response = await reply;
  await Promise.all(lifetime);
  return response;
};
const core = files.find(file => /(?:^|\/)semio_hub_draw_component\.core(?:-[a-f0-9]{16})?\.wasm\.gz\.bin$/u.test(file.path));
const fallback = files.find(file => file.path === "404.html");
assert(core?.content && fallback);
const decodedCore = gunzipSync(await readFile(join(root, core.path)));
assert.equal(decodedCore.byteLength, core.content.bytes);
assert.equal(createHash("sha256").update(decodedCore).digest("hex"), core.content.sha256);
const payload = await readFile(join(root, fallback.path));
const realm = createContext({
  URL, Blob, Response, ReadableStream, MessageChannel, AbortController, AbortSignal, Uint8Array, crypto, self,
  setTimeout(callback, delay) {
    if (delay === 5000) { claimDeadline = callback; return -1; }
    return setTimeout(callback, delay);
  },
  clearTimeout(id) { if (id !== -1) clearTimeout(id); },
  caches: { open: async () => store },
  fetch: async url => {
    if (url === publicUrl(core)) return new Response("Temporarily unavailable", { status: 503 });
    assert.equal(url, publicUrl(fallback));
    return new Response(payload);
  },
});
new Script(await readFile(join(root, "semio-offline.js"), "utf8")).runInContext(realm);
const activation = receive("activate");
assert.equal(typeof claimDeadline, "function");
claimDeadline();
await activation;
claiming.resolve();
await Promise.resolve();
assert.equal(cleanupScans, 0);

const html = await readFile(join(root, "index.html"), "utf8");
const { window } = new JSDOM(html, { url: "https://draw.example/app/" });
const scriptPath = window.document.querySelector('script[type="module"][data-semio-release-entry]').getAttribute("src");
const boot = await readFile(join(root, new URL(scriptPath, workerUrl).pathname.replace(/^\/(?:app\/)?/u, "")), "utf8");
const source = boot.slice(boot.indexOf("const keepTheRest ="), boot.indexOf("/** 🚧️ A preview"));
const pending = [];
let settled = 0;
const controller = { postMessage: data => { pending.push(receive("message", { data })); } };
const serviceWorker = Object.assign(new window.EventTarget(), { controller, startMessages() {} });
const context = { window, document: window.document, navigator: { serviceWorker }, setTimeout() {}, view: null,
  show(next) { context.view = next; },
};
toPage = data => {
  const event = new window.MessageEvent("message", { data });
  Object.defineProperty(event, "source", { value: controller });
  serviceWorker.dispatchEvent(event);
};
const drain = async () => {
  await Promise.resolve();
  while (settled < pending.length) await pending[settled++];
};
const ready = () => window.document.documentElement.dataset.semioOffline === "ready";
new Script(source + "\nkeepTheRest();").runInNewContext(context);

const get = file => receive("fetch", { request: new Request(publicUrl(file)) });
await drain();
assert.equal(owned.at(-1)?.type, "semio.ready");
assert.equal(ready(), true);
available.delete(key(core));
available.set(key(core.content), new Response(decodedCore));
const decoded = await get(core);
assert.deepEqual(Buffer.from(await decoded.arrayBuffer()), decodedCore);
available.delete(key(core.content));
const missed = await get(core);
assert.equal(missed.type, "error");
assert.ok(owned.some(message => message.type === "semio.cache-miss"));
await drain();
assert.equal(ready(), false);
assert.ok(!owned.some(message => message.type === "semio.stale"));
available.set(key(core.content), new Response(decodedCore));
window.dispatchEvent(new window.Event("online"));
await drain();
assert.equal(ready(), true);
const beforeRepair = pending.length;
available.delete(key(fallback));
const repaired = await get(fallback);
assert.equal(repaired.headers.get("content-type"), "text/html; charset=utf-8");
assert.deepEqual(Buffer.from(await repaired.arrayBuffer()), payload);
await drain();
assert.equal(pending.length - beforeRepair, 1, "one cache miss should request one automatic repair");
assert.equal(ready(), true);
assert.equal(owned.at(-1)?.type, "semio.ready");
window.close();
assert.deepEqual(unrelated, []);
console.log(JSON.stringify({ version, manifestRows: files.length, missed: core.path, repaired: fallback.path, notices: owned.map(message => message.type) }));
