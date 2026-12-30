import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import assert from "node:assert/strict";
import { test } from "node:test";
import { releaseOwner } from "./offline-release-model.mjs";
import { createOfflineRuntime, staticPath } from "./offline-worker-draft.mjs";
const cases=JSON.parse(await readFile(new URL("./offline-worker-cases.json",import.meta.url)));
const schema=JSON.parse(await readFile(new URL("./offline-manifest.schema.json",import.meta.url)));
const Ajv=createRequire(import.meta.url)("ajv"), valid=new Ajv().compile(schema);
const hash=s=>createHash("sha256").update(s).digest("hex"), origin="https://pdf.example.test";
const core="/"+encodeURIComponent("🧶️bundles")+"/core.js";
function makeRelease(index,code) {
  const assets=[["/",index],["/index.html",index],[core,code]].map(([url,value])=>({url,length:Buffer.byteLength(value),sha256:hash(value)})).sort((a,b)=>a.url<b.url?-1:a.url>b.url?1:0);
  return {version:1,generation:hash(JSON.stringify({version:1,assets})),assets};
}
function harness() {
  const store=releaseOwner(), bodies=new Map();let responseBodies=new Map(), clockValue=0;
  const owner={
    async begin(manifest){ if(!store.begin(manifest.generation,manifest.assets.map(x=>({url:x.url,digest:x.sha256}))))throw Error("begin");bodies.set(manifest.generation,new Map());return manifest.generation; },
    async stage(token,asset,stream){ const bytes=Buffer.from(await new Response(stream).arrayBuffer());const sha256=hash(bytes);if(sha256===asset.sha256){assert.equal(store.receive(asset.url,sha256),true);bodies.get(token).set(asset.url,bytes.toString());}return {length:bytes.length,sha256}; },
    async commit(token){assert.equal(store.commit(),true)}, async cancel(token){store.cancel();bodies.delete(token)},
    async pinNavigation({clientId,resultingClientId,update,safe}){return store.navigate(resultingClientId,clientId||null,update,safe)?store.state().pins[resultingClientId]:null},
    async pinForClient(client){return store.state().pins[client]??null},
    async readVerified(gen,path){const body=bodies.get(gen)?.get(path);return body===undefined?null:new Response(body)},
    unavailable(reason){return new Response(reason,{status:503})}
  };
  const fetchStatic=async request=>{assert.equal(request.credentials,"omit");return new Response(responseBodies.get(new URL(request.url).pathname)??"bad")};
  const deps={origin,owner,fetchStatic,verifyManifest:async m=>valid(m)&&hash(JSON.stringify({version:1,assets:m.assets}))===m.generation,clock:{now:()=>clockValue}};
  return {store,owner,deps,select(index,code){responseBodies=new Map([["/",index],["/index.html",index],[core,code]])},tick(n){clockValue=n}};
}
const req=(path,mode="cors",method="GET",host=origin)=>({url:host+path,method,mode});
test("neutral static path boundary",()=>{for(const x of cases.paths)assert.equal(staticPath(x.path),x.expected,x.path)});
test("generation pin survives worker restart and safe update",async()=>{
 const h=harness(), r1=makeRelease("html 1","core 1"),r2=makeRelease("html 2","core 2"),options={deadline:100},progress=[];
 h.select("html 1","core 1");await createOfflineRuntime(h.deps).install(r1,{...options,onProgress:p=>progress.push(p)});assert.equal(progress.at(-1).completed,3);
 let runtime=createOfflineRuntime(h.deps),res=await runtime.route(req("/","navigate"),{resultingClientId:"old"});assert.equal(await res.text(),"html 1");
 h.select("html 2","core 2");await runtime.install(r2,options);runtime=createOfflineRuntime(h.deps);
 assert.equal(await (await runtime.route(req(core),{clientId:"old"})).text(),"core 1");
 res=await runtime.route(req("/","navigate"),{clientId:"old",resultingClientId:"new",update:true,safe:false});assert.equal(res.status,503);
 res=await runtime.route(req("/","navigate"),{clientId:"old",resultingClientId:"new",update:true,safe:true});assert.equal(await res.text(),"html 2");
 assert.equal(await (await runtime.route(req(core),{clientId:"new"})).text(),"core 2");assert.equal(await (await runtime.route(req(core),{clientId:"old"})).text(),"core 1");
});
test("invalid data and cancellation leave prior admitted release",async()=>{
 const h=harness(),one=makeRelease("html 1","core 1"),two=makeRelease("html 2","core 2"), runtime=createOfflineRuntime(h.deps);h.select("html 1","core 1");await runtime.install(one,{deadline:100});
 h.select("wrong","core 2");await assert.rejects(runtime.install(two,{deadline:100}),/integrity/);assert.equal(h.store.state().current,one.generation);
 h.select("html 2","core 2");const controller=new AbortController();await assert.rejects(runtime.install(two,{deadline:100,signal:controller.signal,onProgress:()=>controller.abort()}),/cancelled/);assert.equal(h.store.state().current,one.generation);
 h.tick(100);await assert.rejects(runtime.install(two,{deadline:100}),/deadline/);assert.equal(h.store.state().current,one.generation);
});
test("unowned data and unsafe static requests are never fetched",async()=>{
 const h=harness(),r=createOfflineRuntime(h.deps);assert.equal(await r.route(req('/documents/report.pdf')),null);assert.equal(await r.route(req('/_semio/plugin-modules/x.js')),null);assert.equal(await r.route(req(core,'cors','POST')),null);assert.equal(await r.route(req(core,'cors','GET','https://other.example.test')),null);
 assert.equal((await r.route(req(core))).status,503);assert.equal((await r.route(req(core+'?v=2'))).status,503);assert.equal((await r.route(req('/','navigate'))).status,503);
});

test("real out3 manifest is admitted by worker path policy and schema",async()=>{
 const m=JSON.parse(await readFile(new URL("./🗑️generated/out3-offline-manifest.json",import.meta.url)));assert.ok(valid(m));assert.ok(m.assets.every(a=>staticPath(a.url)));assert.equal(hash(JSON.stringify({version:1,assets:m.assets})),m.generation);
});
