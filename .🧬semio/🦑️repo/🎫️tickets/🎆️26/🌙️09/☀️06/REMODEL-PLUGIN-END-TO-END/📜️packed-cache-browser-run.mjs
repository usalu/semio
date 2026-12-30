import {build} from "esbuild";
import {readFile,mkdir} from "node:fs/promises";
import {createServer} from "node:http";
import {gzipSync} from "node:zlib";
import {createHash} from "node:crypto";
import assert from "node:assert/strict";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {repoPlaywrightBrowsersPath} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
const ticket=dirname(fileURLToPath(import.meta.url)), dir=join(ticket,"🗑️generated/28/packed-cache-fixture");await mkdir(dir,{recursive:true});
const delayMs=Number(process.env.PACKED_CACHE_DELAY_MS ?? 25);const out=join(dir,"loader.js");await build({entryPoints:[join(ticket,"📜️packed-cache-browser.ts")],outfile:out,bundle:true,platform:"browser",format:"esm",logLevel:"warning"});const js=await readFile(out);
const hash=bytes=>createHash("sha256").update(bytes).digest("hex"),payload=Buffer.concat(Array.from({length:32},(_,i)=>createHash("sha256").update(String(i)).digest()));
const wasm=Buffer.concat([Buffer.from([0,97,115,109,1,0,0,0,0,130,8,1,120]),payload]);assert.ok(WebAssembly.validate(wasm));
const compressed=gzipSync(wasm), chunks=[];for(let i=0;i<8;i++){const start=Math.floor(i*compressed.length/8),end=Math.floor((i+1)*compressed.length/8);chunks.push(compressed.subarray(start,end));}
const parts=chunks.map((data,i)=>({path:`part-${i}.gz`,bytes:data.length,sha256:hash(data)}));assert.equal(new Set(parts.map(p=>p.sha256)).size,8);
const manifest=JSON.stringify({schema:"fixture.v1",files:[{path:"core.wasm",bytes:wasm.length,sha256:hash(wasm),encoding:"gzip",encodedBytes:compressed.length,parts}]});let transfers=[];
let hangingRequests = 0, abandonedRequests = 0;
let refusePart = false;
let manifestRefusal = 0, abandonedManifests = 0;
let invalidRoster = false;
const server = createServer((req, res) => {
  const { pathname } = new URL(req.url, "http://local");
  res.setHeader("cache-control", "no-store");
  if (pathname === "/loader.js") {
    res.setHeader("content-type", "text/javascript");
    res.end(js);
  } else if (pathname === "/manifest.json") {
    if (manifestRefusal) {
      res.once("close", () => { if (!res.writableEnded) abandonedManifests++; });
      res.writeHead(manifestRefusal, { "content-type": "text/html" }).write("unfinished");
      return;
    }
    res.setHeader("content-type", "application/json");
    res.end(invalidRoster ? JSON.stringify({ schema: "fixture.v1", files: [null] }) : manifest);
  } else if (pathname.startsWith("/part-")) {
    const part = Number(pathname.slice(6, -3));
    res.setHeader("content-type", "application/octet-stream");
    if (refusePart && part === 0) {
      hangingRequests++;
      res.once("close", () => { if (!res.writableEnded) abandonedRequests++; });
      res.writeHead(503).write("loading failed");
      return;
    }
    transfers.push({ part, bytes: chunks[part].length });
    res.end(chunks[part]);
  } else {
    res.setHeader("content-type", "text/html");
    res.end("<!doctype html><script type=module src=/loader.js></script>");
  }
});
await new Promise(resolve=>server.listen(0,"127.0.0.1",resolve));process.env.PLAYWRIGHT_BROWSERS_PATH ??=repoPlaywrightBrowsersPath(process.cwd());const {chromium,webkit}=await import("@playwright/test");
const browserName = process.env.PACKED_CACHE_BROWSER ?? "chromium";
const engines = { chromium, webkit };
assert.ok(Object.hasOwn(engines, browserName));
const browser = await engines[browserName].launch({ headless: true });
const url = `http://127.0.0.1:${server.address().port}/`;
const transportOnly = process.env.PACKED_CACHE_TRANSPORT_ONLY === "1";
let cacheResults;
try {
 if (!transportOnly) {
 const page=await browser.newPage();await page.addInitScript(delay=>{const state={puts:0,completed:0,pending:0,matches:0,hits:0};window.cacheProbe=state;const put=Cache.prototype.put,match=Cache.prototype.match;Cache.prototype.put=async function(...args){state.puts++;state.pending++;try{if(delay)await new Promise(resolve=>setTimeout(resolve,delay));await put.apply(this,args);state.completed++;}finally{state.pending--;}};Cache.prototype.match=async function(...args){state.matches++;const result=await match.apply(this,args);if(result)state.hits++;return result;};},delayMs);
 await page.goto(url);await page.waitForFunction(()=>window.packedFixture);assert.equal(await page.evaluate(()=>window.packedFixture.load()),hash(payload));await page.waitForFunction(()=>window.cacheProbe.pending===0);const cold=await page.evaluate(async()=>({probe:window.cacheProbe,keys:await Promise.all((await caches.keys()).map(async name=>({name,count:(await (await caches.open(name)).keys()).length})))}));const coldNetwork=transfers;transfers=[];assert.equal(cold.probe.completed,cold.keys[0].count);assert.equal(coldNetwork.length,8);if(delayMs>0)assert.ok(cold.keys[0].count<8);
 await page.reload();await page.waitForFunction(()=>window.packedFixture);assert.equal(await page.evaluate(()=>window.packedFixture.load()),hash(payload));await page.waitForFunction(()=>window.cacheProbe.pending===0);const hot=await page.evaluate(async()=>({probe:window.cacheProbe,keys:await Promise.all((await caches.keys()).map(async name=>({name,count:(await (await caches.open(name)).keys()).length})))}));
 const hotNetwork=transfers;
 if (process.env.PACKED_CACHE_TRACE_WARM === "1") {
   const samples = await page.evaluate(async () => {
     const started = performance.now(), names = await caches.keys(), afterNames = performance.now();
     const cache = await caches.open(names[0]), afterOpen = performance.now();
     const keys = await cache.keys(), found = await Promise.all(keys.map(key => cache.match(key)));
     return { namesMs: afterNames - started, openMs: afterOpen - afterNames, matchCount: found.filter(Boolean).length,
       keys: keys.map(key => key.url), matchesMs: performance.now() - afterOpen };
   });
   console.log(JSON.stringify({ browserName, cold, hot, hotPartRequests: hotNetwork.length, samples }));
 }
 assert.equal(hot.probe.hits,cold.keys[0].count);assert.equal(hotNetwork.length,8-cold.keys[0].count);transfers=[];
 await page.evaluate(async()=>{const cache=await caches.open((await caches.keys())[0]);const key=(await cache.keys())[0], response=await cache.match(key), bytes=new Uint8Array(await response.arrayBuffer());bytes[0]^=255;await cache.put(key,new Response(bytes));});
 await page.reload();await page.waitForFunction(()=>window.packedFixture);assert.equal(await page.evaluate(()=>window.packedFixture.load()),hash(payload));await page.waitForFunction(()=>window.cacheProbe.pending===0);const corrupt=await page.evaluate(()=>window.cacheProbe),corruptNetwork=transfers;assert.equal(corruptNetwork.length,8-hot.keys[0].count+1);transfers=[];
 const storageCases={};for(const mode of ["match-refused","match-stalled","put-refused"]){const context=await browser.newContext(),other=await context.newPage();await other.addInitScript(mode=>{if(mode==="match-refused")Cache.prototype.match=async()=>{throw Error("injected storage refusal")};if(mode==="match-stalled")Cache.prototype.match=async()=>new Promise(()=>{});if(mode==="put-refused")Cache.prototype.put=async()=>{throw Error("injected write refusal")};},mode);await other.goto(url);await other.waitForFunction(()=>window.packedFixture);const start=Date.now();assert.equal(await other.evaluate(()=>window.packedFixture.load()),hash(payload));const elapsed=Date.now()-start;assert.equal(transfers.length,8);assert.ok(elapsed<3000);storageCases[mode]={elapsed,requests:transfers};transfers=[];await context.close();}
 cacheResults = { cold,coldNetwork,hot,hotNetwork,corrupt,corruptNetwork,storageCases };
 }
 if (transportOnly) {
   const context = await browser.newContext();
   try {
     const next = await context.newPage();
     await next.goto(url);
     const stored = await next.evaluate(async () => {
       const cache = await caches.open("portable-control");
       await cache.put("/direct-control", new Response("direct control"));
       return (await cache.match("/direct-control"))?.text();
     });
     assert.equal(stored, "direct control");
     await next.reload();
     const restored = await next.evaluate(async () => {
       const cache = await caches.open("portable-control");
       return (await cache.match("/direct-control"))?.text();
     });
     cacheResults = { directCachePersistedOnReload: restored === stored };
   } finally {
     await context.close();
   }
 }
 for (const [status, error] of [[404, /missing module/], [200, /missing module/], [503, /packed-core.network/]]) {
   const context = await browser.newContext();
   try {
     const next = await context.newPage(), previous = abandonedManifests;
     manifestRefusal = status;
     await next.goto(url);
     await next.waitForFunction(() => window.packedFixture);
     await assert.rejects(next.evaluate(() => window.packedFixture.load()), error);
     for (let grace = 0; abandonedManifests === previous && grace < 20; grace++) {
       await new Promise(resolve => setTimeout(resolve, 25));
     }
     assert.equal(abandonedManifests, previous + 1, String(status));
     if (status === 503) {
       manifestRefusal = 0;
       assert.equal(await next.evaluate(() => window.packedFixture.load()), hash(payload));
     }
   } finally {
     manifestRefusal = 0;
     await context.close();
   }
 }
 const invalidContext = await browser.newContext();
 try {
   const next = await invalidContext.newPage(), requests = transfers.length;
   invalidRoster = true;
   await next.goto(url);
   await next.waitForFunction(() => window.packedFixture);
   await assert.rejects(next.evaluate(() => window.packedFixture.load()), /packed-core.corrupt/);
   assert.equal(transfers.length, requests);
   invalidRoster = false;
   assert.equal(await next.evaluate(() => window.packedFixture.load()), hash(payload));
 } finally {
   invalidRoster = false;
   await invalidContext.close();
 }
 const failedContext = await browser.newContext();
 try {
   const failedPage = await failedContext.newPage();
   refusePart = true;
   await failedPage.goto(url);
   await failedPage.waitForFunction(() => window.packedFixture);
   await assert.rejects(failedPage.evaluate(() => window.packedFixture.load()), /packed-core.network/);
   assert.equal(hangingRequests, 2);
   for (let grace = 0; abandonedRequests < hangingRequests && grace < 20; grace++) {
     await new Promise(resolve => setTimeout(resolve, 25));
   }
   assert.equal(abandonedRequests, hangingRequests);
   refusePart = false;
   assert.equal(await failedPage.evaluate(() => window.packedFixture.load()), hash(payload));
 } finally {
   await failedContext.close();
 }
 console.log(JSON.stringify({browserName,wasmBytes:wasm.length,encodedBytes:compressed.length,parts:parts.length,writeDelayMs:delayMs,...cacheResults,hangingRequests,abandonedRequests,abandonedManifests}));
}finally{await browser.close();await new Promise(resolve=>server.close(resolve));}
