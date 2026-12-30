import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
import { blake3Hex } from "@semio-tech/framework-hash";
import { launchChromium } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";
import { TRUSTED_PLUGIN_MODULE_SCHEMA, encodeTrustedPluginModuleBundleV1, validateTrustedPluginModuleBundleV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🧬️schema/🟦️.ts";

const enc = new TextEncoder(), sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const files = ["🌉️bridge.js", "🔣️.json", "🛂️.descriptor.semio", "🧾️receipt.json"].map((name,i) => {
  const bytes = enc.encode(i === 0 ? "export const fixture=1;\n" : "fixture " + i);
  return { path: "fixture/" + name, byteLength: bytes.length, sha256: sha(bytes), blake3: blake3Hex(bytes), bytes };
}).sort((a,b) => Buffer.compare(Buffer.from(a.path),Buffer.from(b.path)));
const descriptor=files.find(f=>f.path.endsWith("🛂️.descriptor.semio"))!,receipt=files.find(f=>f.path.endsWith("🧾️receipt.json"))!;
const hash="a".repeat(64),generation="b".repeat(64),next="c".repeat(64);
const source={pluginId:"stdio-video",packageId:"semio:stdio-video",version:"1.0.0",componentSha256:hash,descriptorByteSha256:descriptor.sha256,receiptSha256:receipt.sha256};
const bundle={schema:TRUSTED_PLUGIN_MODULE_SCHEMA,pluginId:source.pluginId,packageId:source.packageId,version:source.version,sourceComponentSha256:hash,sourceDescriptorByteSha256:descriptor.sha256,moduleDirectory:"fixture",entry:"fixture/🌉️bridge.js",files:files.map(({bytes,...f})=>f)};
validateTrustedPluginModuleBundleV1(bundle,source);
const manifest=encodeTrustedPluginModuleBundleV1(bundle),bundleSha256=sha(manifest);
const row={...source,dependencies:[],dialectArtifactKinds:[],extendsPluginId:null,bundleSha256,bundleByteLength:manifest.length,entry:bundle.entry};
const fixture={row,generation,next,manifest:[...manifest],files:files.map(f=>({...f,bytes:[...f.bytes]}))};
const built=await Bun.build({entrypoints:[fileURLToPath(new URL("./hub-custody-browser-entry.ts",import.meta.url))],target:"browser",format:"esm",plugins:[{name:"fixture-error-port",setup(build){build.onResolve({filter:/^@semio-tech\/framework$/},()=>({path:"framework",namespace:"fixture-error-port"}));build.onLoad({filter:/.*/,namespace:"fixture-error-port"},()=>({contents:"export class PluginModuleUnavailableError extends Error {}",loader:"js"}));}}]});
if(!built.success)throw new AggregateError(built.logs);
const js=await built.outputs[0]!.text();
let requests=0;
const server=Bun.serve({hostname:"127.0.0.1",port:0,fetch(req){const url=new URL(req.url),path=decodeURIComponent(url.pathname);if(path==="/fixture.js")return new Response(js,{headers:{"content-type":"text/javascript"}});const prefix="/hub/trusted-catalog/plugin-modules/"+bundleSha256;if(path===prefix){requests++;return new Response(manifest);}if(path.startsWith(prefix+"/")){requests++;const file=files.find(f=>f.path===path.slice(prefix.length+1));return file?new Response(file.bytes):new Response(null,{status:404});}return new Response("<!doctype html>",{headers:{"content-type":"text/html"}});}});
const browser=await launchChromium({executablePath:Bun.argv.find(x=>x.startsWith("--browser-executable="))?.slice(21),timeout:10000});
try {
 const context=await browser.newContext(),a=await context.newPage(),b=await context.newPage();
 await Promise.all([a.goto(server.url.href),b.goto(server.url.href)]);
 const setup=async(page:any)=>page.evaluate(async fixture=>{
   const api=await import("/fixture.js");
   const controller={postMessage:(_:unknown,ports:MessagePort[])=>ports[0].postMessage(true)},registration={active:controller};
   const serviceWorker={getRegistration:async()=>registration,register:async()=>registration,ready:Promise.resolve(),controller,addEventListener:()=>{},removeEventListener:()=>{}};
   const source=api.createHubPluginSource({hubMount:"/hub",storeWorkerUrl:"/worker.js",origin:location.origin,onNotice:()=>{},caches,locks:navigator.locks,serviceWorker});
   Object.assign(window,{api,fixture,source});
 },fixture);
 await Promise.all([setup(a),setup(b)]);
 await b.evaluate(async()=>{const {api,fixture}=window as any;const cache=await caches.open(api.PLUGIN_MODULE_STORE_V1.name);for(const file of fixture.files)await api.storePluginModuleBlobV1(cache,location.origin,file,new Uint8Array(file.bytes));await api.commitPluginModuleBundleV1(cache,location.origin,api.pluginModuleStoreRecordV1(fixture.generation,fixture.row,1),new Uint8Array(fixture.manifest));});
 await b.evaluate(()=>{const w=window as any,{api,fixture}=w;w.entered=false;w.release=new Promise<void>(r=>w.go=r);w.rotation=navigator.locks.request(api.PLUGIN_MODULE_STORE_V1.storeLock,{mode:"exclusive"},async()=>{await navigator.locks.request(api.PLUGIN_MODULE_STORE_V1.lockPrefix+fixture.row.bundleSha256,{mode:"exclusive",ifAvailable:true},lock=>{if(!lock)throw Error("unexpected held lock");});w.entered=true;await w.release;const cache=await caches.open(api.PLUGIN_MODULE_STORE_V1.name);return api.collectPluginModuleStoreGarbageV1(cache,location.origin,fixture.next,async()=>true);});});
 await b.waitForFunction(()=> (window as any).entered);
 await a.evaluate(()=>{const w=window as any;w.done=false;w.work=w.source.installProgram(w.fixture.generation,w.fixture.row,null,{signal:new AbortController().signal}).then((x:any)=>{w.result=x;w.done=true;},(e:any)=>{w.error=String(e);w.done=true;});});
 await a.waitForFunction(async()=>{const w=window as any;return (await navigator.locks.query()).pending?.some(x=>x.name===w.api.PLUGIN_MODULE_STORE_V1.storeLock);});assert.equal(await a.evaluate(()=> (window as any).done),false);
 await b.evaluate(async()=>{const w=window as any;w.go();await w.rotation;});
 await a.evaluate(async()=>{await (window as any).work;});
 const result=await a.evaluate(async()=>{const w=window as any;if(w.error)throw Error(w.error);const cache=await caches.open(w.api.PLUGIN_MODULE_STORE_V1.name);return {result:w.result,answer:await w.api.serveStoredPluginModuleFileV1(cache,location.origin,w.result.moduleUrl)};});
 assert.equal(result.result.source,"hub");assert.equal(result.answer.status,200);assert(requests>=5);
 const retained=await b.evaluate(async()=>{const w=window as any,{api,fixture}=w;const cache=await caches.open(api.PLUGIN_MODULE_STORE_V1.name);return navigator.locks.request(api.PLUGIN_MODULE_STORE_V1.storeLock,{mode:"exclusive"},()=>api.collectPluginModuleStoreGarbageV1(cache,location.origin,fixture.next,(record:any)=>navigator.locks.request(api.PLUGIN_MODULE_STORE_V1.lockPrefix+record.entry.bundleSha256,{mode:"exclusive",ifAvailable:true},lock=>lock!==null)));});
 assert.equal(retained.records.length,0);assert.equal((await a.evaluate(async()=>{const w=window as any,cache=await caches.open(w.api.PLUGIN_MODULE_STORE_V1.name);return w.api.serveStoredPluginModuleFileV1(cache,location.origin,w.result.moduleUrl);})).status,200);
 await context.close();
 const cancelContext=await browser.newContext(),c=await cancelContext.newPage(),d=await cancelContext.newPage();await Promise.all([c.goto(server.url.href),d.goto(server.url.href)]);await Promise.all([setup(c),setup(d)]);
 await d.evaluate(()=>{const w=window as any;w.entered=false;w.release=new Promise<void>(r=>w.go=r);w.guard=navigator.locks.request(w.api.PLUGIN_MODULE_STORE_V1.lockPrefix+w.fixture.row.bundleSha256,{mode:"exclusive"},async()=>{w.entered=true;await w.release;});});await d.waitForFunction(()=> (window as any).entered);
 await c.evaluate(()=>{const w=window as any;w.abort=new AbortController();w.work=w.source.installProgram(w.fixture.generation,w.fixture.row,null,{signal:w.abort.signal}).then(()=>false,()=>true);});
 await c.waitForFunction(async()=>{const w=window as any;return (await navigator.locks.query()).pending?.some(x=>x.name===w.api.PLUGIN_MODULE_STORE_V1.lockPrefix+w.fixture.row.bundleSha256&&x.mode==="shared");});await c.evaluate(()=> (window as any).abort.abort());assert.equal(await c.evaluate(()=> (window as any).work),true);
 await d.evaluate(async()=>{const w=window as any;w.go();await w.guard;});
 assert.equal(await c.evaluate(async()=>{const w=window as any;return navigator.locks.request(w.api.PLUGIN_MODULE_STORE_V1.lockPrefix+w.fixture.row.bundleSha256,{mode:"exclusive"},()=>true);}),true);
 await cancelContext.close();
 console.log("Chromium two-tab collector barrier, verified reinstallation, and cancelled queued custody passed");
} finally {await browser.close();server.stop(true);}
