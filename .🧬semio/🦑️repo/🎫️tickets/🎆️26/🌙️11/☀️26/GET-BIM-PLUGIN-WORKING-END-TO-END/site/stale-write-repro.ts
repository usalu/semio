/** 🧪 Reproduces an unrelated read authorizing a stale write; exits nonzero while unsafe. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import texts from "./texts.json";
import { parseRange, rangeResponse, responseLength } from "./range.mjs";

const source = readFileSync(new URL("./storage-worker.ts", import.meta.url), "utf8")
  .replace('import { blake3Hex } from "semio:blake3";', "")
  .replace('import texts from "./texts.json";', "")
  .replace('import { parseRange, rangeResponse, responseLength } from "./range.mjs";', "");
const start = new Function("SEMIO_RELEASE", "texts", "parseRange", "rangeResponse", "responseLength", "blake3Hex", new Bun.Transpiler({ loader: "ts" }).transformSync(source));
const rows = new Map<string, unknown>(), handlers: Record<string, any> = {};
(globalThis as any).addEventListener = (name: string, handler: unknown) => { handlers[name] = handler; };
(globalThis as any).location = new URL("https://site.test/");
(globalThis as any).indexedDB = { open: () => { const request: any = {}; queueMicrotask(() => { request.result = { transaction: () => { const change: any = {}; change.objectStore = () => ({ get: (key: string) => { const got: any = {}; queueMicrotask(() => { got.result = rows.get(key); got.onsuccess?.(); change.oncomplete?.(); }); return got; }, put: (value: unknown, key: string) => rows.set(key, value) }); return change; } }; request.onsuccess(); }); return request; } };
start({trees:[],large:{}}, texts, parseRange, rangeResponse, responseLength, () => "");
async function call(clientId: string, method: string, body?: string) {
  let reply!: Promise<Response>;
  handlers.fetch({clientId, request: new Request("https://site.test/semio-backbone?uri=a&documentId=d", {method, body}), respondWith: (response: Promise<Response>) => {reply = response;}});
  return await reply;
}
assert.equal((await call("seed", "PUT", "v1")).status, 200);
assert.equal(await (await call("A", "GET")).text(), "v1");
assert.equal(await (await call("B", "GET")).text(), "v1");
assert.equal((await call("B", "PUT", "v2")).status, 200);
assert.equal(await (await call("A", "GET")).text(), "v2");
const stale = await call("A", "PUT", "derived-from-v1");
assert.equal(stale.status, 409, "stale write was accepted after an unrelated read");
