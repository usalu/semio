import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { JSDOM } from "jsdom";
import databaseCases from "./storage-worker-database.cases.json";
import { readFileSync } from "node:fs";
import texts from "./texts.json";
import savedCases from "./storage-worker-saved-page.cases.json";
import cacheTimeoutCases from "./storage-worker-cache-timeout.cases.json";
import cachePathCases from "./storage-worker-cache-path.cases.json";
import { declaredResponseLength, maximumPagesAssetBytes, parseRange, rangeResponse, responseLength } from "./range.mjs";

const workerSource = readFileSync(new URL("./storage-worker.ts", import.meta.url), "utf8")
  .replace('import { blake3Hex } from "semio:blake3";', "")
  .replace('import texts from "./texts.json";', "")
  .replace('import { declaredResponseLength, maximumPagesAssetBytes, parseRange, rangeResponse, responseLength } from "./range.mjs";', "");
const loadWorker = new Function("SEMIO_RELEASE", "texts", "parseRange", "rangeResponse", "responseLength", "declaredResponseLength", "maximumPagesAssetBytes", "blake3Hex", "setTimeout", "clearTimeout",
  new Bun.Transpiler({ loader: "ts" }).transformSync(workerSource));

/** 🧪️ Loads a fresh worker over the test's browser API adapters and the real byte-range implementation. */
function startWorker(release: unknown = { trees: [], large: {} }, schedule: unknown = setTimeout, cancel: unknown = clearTimeout): void {
  loadWorker(release, texts, parseRange, rangeResponse, responseLength, declaredResponseLength, maximumPagesAssetBytes, () => "", schedule, cancel);
}

