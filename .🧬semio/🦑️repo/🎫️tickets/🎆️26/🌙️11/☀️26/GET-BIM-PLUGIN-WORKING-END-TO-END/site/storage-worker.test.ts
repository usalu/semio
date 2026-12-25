import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import texts from "./texts.json";
test("two tabs: the second writer of an unseen version is refused, a re-read lets it through, a restarted worker refuses until a read", async () => {
  const rows = new Map<string, any>(), handlers: any = {};
  (globalThis as any).addEventListener = (type: string, handler: any) => (handlers[type] = handler);
  const later = (request: any, result: unknown) => queueMicrotask(() => { request.result = result; request.onsuccess?.(); });
  (globalThis as any).indexedDB = { open: () => { const request: any = {}; later(request, { transaction: () => { const change: any = {}; change.objectStore = () => ({ getAllKeys: () => { const got: any = {}; queueMicrotask(() => { got.result = [...rows.keys()].sort(); got.onsuccess?.(); }); return got; }, get: (key: string) => { const got: any = {}; queueMicrotask(() => { got.result = rows.get(key); got.onsuccess?.(); change.oncomplete?.(); }); return got; }, put: (value: any, key: string) => void rows.set(key, value) }); return change; } }); return request; } };
  (globalThis as any).location = new URL("https://site.test/");
  const source = readFileSync(new URL("./storage-worker.ts", import.meta.url), "utf8").replace('import { blake3Hex } from "semio:blake3";', "const blake3Hex = () => '';").replace('import texts from "./texts.json";', `const texts = ${JSON.stringify(texts)};`);
  const code = new Bun.Transpiler({ loader: "ts" }).transformSync(source);
  new Function(code)();
  const call = async (clientId: string, method: string, body?: string) => { let reply!: Promise<Response>; handlers.fetch({ clientId, request: new Request("https://site.test/semio-backbone?uri=a&documentId=d", { method, body }), respondWith: (value: Promise<Response>) => (reply = value) }); const response = await reply; return [response.status, await response.text()]; };
  expect((await call("A", "PUT", "one"))[0]).toBe(200);
  expect((await call("B", "PUT", "two"))[0]).toBe(409);
  expect((await call("B", "GET"))[1]).toBe("one");
  expect((await call("B", "PUT", "two"))[0]).toBe(200);
  expect((await call("A", "PUT", "three"))[0]).toBe(409);
  expect((await call("A", "GET"))[1]).toBe("two");
  new Function(code)();
  expect((await call("A", "PUT", "three"))[0]).toBe(409);
  expect((await call("A", "GET"))[1]).toBe("two");
  expect((await call("A", "PUT", "three"))[0]).toBe(200);
  const saved = async (method: string, path: string) => { let reply!: Promise<Response>; handlers.fetch({ clientId: "C", request: new Request(`https://site.test${path}`, { method }), respondWith: (value: Promise<Response>) => (reply = value) }); return reply; };
  rows.set(JSON.stringify(["a", "<bad>"]), { bytes: new Uint8Array([0, 255, 7]).buffer, changedAtMs: 0 });
  expect((await saved("HEAD", "/semio-documents")).status).toBe(200);
  const listing = await (await saved("GET", "/semio-documents")).text();
  expect(listing).not.toContain("<bad>");
  const link = [...listing.matchAll(/href="([^"]+)"/gu)].map((match) => match[1]!.replace(/&#(\d+);/gu, (_, code) => String.fromCharCode(Number(code)))).find((href) => href.includes("bad"))!;
  const raw = await saved("GET", link);
  expect([...new Uint8Array(await raw.arrayBuffer())]).toEqual([0, 255, 7]);
  expect(raw.headers.get("content-disposition")).toBe('attachment; filename="-bad-.semio-archive"');
  expect((await saved("GET", "/semio-documents/raw?uri=none")).status).toBe(404);
  rows.clear();
  expect((await saved("HEAD", "/semio-documents")).status).toBe(204);
});

test("a deployment's file is asked from the host once; large files survive a new deployment, what neither names is dropped", async () => {
  const handlers: any = {}, rows = new Map<string, Response>(), asked: string[] = [], bodies: Record<string, string> = { "/a.1111111111111111/big": "engine", "/a.2222222222222222/big": "engine", "/a.1111111111111111/small": "s", "/a.1111111111111111/wrong": "torn" };
  const hash = async (text: string) => [...new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text))).slice(0, 8)].map(byte => byte.toString(16).padStart(2, "0")).join("");
  const at = (key: string) => new URL(key, "https://site.test/").href;
  (globalThis as any).addEventListener = (type: string, handler: any) => (handlers[type] = handler);
  (globalThis as any).location = new URL("https://site.test/");
  (globalThis as any).caches = { open: async () => ({ match: async (key: string) => rows.get(at(key))?.clone(), put: async (key: string, value: Response) => void rows.set(at(key), value), keys: async () => [...rows.keys()].map(url => new Request(url)), delete: async (request: Request) => rows.delete(request.url) }) };
  const real = globalThis.fetch;
  (globalThis as any).fetch = async (request: Request) => { const path = new URL(request.url).pathname; asked.push(path); return new Response(bodies[path]); };
  const boot = async (release: unknown) => {
    const source = readFileSync(new URL("./storage-worker.ts", import.meta.url), "utf8").replace('import { blake3Hex } from "semio:blake3";', "const blake3Hex = () => '';").replace('import texts from "./texts.json";', `const texts = ${JSON.stringify(texts)};`);
    new Function("SEMIO_RELEASE", new Bun.Transpiler({ loader: "ts" }).transformSync(source))(release);
    (globalThis as any).clients = { claim: async () => {} };
    let done!: Promise<unknown>; handlers.activate({ waitUntil: (value: Promise<unknown>) => (done = value) }); await done;
  };
  const get = async (path: string) => { let reply: Promise<Response> | undefined; const waited: Promise<unknown>[] = []; handlers.fetch({ clientId: "c", request: new Request(`https://site.test${path}`), respondWith: (value: Promise<Response>) => (reply = value), waitUntil: (value: Promise<unknown>) => waited.push(value) }); const text = reply ? await (await reply).text() : null; await Promise.all(waited); return text; };
  try {
    const engine = await hash("engine");
    await boot({ trees: ["/a.1111111111111111/"], large: { "/a.1111111111111111/big": engine, "/a.1111111111111111/wrong": await hash("whole") } });
    for (const path of ["/a.1111111111111111/big", "/a.1111111111111111/small", "/a.1111111111111111/wrong"]) { await get(path); await get(path); }
    expect(asked).toEqual(["/a.1111111111111111/big", "/a.1111111111111111/small", "/a.1111111111111111/wrong", "/a.1111111111111111/wrong"]);
    expect(await get("/index.html")).toBe(null);
    asked.length = 0;
    await boot({ trees: ["/a.2222222222222222/"], large: { "/a.2222222222222222/big": engine } });
    expect(await get("/a.2222222222222222/big")).toBe("engine");
    expect(asked).toEqual([]);
    expect(rows.size).toBe(1);
  } finally { (globalThis as any).fetch = real; }
});
