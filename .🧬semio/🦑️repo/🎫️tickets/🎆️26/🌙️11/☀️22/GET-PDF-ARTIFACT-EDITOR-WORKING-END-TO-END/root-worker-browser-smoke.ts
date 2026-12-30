import { createHash } from "node:crypto";
import { mkdir, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";
import assert from "node:assert/strict";
import { rootWorkerEntry, ROOT_WORKER_PATH } from "./root-worker-entry.mjs";
import { workerSource } from "./root-worker-fixture.mjs";
import { servePagesStatic } from "./serve-pages-static";

const args = process.argv.slice(2), dry = args.includes("--dry-run"), clean = args.filter(x => x !== "--dry-run");
if (clean.length !== 2 || clean[0] !== "--run" || !/^[A-Za-z0-9][A-Za-z0-9_-]{0,40}$/.test(clean[1]!)) throw Error("Usage: root-worker-browser-smoke.ts --run <fresh-name> [--dry-run]");
const output = join(import.meta.dir, "🗑️generated", clean[1]!);
if (dry) { console.log(JSON.stringify({ output, browser:"chromium", origin:"127.0.0.1:ephemeral", memoryMb:700, fixture:"isolated scope, broker route, durable pin, offline cache, update" })); process.exit(0); }
await mkdir(output);
const site=join(output,"site"); await mkdir(join(site,"assets"),{recursive:true});
const texts={v1:"verified release one",v2:"verified release two"};
const hashes=Object.fromEntries(Object.entries(texts).map(([v,s])=>[v,createHash("sha256").update(s).digest("hex")]));
await writeFile(join(site,"index.html"),"<!doctype html><meta charset=utf-8><title>Worker scope smoke fixture</title>");
for(const [v,text] of Object.entries(texts)) await writeFile(join(site,"assets",`${v}.txt`),text);

for(const version of ["v1","v2"])await writeFile(join(site,"assets",`worker-${version}.js`),workerSource(version,hashes));
const entry=(version:string)=>rootWorkerEntry("http://127.0.0.1",`/assets/worker-${version}.js`,new Set(["/assets/worker-v1.js","/assets/worker-v2.js"]));
await writeFile(join(site,ROOT_WORKER_PATH.slice(1)),entry("v1"));
const server=await servePagesStatic(site), require=createRequire(join(process.cwd(),"package.json")), {chromium}=require("playwright") as typeof import("playwright");
let browser: import("playwright").Browser | undefined;
const evidence:Record<string,unknown>={origin:server.url.origin,hashes};
try {
 browser=await chromium.launch();const context=await browser.newContext({serviceWorkers:"allow"});const old=await context.newPage();
 await old.goto(server.url.href,{waitUntil:"domcontentloaded"});
 const first=await old.evaluate(async()=>{const reg=await navigator.serviceWorker.register('/semio-origin-worker.js',{scope:'/',type:'module',updateViaCache:'none'});await navigator.serviceWorker.ready;if(!navigator.serviceWorker.controller)await new Promise<void>((ok,no)=>{const timer=setTimeout(()=>no(Error('control timeout')),15000);navigator.serviceWorker.addEventListener('controllerchange',()=>{clearTimeout(timer);ok()},{once:true})});return {scope:reg.scope,script:reg.active?.scriptURL,controller:navigator.serviceWorker.controller?.scriptURL,registrations:(await navigator.serviceWorker.getRegistrations()).map(r=>r.scope)}});
 assert.equal(first.scope,server.url.href);assert.equal(first.script,new URL(ROOT_WORKER_PATH,server.url).href);assert.equal(first.controller,first.script);assert.deepEqual(first.registrations,[server.url.href]);evidence.first=first;
 const pin=async(page:import('playwright').Page)=>page.evaluate(async()=>{const c=navigator.serviceWorker.controller;if(!c)throw Error('no controller');return await new Promise<{version:string,client:string}>((ok,no)=>{const channel=new MessageChannel(),timer=setTimeout(()=>no(Error('pin timeout')),10000);channel.port1.onmessage=e=>{clearTimeout(timer);ok(e.data)};c.postMessage({type:'pin'},[channel.port2])})});
 const pin1=await pin(old);assert.equal(pin1.version,'v1');assert.equal(await (await old.request.get(new URL(ROOT_WORKER_PATH,server.url).href)).headers()['service-worker-allowed'] ?? null,null);
 await writeFile(join(site,ROOT_WORKER_PATH.slice(1)),entry("v2"));
 await old.evaluate(async()=>{const reg=await navigator.serviceWorker.getRegistration('/');if(!reg)throw Error('missing registration');await reg.update()});
 await old.waitForFunction(async()=>{const c=navigator.serviceWorker.controller;if(!c)return false;return await new Promise<boolean>(ok=>{const ch=new MessageChannel(),timer=setTimeout(()=>ok(false),1000);ch.port1.onmessage=e=>{clearTimeout(timer);ok(e.data.version==='v2')};c.postMessage({type:'status'},[ch.port2])})},undefined,{timeout:15000});
 const fresh=await context.newPage();await fresh.goto(server.url.href);await fresh.waitForFunction(()=>!!navigator.serviceWorker.controller);const pin2=await pin(fresh);assert.equal(pin2.version,'v2');assert.notEqual(pin1.client,pin2.client);
 await context.setOffline(true);
 const fetchPaths=async(page:import('playwright').Page)=>page.evaluate(async()=>({asset:await (await fetch('/_fixture/verified')).text(),broker:await (await fetch('/_semio/plugin-modules/smoke')).text(),unowned:await fetch('/documents/private.pdf').then(()=>false,()=>true)}));
 const oldOffline=await fetchPaths(old),newOffline=await fetchPaths(fresh);assert.deepEqual(oldOffline,{asset:texts.v1,broker:'broker-fixture:v2',unowned:true});assert.deepEqual(newOffline,{asset:texts.v2,broker:'broker-fixture:v2',unowned:true});
 const registrations=await fresh.evaluate(async()=>(await navigator.serviceWorker.getRegistrations()).map(r=>({scope:r.scope,active:r.active?.scriptURL})));assert.equal(registrations.length,1);assert.equal(registrations[0]!.scope,server.url.href);
 evidence.pins={old:pin1,new:pin2};evidence.offline={old:oldOffline,new:newOffline};evidence.registrations=registrations;evidence.pass=true;await context.close();
} catch (error) { evidence.error = error instanceof Error ? error.message : String(error); throw error; } finally { await browser?.close();server.stop(true);await writeFile(join(output,"result.json"),JSON.stringify(evidence,null,2)+"\n"); }
