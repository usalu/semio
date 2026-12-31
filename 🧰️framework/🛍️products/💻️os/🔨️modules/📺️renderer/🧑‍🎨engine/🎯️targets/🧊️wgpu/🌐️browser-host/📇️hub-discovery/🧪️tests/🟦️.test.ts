import {test,expect} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import {Database} from "bun:sqlite";
import {createHubPluginSource} from "@semio-tech/plugin-registry/hub-source";
import {admitWgpuHubDiscoveryScopeV1,createWgpuHubDiscoveryV1,routeWgpuHubDiscoveryV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import replacementCases from "./🔄️scope.json" with {type:"json"};
import changeCases from "./📨️scope.json" with {type:"json"};
import reissue from "./♻️reissue.json" with {type:"json"};

test("explicit scope agrees with independent schema and membership oracle",()=>{
 const oracle=new Ajv2020({strict:false}).compile(schema),db=new Database(":memory:");try{for(const row of fixture){expect(oracle(row.value),row.name).toBe(row.accepted);if(row.accepted)expect(admitWgpuHubDiscoveryScopeV1(row.value).pluginIds).toEqual(row.value.pluginIds ?? []);else expect(()=>admitWgpuHubDiscoveryScopeV1(row.value)).toThrow();}expect(db.query("select ? in (?,?) as allowed").get("video","video","base")).toEqual({allowed:1});expect(db.query("select ? in (?,?) as allowed").get("hidden","video","base")).toEqual({allowed:0});}finally{db.close();}
});

test("real Hub source lists only issued IDs and never mounts",async()=>{
 const h="a".repeat(64),entry=(pluginId:string,dependencies:readonly {pluginId:string;version:string}[]=[])=>({pluginId,packageId:"semio:"+pluginId,version:"0.1.0",componentSha256:h,descriptorByteSha256:h,receiptSha256:h,dependencies,tags:["group"],dialectArtifactKinds:[],extendsPluginId:null,bundleSha256:h,bundleByteLength:100,entry:"index.js"});
 const current={schema:"semio.os.plugin-module-index/v1",generationId:h,modules:[entry("bad",[{pluginId:"base",version:"=0.2.0"}]),entry("base"),entry("cycle-a",[{pluginId:"cycle-b",version:"=0.1.0"}]),entry("cycle-b",[{pluginId:"cycle-a",version:"=0.1.0"}]),entry("hidden"),entry("missing",[{pluginId:"ghost",version:"=0.1.0"}]),entry("video",[{pluginId:"base",version:"=0.1.0"}])]},original=globalThis.fetch,requests:string[]=[];
 globalThis.fetch=(async(input:RequestInfo|URL)=>{requests.push(String(input));return Response.json(current);}) as typeof fetch;
 try{const forbidden=()=>{throw Error("discovery must not install");};const source=createHubPluginSource({hubMount:"/_semio/hub",origin:"https://example.test",storeWorkerUrl:"/worker.js",onNotice:forbidden,caches:{open:forbidden},locks:{request:forbidden},serviceWorker:{getRegistration:forbidden,register:forbidden,controller:null,ready:Promise.resolve(),addEventListener:forbidden,removeEventListener:forbidden}});
  const scope=admitWgpuHubDiscoveryScopeV1({pluginIds:["video","base","bad","cycle-a","cycle-b","missing","ghost"]}),read=createWgpuHubDiscoveryV1(scope,source),result=await read.read(new AbortController().signal);
  expect(new Ajv2020({strict:false}).compile(schema.$defs.Snapshot)(result)).toBe(true);expect(requests).toEqual(["/_semio/hub/trusted-catalog/plugin-modules"]);expect(result.generationId).toBe(h);expect(result.plugins.map(x=>x.pluginId)).toEqual(["base","video"]);expect(result.plugins[1]!.dependencies).toEqual([{pluginId:"base",version:"=0.1.0"}]);expect(result.plugins[1]!.tags).toEqual(["group"]);read.close();await expect(read.read(new AbortController().signal)).rejects.toThrow();
  const limited=createWgpuHubDiscoveryV1(admitWgpuHubDiscoveryScopeV1({pluginIds:["video"]}),source);expect((await limited.read(new AbortController().signal)).plugins).toEqual([]);limited.close();
 }finally{globalThis.fetch=original;}
});

test("newer reads and mount closure withdraw stale responses even if the source ignores abort",async()=>{
 let finish!:(value:never)=>void;const first=new Promise<never>(resolve=>{finish=resolve;});const read=createWgpuHubDiscoveryV1(admitWgpuHubDiscoveryScopeV1({pluginIds:["a"]}),{catalog:()=>first});const a=read.read(new AbortController().signal),aResult=a.then(()=>false,()=>true);const b=read.read(new AbortController().signal),bResult=b.then(()=>false,()=>true);read.close();finish({generationId:"a".repeat(64),modules:[]} as never);expect(await aResult).toBe(true);expect(await bResult).toBe(true);
});


test("scoped frame requests bind acquisition to the retained discovered generation",async()=>{
 const a="a".repeat(64),b="b".repeat(64),row={pluginId:"x",packageId:"semio:x",version:"0.1.0",bundleSha256:a,componentSha256:a,descriptorByteSha256:a,receiptSha256:a,dependencies:[],tags:[],dialectArtifactKinds:[],extendsPluginId:null,bundleByteLength:100,entry:"index.js"},index={schema:"semio.os.plugin-module-index/v1",generationId:a,modules:[row]};let catalog=index,installs=0,advance=false;
 const source={catalog:async()=>catalog,installProgram:async(generationId:string,entry:typeof row)=>{installs++;if(advance)catalog={...index,generationId:b};return {pluginId:entry.pluginId,generationId,bundleSha256:entry.bundleSha256,programId:"p",moduleUrl:"/verified",source:"store" as const};}};
 const owner=createWgpuHubDiscoveryV1(admitWgpuHubDiscoveryScopeV1({pluginIds:["x"]}),source),signal=new AbortController().signal;let admissionId="0".repeat(32);
 const request=(op:string,pluginId="x")=>routeWgpuHubDiscoveryV1(op==="plugin-generation-scoped-discover"?{op}:{op,pluginId,admissionId},owner,signal);
 await expect(request("plugin-generation-scoped-acquire")).rejects.toThrow();expect(installs).toBe(0);const initial=JSON.parse((await request("plugin-generation-scoped-discover"))!);expect(initial.generationId).toBe(a);admissionId=initial.admissionId;await expect(request("plugin-generation-scoped-acquire","outside")).rejects.toThrow();expect(installs).toBe(0);
 expect(JSON.parse((await request("plugin-generation-scoped-acquire"))!).generationId).toBe(a);expect(installs).toBe(1);catalog={...index,modules:[{...row,entry:"other.js"}]};await expect(request("plugin-generation-scoped-acquire")).rejects.toThrow();expect(installs).toBe(1);catalog={...index,generationId:b};await expect(request("plugin-generation-scoped-acquire")).rejects.toThrow();expect(installs).toBe(1);
 catalog=index;admissionId=JSON.parse((await request("plugin-generation-scoped-discover"))!).admissionId;advance=true;await expect(request("plugin-generation-scoped-acquire")).rejects.toThrow();expect(installs).toBe(2);owner.close();
});


test("publication grant excludes refresh until settlement or retirement",async()=>{
 const a="a".repeat(64),row={pluginId:"x",packageId:"semio:x",version:"0.1.0",bundleSha256:a,componentSha256:a,descriptorByteSha256:a,receiptSha256:a,dependencies:[],tags:[],dialectArtifactKinds:[],extendsPluginId:null,bundleByteLength:100,entry:"index.js"},index={schema:"semio.os.plugin-module-index/v1",generationId:a,modules:[row]},owner=createWgpuHubDiscoveryV1(admitWgpuHubDiscoveryScopeV1({pluginIds:["x"]}),{catalog:async()=>index}),stop=new AbortController();
 const first=await owner.read(stop.signal);const grant=await owner.grant(["x"],first.admissionId,stop.signal);expect(grant.expiresAt>Date.now()).toBe(true);await expect(owner.read(stop.signal)).rejects.toThrow("publication in progress");expect(owner.release("0".repeat(32))).toBe(false);expect(owner.release(grant.token)).toBe(true);expect(owner.release(grant.token)).toBe(false);const updated=await owner.read(stop.signal);const next=await owner.grant(["x"],updated.admissionId,stop.signal);stop.abort();expect(owner.release(next.token)).toBe(false);owner.close();owner.retired();
});

test("scope replacement follows the exact publication lease and preserves the previous scope on cancellation",async()=>{
 const a="a".repeat(64),row=(pluginId:string)=>({pluginId,packageId:"semio:"+pluginId,version:"0.1.0",bundleSha256:a,componentSha256:a,descriptorByteSha256:a,receiptSha256:a,dependencies:[],tags:[],dialectArtifactKinds:[],extendsPluginId:null,bundleByteLength:100,entry:"index.js"}),index={schema:"semio.os.plugin-module-index/v1",generationId:a,modules:[row("old"),row("new")]},source={catalog:async()=>index},owner=createWgpuHubDiscoveryV1({pluginIds:["old"]},source),signal=new AbortController().signal;
 const validator=new Ajv2020({strict:false});validator.addSchema(schema,"scope");const oracle=validator.compile({$ref:"scope#/$defs/ScopeReplacement"});for(const item of replacementCases){expect(oracle(item.value),item.name).toBe(item.accepted);const temporary=createWgpuHubDiscoveryV1({pluginIds:["old"]},source);const result=temporary.replaceScope(item.value as never,signal).then(()=>true,()=>false);expect(await result,item.name).toBe(item.accepted);temporary.close();}
 const first=await owner.read(signal);const grant=await owner.grant(["old"],first.admissionId,signal),cancel=new AbortController(),pending=owner.replaceScope({pluginIds:["new"]},cancel.signal);await expect(owner.read(signal)).rejects.toThrow();await expect(owner.grant(["old"],first.admissionId,signal)).rejects.toThrow();cancel.abort();await expect(pending).rejects.toBeDefined();expect((await owner.read(signal).catch(()=>null))).toBeNull();expect(owner.release(grant.token)).toBe(true);const updated=await owner.read(signal);expect(updated.plugins.map(x=>x.pluginId)).toEqual(["old"]);
 const next=await owner.grant(["old"],updated.admissionId,signal),switching=owner.replaceScope({pluginIds:["new"]},signal);expect(owner.release(next.token)).toBe(true);await switching;await expect(owner.check("old",updated.admissionId,signal)).rejects.toThrow();expect((await owner.read(signal)).plugins.map(x=>x.pluginId)).toEqual(["new"]);await owner.replaceScope(null,signal);await expect(owner.read(signal)).rejects.toThrow();owner.close();
});

test("scope change message has a closed lifecycle-bound shape",()=>{
 const validator=new Ajv2020({strict:false});validator.addSchema(schema,"scope");const oracle=validator.compile({$ref:"scope#/$defs/ScopeChanged"});for(const item of changeCases)expect(oracle(item.value),item.name).toBe(item.accepted);
});

test("reissue renews the browser admission while preserving the Hub generation", async () => {
  const hash = "a".repeat(64);
  const modules = reissue.modules.map(pluginId => ({
    pluginId, packageId: "semio:" + pluginId, version: "0.1.0", bundleSha256: hash,
    componentSha256: hash, descriptorByteSha256: hash, receiptSha256: hash,
    dependencies: [], tags: [], dialectArtifactKinds: [], extendsPluginId: null,
    bundleByteLength: 100, entry: "index.js",
  }));
  const catalog = { schema: "semio.os.plugin-module-index/v1", generationId: hash, modules };
  let scope = { pluginIds: reissue.before, revision: "a".repeat(64) };
  let ready = false;
  let catalogReads = 0;
  const host = createWgpuHubDiscoveryV1(undefined, { catalog: async () => { catalogReads++; return catalog; } }, async () => {
    if (!ready) throw Error("Scope unavailable");
    return scope;
  });
  const signal = new AbortController().signal;
  expect(catalogReads).toBe(0);
  await expect(host.read(signal)).rejects.toThrow("Scope unavailable");
  expect(catalogReads).toBe(0);
  ready = true;
  const before = await host.read(signal);
  scope = { pluginIds: reissue.after, revision: "b".repeat(64) };
  const after = await host.read(signal);
  expect(after.generationId).toBe(before.generationId);
  expect(after.admissionId).not.toBe(before.admissionId);
  expect(after.plugins.map(row => row.pluginId)).toEqual(reissue.after);
  await expect(host.check(reissue.survives, before.admissionId, signal)).rejects.toThrow();
  await expect(host.check(reissue.removed, after.admissionId, signal)).rejects.toThrow();
  await expect(host.check(reissue.added, after.admissionId, signal)).resolves.toBeUndefined();
  host.close();
});
