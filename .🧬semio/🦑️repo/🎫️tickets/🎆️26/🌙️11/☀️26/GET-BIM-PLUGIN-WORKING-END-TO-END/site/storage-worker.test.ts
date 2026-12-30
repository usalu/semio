import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import texts from "./texts.json";
import { parseRange, rangeResponse, responseLength } from "./range.mjs";

const workerSource = readFileSync(new URL("./storage-worker.ts", import.meta.url), "utf8")
  .replace('import { blake3Hex } from "semio:blake3";', "")
  .replace('import texts from "./texts.json";', "")
  .replace('import { parseRange, rangeResponse, responseLength } from "./range.mjs";', "");
const loadWorker = new Function("SEMIO_RELEASE", "texts", "parseRange", "rangeResponse", "responseLength", "blake3Hex",
  new Bun.Transpiler({ loader: "ts" }).transformSync(workerSource));

/** 🧪️ Loads a fresh worker over the test's browser API adapters and the real byte-range implementation. */
function startWorker(release: unknown = { trees: [], large: {} }): void {
  loadWorker(release, texts, parseRange, rangeResponse, responseLength, () => "");
}

test("two tabs: the second writer of an unseen version is refused, a re-read lets it through, a restarted worker refuses until a read", async () => {
  const rows = new Map<string, any>(), handlers: any = {};
  (globalThis as any).addEventListener = (type: string, handler: any) => (handlers[type] = handler);
  const later = (request: any, result: unknown) => queueMicrotask(() => { request.result = result; request.onsuccess?.(); });
  (globalThis as any).indexedDB = { open: () => { const request: any = {}; later(request, { transaction: () => { const change: any = {}; change.objectStore = () => ({ getAllKeys: () => { const got: any = {}; queueMicrotask(() => { got.result = [...rows.keys()].sort(); got.onsuccess?.(); }); return got; }, get: (key: string) => { const got: any = {}; queueMicrotask(() => { got.result = rows.get(key); got.onsuccess?.(); change.oncomplete?.(); }); return got; }, put: (value: any, key: string) => void rows.set(key, value) }); return change; } }); return request; } };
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