test("two tabs: the second writer of an unseen version is refused, a re-read lets it through, a restarted worker refuses until a read", async () => {
  const rows = new Map<string, any>(), handlers: any = {};
  (globalThis as any).addEventListener = (type: string, handler: any) => (handlers[type] = handler);
  const later = (request: any, result: unknown) => queueMicrotask(() => { request.result = result; request.onsuccess?.(); });
  (globalThis as any).indexedDB = { open: () => {
    const request: any = {};
    later(request, { transaction: () => {
      const change: any = {};
      const cursor = () => {
        const request: any = {}, keys = [...rows.keys()].sort();
        let index = 0;
        const step = () => {
          const key = keys[index++];
          let continued = false;
          request.result = key === undefined ? null : { key, value: rows.get(key), continue() { continued = true; queueMicrotask(step); } };
          request.onsuccess?.();
          if (!continued) change.oncomplete?.();
        };
        queueMicrotask(step);
        return request;
      };
      change.objectStore = () => ({
        openCursor: cursor, openKeyCursor: cursor,
        getKey: (key: string) => { const got: any = {}; later(got, rows.has(key) ? key : undefined); return got; },
        get: (key: string) => {
          const got: any = {};
          queueMicrotask(() => { got.result = rows.get(key); got.onsuccess?.(); change.oncomplete?.(); });
          return got;
        },
        put: (value: any, key: string) => void rows.set(key, value),
      });
      return change;
    } });
    return request;
  } };
  (globalThis as any).location = new URL("https://site.test/");
  startWorker();
  const call = async (clientId: string, method: string, body?: string) => { let reply!: Promise<Response>; handlers.fetch({ clientId, request: new Request("https://site.test/semio-backbone?uri=a&documentId=d", { method, body }), respondWith: (value: Promise<Response>) => (reply = value) }); const response = await reply; return [response.status, await response.text()]; };
  expect((await call("A", "PUT", "one"))[0]).toBe(200);
  expect((await call("B", "PUT", "two"))[0]).toBe(409);
  expect((await call("B", "GET"))[1]).toBe("one");
  expect((await call("B", "PUT", "two"))[0]).toBe(200);
  expect((await call("A", "PUT", "three"))[0]).toBe(409);
  expect((await call("A", "GET"))[1]).toBe("two");
  startWorker();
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
  const hash = async (text: string) => [...new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text)))].map(byte => byte.toString(16).padStart(2, "0")).join("");
  const at = (key: string) => new URL(key, "https://site.test/").href;
  (globalThis as any).addEventListener = (type: string, handler: any) => (handlers[type] = handler);
  (globalThis as any).location = new URL("https://site.test/");
  (globalThis as any).caches = { open: async () => ({ match: async (key: string) => rows.get(at(key))?.clone(), put: async (key: string, value: Response) => void rows.set(at(key), value), keys: async () => [...rows.keys()].map(url => new Request(url)), delete: async (request: Request) => rows.delete(request.url) }) };
  const real = globalThis.fetch;
  (globalThis as any).fetch = async (request: Request) => { const path = new URL(request.url).pathname; asked.push(path); return new Response(bodies[path]); };
  const boot = async (release: unknown) => {
    startWorker(release);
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


test("concurrent cold whole GETs share the pending verified fill", async () => {
  const handlers: any = {}, entries = new Map<string, Response>(), pending: Promise<unknown>[] = [];
  (globalThis as any).addEventListener = (type: string, handler: any) => (handlers[type] = handler);
  (globalThis as any).location = new URL("https://site.test/");
  (globalThis as any).caches = { open: async () => ({ match: async (key: string) => entries.get(key)?.clone(), put: async (key: string, value: Response) => void entries.set(key, value) }) };
  const real = globalThis.fetch; let count = 0, release!: () => void;
  const gate = new Promise<void>(done => release = done);
  (globalThis as any).fetch = async () => { count++; await gate; return new Response("immutable bytes"); };
  const send = () => { let response!: Promise<Response>; handlers.fetch({request:new Request("https://site.test/tree/asset"), respondWith:(value: Promise<Response>) => response=value, waitUntil:(value: Promise<unknown>)=>pending.push(value)}); return response; };
  try {
    startWorker({trees:["/tree/"],large:{}});
    const first = send(), second = send();
    await new Promise(done=>setTimeout(done,20));
    expect(count).toBe(1);
    release();
    expect(await (await first).text()).toBe("immutable bytes");
    expect(await (await second).text()).toBe("immutable bytes");
    await Promise.all(pending); expect(count).toBe(1);
  } finally { release(); (globalThis as any).fetch = real; }
});


test("failed verification or storage never shares an unverified response", async () => {
  const real=globalThis.fetch;
  try {
    for (const failure of ["digest", "quota", "network", "cache-open", "cache-match"] as const) {
      const handlers: any={}, entries=new Map<string,Response>(), pending:Promise<unknown>[]=[]; let count=0, release!:()=>void;
      const gate=new Promise<void>(done=>release=done);
      (globalThis as any).addEventListener=(type:string,handler:any)=>handlers[type]=handler;
      (globalThis as any).location=new URL("https://site.test/");
      (globalThis as any).caches={open:async()=>{if(failure==="cache-open")throw Error("unavailable");return {match:async(key:string)=>{if(failure==="cache-match")throw Error("unavailable");return entries.get(key)?.clone();},put:async(key:string,value:Response)=>{if(failure==="quota")throw Error("quota");entries.set(key,value);}};}};
      (globalThis as any).fetch=async()=>{const n=++count;await gate;if(failure==="network" && n===1)throw Error("offline");return new Response("immutable bytes");};
      startWorker({trees:["/tree/"],large:failure==="digest"?{"/tree/asset":"0".repeat(64)}:{}});
      const send=()=>{let response!:Promise<Response>;handlers.fetch({request:new Request("https://site.test/tree/asset"),respondWith:(x:Promise<Response>)=>response=x,waitUntil:(x:Promise<unknown>)=>pending.push(x)});return response;};
      const first=send(), second=send(); const firstOutcome=first.then(async r=>r.text(),()=>"failed"); const secondOutcome=second.then(async r=>r.text(),()=>"failed");
      await new Promise(done=>setTimeout(done,10));release();
      const results=await Promise.all([firstOutcome,secondOutcome]); await Promise.all(pending);
      expect(count).toBe(2); expect(results.filter(x=>x==="immutable bytes").length).toBe(failure==="network"?1:2); expect(entries.size).toBe(0);
    }
  } finally { (globalThis as any).fetch=real; }
});

test("conditional, partial and uncached requests bypass a concurrent fill", async () => {
  const real=globalThis.fetch, handlers:any={}, entries=new Map<string,Response>(), pending:Promise<unknown>[]=[]; let calls:Request[]=[]; let release!:()=>void;
  const gate=new Promise<void>(done=>release=done);
  (globalThis as any).addEventListener=(type:string,handler:any)=>handlers[type]=handler;
  (globalThis as any).location=new URL("https://site.test/");
  (globalThis as any).caches={open:async()=>({match:async(key:string)=>entries.get(key)?.clone(),put:async(key:string,value:Response)=>void entries.set(key,value)})};
  (globalThis as any).fetch=async(request:Request)=>{calls.push(request);await gate; return request.headers.has("range")?new Response("part",{status:206,headers:{"content-range":"bytes 0-3/15"}}):new Response("immutable bytes");};
  const send=(init?:RequestInit)=>{let response!:Promise<Response>;handlers.fetch({request:new Request("https://site.test/tree/asset",init),respondWith:(x:Promise<Response>)=>response=x,waitUntil:(x:Promise<unknown>)=>pending.push(x)});return response;};
  try {
    startWorker({trees:["/tree/"],large:{}});
    const first=send(), conditional=send({headers:{"if-none-match":'"tag"'}}), partial=send({headers:{range:"bytes=0-3","if-range":'"tag"'}}), uncached=send({cache:"no-store"});
    await new Promise(done=>setTimeout(done,10));expect(calls.length).toBe(4);release();
    expect(await (await first).text()).toBe("immutable bytes");expect((await conditional).status).toBe(200);const range=await partial;expect(range.status).toBe(206);expect(await range.text()).toBe("part");await uncached;await Promise.all(pending);
    expect((await send({headers:{"if-none-match":'"tag"'}})).status).toBe(200);expect(calls.length).toBe(5);
  } finally { release();(globalThis as any).fetch=real; }
});


test("leader receives a stream before verification completes", async () => {
  const real=globalThis.fetch, handlers:any={}, entries=new Map<string,Response>(), pending:Promise<unknown>[]=[];let finish!:()=>void, count=0;
  const gate=new Promise<void>(done=>finish=done);
  (globalThis as any).addEventListener=(type:string,handler:any)=>handlers[type]=handler;
  (globalThis as any).location=new URL("https://site.test/");
  (globalThis as any).caches={open:async()=>({match:async(key:string)=>entries.get(key)?.clone(),put:async(key:string,value:Response)=>void entries.set(key,value)})};
  (globalThis as any).fetch=async()=>{count++;let i=0;return new Response(new ReadableStream({async pull(controller){if(i++===0)controller.enqueue(new TextEncoder().encode("first"));else{await gate;controller.enqueue(new TextEncoder().encode("last"));controller.close();}}}));};
  const send=()=>{let response!:Promise<Response>;handlers.fetch({request:new Request("https://site.test/tree/stream"),respondWith:(x:Promise<Response>)=>response=x,waitUntil:(x:Promise<unknown>)=>pending.push(x)});return response;};
  try {startWorker({trees:["/tree/"],large:{}});const leader=await send();const reader=leader.body!.getReader();expect(new TextDecoder().decode((await reader.read()).value)).toBe("first");const follower=send();await new Promise(done=>setTimeout(done,10));expect(count).toBe(1);expect(entries.size).toBe(0);finish();expect(new TextDecoder().decode((await reader.read()).value)).toBe("last");expect(await (await follower).text()).toBe("firstlast");await Promise.all(pending);expect(count).toBe(1);} finally {finish();(globalThis as any).fetch=real;}
});

test("responses that vary, represent a range or have a mismatched length are never cached", async () => {
  const real=globalThis.fetch;
  try {for(const headers of [{vary:"accept-language"},{"content-range":"bytes 0-3/15"},{"content-length":"20"}]){const handlers:any={}, entries=new Map<string,Response>(), pending:Promise<unknown>[]=[];let count=0;
    (globalThis as any).addEventListener=(type:string,handler:any)=>handlers[type]=handler;(globalThis as any).location=new URL("https://site.test/");(globalThis as any).caches={open:async()=>({match:async(key:string)=>entries.get(key)?.clone(),put:async(key:string,value:Response)=>void entries.set(key,value)})};(globalThis as any).fetch=async()=>{count++;return new Response("bytes",{headers});};
    startWorker({trees:["/tree/"],large:{}});const send=()=>{let response!:Promise<Response>;handlers.fetch({request:new Request("https://site.test/tree/asset"),respondWith:(x:Promise<Response>)=>response=x,waitUntil:(x:Promise<unknown>)=>pending.push(x)});return response;};
    expect(await (await send()).text()).toBe("bytes");await Promise.all(pending);expect(entries.size).toBe(0);expect(await (await send()).text()).toBe("bytes");await Promise.all(pending);expect(count).toBe(2);
  }} finally {(globalThis as any).fetch=real;}
});


test("historical cached asset is fully verified before offline range promotion", async () => {
  const real=globalThis.fetch, handlers:any={}, entries=new Map<string,Response>(), pending:Promise<unknown>[]=[]; let network=0;
  const data="0123456789abcdefmore", full=[...new Uint8Array(await crypto.subtle.digest("SHA-256",new TextEncoder().encode(data)))].map(x=>x.toString(16).padStart(2,"0")).join(""), prefix=full.slice(0,16);
  (globalThis as any).addEventListener=(type:string,handler:any)=>handlers[type]=handler;(globalThis as any).location=new URL("https://site.test/");(globalThis as any).clients={claim:async()=>{}};
  const at=(key:string)=>new URL(key,"https://site.test/").href;
  (globalThis as any).caches={open:async()=>({match:async(key:string)=>entries.get(at(key))?.clone(),put:async(key:string,value:Response)=>void entries.set(at(key),value),keys:async()=>[...entries.keys()].map(x=>new Request(x)),delete:async(r:Request)=>entries.delete(r.url)})};
  (globalThis as any).fetch=async()=>{network++;throw Error("offline");};
  const send=()=>{let response!:Promise<Response>;handlers.fetch({request:new Request("https://site.test/old/asset",{headers:{range:"bytes=0-3"}}),respondWith:(x:Promise<Response>)=>response=x,waitUntil:(x:Promise<unknown>)=>pending.push(x)});return response;};
  try {entries.set(at("/semio-release/"+prefix),new Response(data));startWorker({trees:["/old/"],large:{"/old/asset":full},aliases:{[full]:prefix}});let activation!:Promise<unknown>;handlers.activate({waitUntil:(x:Promise<unknown>)=>activation=x});await activation;expect(entries.has(at("/semio-release/"+prefix))).toBe(true);const response=await send();expect(response.status).toBe(206);expect(await response.text()).toBe("0123");expect(entries.has(at("/semio-release/"+full))).toBe(true);expect(network).toBe(0);entries.delete(at("/semio-release/"+full));entries.set(at("/semio-release/"+prefix),new Response("forged"));await expect(send()).rejects.toThrow("offline");expect(network).toBe(1);} finally {(globalThis as any).fetch=real;}
});


test("full-digest previous cache serves offline range without network", async () => {
 const real=globalThis.fetch, handlers:any={}, entries=new Map<string,Response>();let network=0;const data="0123456789abcdefmore", full=[...new Uint8Array(await crypto.subtle.digest("SHA-256",new TextEncoder().encode(data)))].map(x=>x.toString(16).padStart(2,"0")).join("");
 (globalThis as any).addEventListener=(type:string,handler:any)=>handlers[type]=handler;(globalThis as any).location=new URL("https://site.test/");(globalThis as any).caches={open:async()=>({match:async(key:string)=>entries.get(key)?.clone(),put:async(key:string,value:Response)=>void entries.set(key,value)})};(globalThis as any).fetch=async()=>{network++;throw Error("offline");};
 try {entries.set("/semio-release/"+full,new Response(data,{headers:{"content-length":String(data.length)}}));startWorker({trees:["/old/"],large:{"/old/asset":full}});let reply!:Promise<Response>;handlers.fetch({request:new Request("https://site.test/old/asset",{headers:{range:"bytes=0-3"}}),respondWith:(x:Promise<Response>)=>reply=x,waitUntil:()=>{}});const response=await reply;expect(response.status).toBe(206);expect(await response.text()).toBe("0123");expect(network).toBe(0);}finally{(globalThis as any).fetch=real;}
});


test("full-digest decoded asset with Accept-Encoding Vary is shared only after digest verification", async () => {
 const real=globalThis.fetch,handlers:any={},entries=new Map<string,Response>(),pending:Promise<unknown>[]=[];const data="decoded response body",full=[...new Uint8Array(await crypto.subtle.digest("SHA-256",new TextEncoder().encode(data)))].map(x=>x.toString(16).padStart(2,"0")).join("");let requests=0;
 (globalThis as any).addEventListener=(type:string,handler:any)=>handlers[type]=handler;(globalThis as any).location=new URL("https://site.test/");(globalThis as any).caches={open:async()=>({match:async(key:string)=>entries.get(key)?.clone(),put:async(key:string,value:Response)=>void entries.set(key,value)})};(globalThis as any).fetch=async()=>{requests++;return new Response(data,{headers:{vary:" Accept-Encoding ","content-encoding":"gzip","content-length":"3"}});};
 const send=()=>{let response!:Promise<Response>;handlers.fetch({request:new Request("https://site.test/tree/asset"),respondWith:(x:Promise<Response>)=>response=x,waitUntil:(x:Promise<unknown>)=>pending.push(x)});return response;};
 try {startWorker({trees:["/tree/"],large:{"/tree/asset":full}});expect(await (await send()).text()).toBe(data);await Promise.all(pending);expect(entries.has("/semio-release/"+full)).toBe(true);expect(await (await send()).text()).toBe(data);expect(requests).toBe(1);const cached=entries.get("/semio-release/"+full)!;expect(cached.headers.get("content-encoding")).toBeNull();expect(cached.headers.get("content-length")).toBe(String(data.length));}finally{(globalThis as any).fetch=real;}
});


test("vary exception rejects mixed fields, unpinned paths and mismatched decoded bytes", async () => {
 const real=globalThis.fetch, data="decoded response body",full=[...new Uint8Array(await crypto.subtle.digest("SHA-256",new TextEncoder().encode(data)))].map(x=>x.toString(16).padStart(2,"0")).join("");
 try {for(const [vary,pin] of [["Accept-Encoding, Accept-Language",full],["*",full],["Accept-Encoding",null],["Accept-Encoding","0".repeat(64)]] as const) {const handlers:any={},entries=new Map<string,Response>(),pending:Promise<unknown>[]=[];let calls=0;(globalThis as any).addEventListener=(type:string,handler:any)=>handlers[type]=handler;(globalThis as any).location=new URL("https://site.test/");(globalThis as any).caches={open:async()=>({match:async(key:string)=>entries.get(key)?.clone(),put:async(key:string,value:Response)=>void entries.set(key,value)})};(globalThis as any).fetch=async()=>{calls++;return new Response(data,{headers:{vary}});};startWorker({trees:["/tree/"],large:pin?{"/tree/a":pin}:{}});const send=()=>{let reply!:Promise<Response>;handlers.fetch({request:new Request("https://site.test/tree/a"),respondWith:(x:Promise<Response>)=>reply=x,waitUntil:(x:Promise<unknown>)=>pending.push(x)});return reply;};expect(await (await send()).text()).toBe(data);await Promise.all(pending);expect(entries.size).toBe(0);expect(await (await send()).text()).toBe(data);await Promise.all(pending);expect(calls).toBe(2);}} finally {(globalThis as any).fetch=real;}
});

type TestRow = { bytes: ArrayBuffer; changedAtMs: number; version: number };
function documentDatabaseHarness(failSynchronously = false) {
  const handlers: Record<string, (event: any) => void> = {};
  const requests: any[] = [];
  let opens = 0;
  Object.assign(globalThis, {
    addEventListener: (type: string, handler: (event: any) => void) => handlers[type] = handler,
    location: new URL("https://site.test"),
    indexedDB: { open() {
      opens++;
      if (failSynchronously && opens === 1) throw new DOMException("temporarily denied", "SecurityError");
      const request = {} as any;
      requests.push(request);
      return request;
    } },
  });
  const replyWith = (index: number, rows: Map<string, TestRow>) => {
    const db = {
      closed: 0,
      onclose: undefined as (() => void) | undefined,
      onversionchange: undefined as (() => void) | undefined,
      close() { this.closed++; },
      transaction() {
        const change: any = {};
        change.objectStore = () => ({
          get(key: string) {
            const got = {} as any;
            queueMicrotask(() => { got.result = rows.get(key); got.onsuccess?.(); change.oncomplete?.(); });
            return got;
          },
          put(value: TestRow, key: string) { rows.set(key, value); },
        });
        return change;
      },
    };
    requests[index].result = db;
    requests[index].onsuccess?.();
    return db;
  };
  const call = (method: string, body?: string) => {
    let reply: Promise<Response> | undefined;
    handlers.fetch!({
      clientId: "tab", request: new Request("https://site.test/semio-backbone?uri=a&documentId=d", { method, body }),
      respondWith: (response: Promise<Response>) => { reply = response; },
    });
    if (!reply) throw Error("No database response");
    return reply;
  };
  const clock = new Map<number, () => void>();
  let nextTimer = 0;
  startWorker(undefined, (callback: () => void) => { clock.set(++nextTimer, callback); return nextTimer; }, (id: number) => clock.delete(id));
  return { requests, replyWith, call, clock, get opens() { return opens; } };
}

const key = JSON.stringify(["a", "d"]);
const stored = (content: string, version: number): TestRow => ({ bytes: new TextEncoder().encode(content).buffer, changedAtMs: 1, version });
const observe = (reply: Promise<Response>) => Promise.race([reply, Bun.sleep(80).then(() => null)]);

test(databaseCases.connection.name, async () => {
  const row = databaseCases.connection;
  const h = documentDatabaseHarness();
  const first = h.call("GET");
  const retired = h.replyWith(0, new Map([[key, stored(row.first, row.version)]]));
  expect(await (await first).text()).toBe(row.first);
  retired.onversionchange?.();
  const write = h.call("PUT", "stale");
  await Bun.sleep(0);
  const reopened = new Map([[key, stored(row.replacement, row.version)]]);
  h.replyWith(1, reopened);
  expect((await write).status).toBe(row.expectedStatus);
  expect(new TextDecoder().decode(reopened.get(key)!.bytes)).toBe(row.replacement);
  retired.onclose?.();
  const read = await observe(h.call("GET"));
  expect(await read?.text()).toBe(row.replacement);
  expect(h.opens).toBe(2);
  expect(h.clock.size).toBe(0);
  using db = new Database(":memory:");
  expect(db.query("SELECT (?1 = ?2 AND ?3 = ?4) AS allowed").get(row.version, row.version, 1, 2)).toEqual({ allowed: 0 });
});

test(databaseCases.sync.name, async () => {
  const h = documentDatabaseHarness(true);
  expect((await h.call("GET")).status).toBe(databaseCases.sync.firstStatus);
  const next = h.call("GET");
  expect(h.opens).toBe(2);
  h.replyWith(0, new Map([[key, stored("saved", 1)]]));
  expect((await next).status).toBe(200);
  expect(h.clock.size).toBe(0);
});

for (const row of databaseCases.temporary) test(row.name, async () => {
  const h = documentDatabaseHarness();
  const first = h.call("GET"), second = h.call("GET");
  expect(h.opens).toBe(1);
  if (row.event === "blocked") h.requests[0].onblocked?.();
  else {
    expect(h.clock.size).toBe(1);
    const [id, expire] = h.clock.entries().next().value!;
    h.clock.delete(id);
    expire();
  }
  expect((await observe(first))?.status).toBe(row.expectedStatus);
  expect((await observe(second))?.status).toBe(row.expectedStatus);
  expect((await h.call("GET")).status).toBe(row.expectedStatus);
  expect(h.opens).toBe(1);
  const late = h.replyWith(0, new Map([[key, stored("discarded", 1)]]));
  expect(late.closed).toBe(1);
  const next = h.call("GET");
  const active = h.replyWith(1, new Map([[key, stored("saved", 1)]]));
  expect(await (await next).text()).toBe("saved");
  expect(h.opens).toBe(2);
  expect(active.closed).toBe(0);
  expect(h.clock.size).toBe(0);
});

test("optional release cache operations cannot strand editor startup", async () => {
  for (const phase of cacheTimeoutCases) {
    const timers = new Map<number, { callback: () => void; delay: number }>();
    const handlers: Record<string, (event: any) => void> = {};
    const events: Promise<unknown>[] = [], entries = new Map<string, Response>();
    const permanent = new Promise<never>(() => {});
    const originalFetch = globalThis.fetch;
    let next = 0, fetches = 0, writes = 0;
    Object.assign(globalThis, {
      addEventListener: (type: string, handler: (event: any) => void) => handlers[type] = handler,
      location: new URL("https://site.test"),
      clients: { claim: async () => {} },
      fetch: async () => { fetches++; return new Response("immutable"); },
      caches: { open: async () => phase.name === "open" ? permanent : {
        match: async (key: string) => phase.name === "match" ? permanent : entries.get(key)?.clone(),
        put: async (key: string, value: Response) => {
          writes++;
          if (phase.name === "put" && writes === 1) return permanent;
          entries.set(key, value);
        },
        keys: async () => phase.name === "evict" ? permanent : [],
      } },
    });
    try {
      startWorker({ trees: ["/tree/"], large: {} },
        (callback: () => void, delay: number) => { const id = ++next; timers.set(id, { callback, delay }); return id; },
        (id: number) => timers.delete(id));
      const send = () => {
        let response!: Promise<Response>;
        handlers.fetch!({
          request: new Request("https://site.test/tree/core"), respondWith: (reply: Promise<Response>) => { response = reply; },
          waitUntil: (settled: Promise<unknown>) => events.push(settled),
        });
        return response;
      };
      if (phase.name === "evict") handlers.activate!({ waitUntil: (settled: Promise<unknown>) => events.push(settled) });
      const first = phase.name === "evict" ? undefined : send();
      const follower = phase.name === "put" ? send() : undefined;
      await Bun.sleep(0);
      expect(fetches, phase.name).toBe(phase.fetchesBefore);
      const deadline = [...timers].find(([, timer]) => timer.delay === phase.deadlineMs);
      expect(deadline, phase.name).toBeDefined();
      timers.delete(deadline![0]);
      deadline![1].callback();
      if (first) expect(await (await first).text()).toBe("immutable");
      if (follower) expect(await (await follower).text()).toBe("immutable");
      await Promise.all(events);
      expect(fetches, phase.name).toBe(phase.fetchesAfter);
      expect(timers.size, phase.name).toBe(0);
    } finally { globalThis.fetch = originalFetch; }
  }
});

test("a verified historical asset still serves offline while its promotion is stalled", async () => {
  const timers = new Map<number, () => void>();
  const handlers: Record<string, (event: any) => void> = {};
  const waiters: Promise<unknown>[] = [];
  const originalFetch = globalThis.fetch;
  const data = "local immutable component";
  const digest = Buffer.from(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(data))).toString("hex");
  const prefix = digest.slice(0, 16);
  let next = 0, writes = 0, online = 0;
  Object.assign(globalThis, {
    addEventListener: (type: string, handler: (event: any) => void) => handlers[type] = handler,
    location: new URL("https://site.test"),
    fetch: async () => { online++; throw Error("offline"); },
    caches: { open: async () => ({
      match: async (key: string) => key === "/semio-release/" + prefix ? new Response(data) : undefined,
      put: async () => { writes++; return new Promise(() => {}); },
    }) },
  });
  try {
    startWorker({ trees: ["/tree/"], large: { "/tree/core": digest }, aliases: { [digest]: prefix } },
      (callback: () => void) => { timers.set(++next, callback); return next; }, (id: number) => timers.delete(id));
    let received: Promise<Response> | undefined;
    handlers.fetch!({
      request: new Request("https://site.test/tree/core", { headers: { range: "bytes=0-4" } }),
      respondWith: (response: Promise<Response>) => { received = response; },
      waitUntil: (settled: Promise<unknown>) => waiters.push(settled),
    });
    const reply = await observe(received!);
    expect(reply?.status).toBe(206);
    expect(await reply?.text()).toBe("local");
    expect(online).toBe(0);
    expect(writes).toBe(1);
    expect(timers.size).toBe(1);
    const [id, expire] = timers.entries().next().value!;
    timers.delete(id);
    expire();
    await Promise.all(waiters);
    expect(timers.size).toBe(0);
  } finally { globalThis.fetch = originalFetch; }
});

