import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";

const workspace=new URL("../../../../../../../",import.meta.url);
const readJson=async(path:string)=>JSON.parse(await readFile(new URL(path,workspace),"utf8"));
const contractPath="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🧬️schema/🔣️.json";
const manifestPath="🧰️framework/🔨️modules/🛂️manifest/🧬️schema/🔣️.json";
const tagCasesPath="🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🏷️plugin-tags/🔣️.json";
const [deployment,manifest,fixture]=await Promise.all([readJson(contractPath),readJson(manifestPath),readJson(tagCasesPath)]);
const {validateTrustedPluginModuleIndexV1}=await import(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🧬️schema/🟦️.ts",workspace).href);
const ajv=new Ajv({strict:false});
ajv.addSchema(manifest).addSchema(deployment);
const validate=ajv.compile({$ref:deployment.$id+"#/$defs/TrustedPluginModuleIndexV1"});
const digest="a".repeat(64);
const entry={pluginId:"stdio-video",packageId:"semio:stdio-video",version:"0.1.0",componentSha256:digest,
 descriptorByteSha256:digest,receiptSha256:digest,dependencies:[{pluginId:"stdio",version:"=0.1.0"}],dialectArtifactKinds:["s.stdio.mp4"],
 extendsPluginId:null,bundleSha256:digest,bundleByteLength:100,entry:"index.js"};
const index=(row:unknown)=>({schema:"semio.os.plugin-module-index/v1",generationId:digest,modules:[row]});
assert(validate(index(entry)));
assert.equal(validateTrustedPluginModuleIndexV1(index(entry)).modules[0]?.tags,undefined);
for(const {value,accepted} of [...fixture.admission,{value:["video","stdio"],accepted:true}]){
 const item=index({...entry,tags:value});
 assert.equal(validate(item),accepted,JSON.stringify(value));
 if(accepted){
  assert.deepEqual(validateTrustedPluginModuleIndexV1(item).modules[0]?.tags,value);
 }else assert.throws(()=>validateTrustedPluginModuleIndexV1(item));
}
assert(!validate(index({...entry,pluginTags:["video"]})));
assert.throws(()=>validateTrustedPluginModuleIndexV1(index({...entry,pluginTags:["video"]})));
const shared=await readJson("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🧪️tests/🧫️fixtures/🧩️plugin-module/🔣️.json");
for(const row of shared.index){
 assert.equal(validate(row.index),row.schemaValid,row.id);
 if(row.accepted)validateTrustedPluginModuleIndexV1(row.index);
 else assert.throws(()=>validateTrustedPluginModuleIndexV1(row.index),undefined,row.id);
}
const {createHubPluginSource}=await import(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/🟦️.ts",workspace).href);
const {multiplexPluginSources}=await import(new URL("🧰️framework/🔨️modules/🎠️kernel/🔌️plugin-source/🟦️.ts",workspace).href);
const savedFetch=globalThis.fetch;
const route="/fixture-hub/trusted-catalog/plugin-modules";
const requests:string[]=[];
let served:unknown={schema:"semio.os.plugin-module-index/v1",generationId:digest,modules:[]};
globalThis.fetch=(async (request:RequestInfo|URL)=>{
 const path=String(request);
 assert.equal(path,route);
 requests.push(path);
 return Response.json(served);
}) as typeof fetch;
try{
 const unavailable=()=>{throw Error("listing must not activate or download a plugin");};
 const source=createHubPluginSource({hubMount:"/fixture-hub",origin:"https://fixture.invalid",storeWorkerUrl:"/worker.js",onNotice:unavailable,
  caches:{open:unavailable},locks:{request:unavailable},serviceWorker:{register:unavailable,controller:null,ready:Promise.resolve(),addEventListener:unavailable}});
 assert.deepEqual(await source.list(),[]);
 served=index({...entry,tags:["stdio","video"]});
 const listed=await source.list();
 assert.equal(listed.length,1);
 assert.equal(listed[0]?.pluginId,"stdio-video");
 assert.deepEqual(listed[0]?.tags,["stdio","video"]);
 assert.deepEqual(listed[0]?.dependencies,[{pluginId:"stdio",version:"=0.1.0"}]);
 assert.equal(requests.length,2);
 const local={
  id:"local",
  list:async()=>[{pluginId:"stdio-video",moduleUrl:"/local/index.js",tags:["local-group"]}],
  acquireModule:async()=>({moduleUrl:"/local/index.js",rebuiltAt:1}),
  subscribe:()=>()=>{},
 };
 const merged=multiplexPluginSources(local,source);
 const localRows=await merged.list();
 assert.equal(localRows[0]?.moduleUrl,"/local/index.js");
 assert.deepEqual(localRows[0]?.tags,["local-group"]);
 const cancel=new AbortController();
 const reason=Error("retire the catalog read");
 let seen:AbortSignal|null|undefined;
 globalThis.fetch=((_request:RequestInfo|URL,options?:RequestInit)=>{
  seen=options?.signal;
  return new Promise<Response>((_resolve,reject)=>{
   seen?.addEventListener("abort",()=>reject(seen?.reason),{once:true});
  });
 }) as typeof fetch;
 const pending=merged.list(cancel.signal);
 assert.equal(seen,cancel.signal);
 cancel.abort(reason);
 await assert.rejects(pending,error=>error===reason);
}finally{
 globalThis.fetch=savedFetch;
}
console.log("Trusted Hub index fixtures and live source-list metadata projection passed");