test("saved-copy recovery reads one bounded page and HEAD never loads a document body", async () => {
  const handlers: Record<string, (event: any) => void> = {};
  const rows = new Map<string, unknown>();
  const reference = (id: string) => JSON.stringify(["local", id]);
  for (let i=0;i<savedCases.valid;i++) rows.set(reference("model-"+String(i).padStart(2,"0")), stored("archive-"+i, 1));
  rows.set(reference("bad-date"), { bytes: new Uint8Array([0]).buffer, changedAtMs: Number.NaN });
  rows.set(reference("bad-bytes"), { changedAtMs: 1 });
  rows.set("bad-key", stored("other", 1));
  let bodyReads=0;
  Object.assign(globalThis, {
    addEventListener: (type: string, handler: (event: any) => void) => handlers[type]=handler,
    location:new URL("https://site.test"),
    IDBKeyRange:{ lowerBound:(lower:string, open:boolean)=>({lower,open}) },
    indexedDB:{ open(){
      const request:any={};
      const makeCursor=(change:any, load:boolean, lower?:{lower:string;open:boolean})=>{
        const cursor:any={};
        const keys=[...rows.keys()].sort().filter(key=>!lower||key>lower.lower||key===lower.lower&&!lower.open);
        let index=0, stepped=false;
        const step=()=>{
          stepped=false;
          const key=keys[index++];
          cursor.result=key===undefined?null:{
            key, get value(){expect(load).toBe(true);bodyReads++;return rows.get(key);},
            continue(){stepped=true;queueMicrotask(step);},
          };
          cursor.onsuccess?.();
          if(!stepped)change.oncomplete?.();
        };
        queueMicrotask(step);
        return cursor;
      };
      request.result={ transaction(){
        const change:any={};
        change.objectStore=()=>({
          get(key:string){bodyReads++;const q:any={};queueMicrotask(()=>{q.result=rows.get(key);q.onsuccess?.();});return q;},
          getKey(key:string){const q:any={};queueMicrotask(()=>{q.result=rows.has(key)?key:undefined;q.onsuccess?.();});return q;},
          getAllKeys(){const q:any={};queueMicrotask(()=>{q.result=[...rows.keys()];q.onsuccess?.();});return q;},
          openKeyCursor(){return makeCursor(change,false);},
          openCursor(lower?:{lower:string;open:boolean}){return makeCursor(change,true,lower);},
        });
        return change;
      } };
      queueMicrotask(()=>request.onsuccess?.());
      return request;
    } },
  });
  startWorker();
  const call=(path:string,method="GET")=>{
    let response!:Promise<Response>;
    handlers.fetch!({request:new Request("https://site.test"+path,{method}),respondWith:(reply:Promise<Response>)=>response=reply});
    return response;
  };
  expect((await call("/semio-documents","HEAD")).status).toBe(200);
  const head = await call("/semio-documents/raw?uri=local&documentId=model-00","HEAD");
  expect(head.status).toBe(200);
  expect((await head.arrayBuffer()).byteLength).toBe(0);
  expect((await call("/semio-documents/raw?uri=local&documentId=absent","HEAD")).status).toBe(404);
  expect(bodyReads).toBe(0);
  const page=await call("/semio-documents");
  expect(page.status).toBe(200);
  const html=await page.text();
  expect((html.match(/<li>/gu)??[]).length).toBe(savedCases.firstPage);
  expect(bodyReads).toBeLessThanOrEqual(savedCases.firstPage+1);
  expect(html).toContain("bad-date");
  expect(html).not.toContain("bad-bytes");
  expect(html).not.toContain("bad-key");
  const next=html.match(/href="(\/semio-documents\?after=[^"]+)"/u)?.[1];
  expect(next).toBeDefined();
  const last=await (await call(next!)).text();
  expect((last.match(/<li>/gu)??[]).length).toBe(savedCases.lastPage);
  expect(last).not.toContain("model-00");
  expect(last).toContain("model-27");
  expect((await call("/semio-documents?after=malformed")).status).toBe(400);
  const ids = (markup: string) => {
    const dom = new JSDOM(markup, { url: "https://site.test" });
    try { return Array.from(dom.window.document.querySelectorAll<HTMLAnchorElement>("li a"), link => new URL(link.href).searchParams.get("documentId")); }
    finally { dom.window.close(); }
  };
  const download=await call("/semio-documents/raw?uri=local&documentId=model-27");
  expect(await download.text()).toBe("archive-27");
  using db=new Database(":memory:");
  const downloadable = JSON.stringify([...rows].flatMap(([key, row]) => key.startsWith("[") && (row as TestRow).bytes instanceof ArrayBuffer ? [JSON.parse(key)[1]] : []));
  const expected = db.query("SELECT value AS id FROM json_each(?1) ORDER BY value LIMIT ?2 OFFSET ?3");
  expect(ids(html)).toEqual(expected.all(downloadable, savedCases.firstPage, 0).map(row => (row as { id: string }).id));
  expect(ids(last)).toEqual(expected.all(downloadable, savedCases.lastPage, savedCases.firstPage).map(row => (row as { id: string }).id));
});

test("a startup cache receipt checks immutable keys and byte lengths without reading bodies", async () => {
  const handlers: Record<string, (event: any) => void> = {};
  const matches: string[] = [];
  const full = "d".repeat(64);
  const bytes = new Map<string, number>([["/semio-release/"+full, 41], ["/tree/chunk", 12]]);
  Object.assign(globalThis, {
    addEventListener:(type:string,handler:(event:any)=>void)=>handlers[type]=handler,
    location:new URL("https://site.test"),
    caches:{open:async()=>({match:async(key:string)=>{
      matches.push(key);
      const size=bytes.get(key);
      if(size===undefined)return undefined;
      return {status:200,headers:new Headers({"content-length":String(size)}),arrayBuffer(){throw Error("cache receipt read a body");}};
    }})},
  });
  startWorker({trees:["/tree/"],large:{"/tree/core":full}});
  const send=async(files:unknown)=>{
    let reply: unknown, pending:Promise<unknown>|undefined;
    handlers.message!({
      data:{kind:"semio.release-cache",files},ports:[{postMessage:(answer:unknown)=>{reply=answer;}}],
      waitUntil:(operation:Promise<unknown>)=>{pending=operation;},
    });
    await pending;
    return reply;
  };
  expect(await send([{path:"/tree/core",size:41},{path:"/tree/chunk",size:12}])).toEqual(["/tree/core","/tree/chunk"]);
  expect(matches.sort()).toEqual(["/semio-release/"+full,"/tree/chunk"]);
  expect(await send([{path:"/tree/core",size:40}])).toEqual([]);
  expect(await send([{path:"/unpublished/core",size:41}])).toEqual([]);
  expect(await send([{path:"/tree/core?preview=1",size:41}])).toEqual([]);
});

test("malformed URL escapes cannot stop release cache eviction or intercept a request", async () => {
  const handlers: Record<string, (event: any) => void> = {};
  const rows = new Set(cachePathCases.map(row => row.url));
  const reference = new JSDOM("").window;
  try {
    for (const row of cachePathCases) expect(new reference.URL(row.url).pathname).toBe(row.pathname);
  } finally { reference.close(); }
  Object.assign(globalThis, {
    addEventListener: (type: string, handler: (event: any) => void) => handlers[type] = handler,
    location: new URL("https://site.test/"),
    clients: { claim: async () => {} },
    caches: { open: async () => ({
      keys: async () => [...rows].map(url => new Request(url)),
      delete: async (request: Request) => rows.delete(request.url),
      match: async () => new Response(null, { headers: { "content-length": "0" } }),
    }) },
  });
  startWorker({ trees: ["/current/"], large: {} });
  let activated!: Promise<unknown>;
  handlers.activate!({ waitUntil: (result: Promise<unknown>) => { activated = result; } });
  await activated;
  expect([...rows]).toEqual(cachePathCases.filter(row => row.retained).map(row => row.url));
  for (const row of cachePathCases) {
    let routed: Promise<Response> | undefined;
    handlers.fetch!({
      request: new Request(row.url, { method: "HEAD" }),
      respondWith: (response: Promise<Response>) => { routed = response; },
    });
    expect(routed !== undefined).toBe(row.routed);
    await routed;
  }
});
