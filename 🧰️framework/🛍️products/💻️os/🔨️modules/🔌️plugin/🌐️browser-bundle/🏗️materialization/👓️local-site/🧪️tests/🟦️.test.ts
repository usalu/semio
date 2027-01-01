import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import schema from "./🔣️schema.json" with {type:"json"};
import fixture from "./🔣️cases.json" with {type:"json"};
import original from "../../🧾️transpile-receipt/🧫️fixtures/🔣️.json" with {type:"json"};
import projection from "./🔣️projection.json" with {type:"json"};
import {encodePackValue} from "@semio-tech/framework/packs";
import {admitTranspileReceiptV1,selectedTranspileCoresV1} from "../../🧾️transpile-receipt/🟦️.ts";
import {verifyOrdinaryBrowserBindingV1} from "../🟦️.ts";
const bytes=(s:string)=>new TextEncoder().encode(s),sha=(b:Uint8Array)=>createHash("sha256").update(b).digest("hex"),pack=encodePackValue(JSON.parse(projection.model));
test("release browser bytes match the actual held model before use",()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");
 try{for(const row of fixture.cases){
  const model={pluginId:projection.pluginId,receipt:bytes("model-receipt-A"),sources:bytes("source-A"),descriptor:bytes(projection.model),pack,rawComponentSha256:"a".repeat(64),base:original.transpile.key.tools.base};
  const browser={root:resolve("fixture-browser"),receipt:model.receipt,sources:model.sources,descriptor:bytes(projection.browser),pack:model.pack};
  const receipt=structuredClone(original);receipt.componentReceiptSha256=sha(model.receipt);receipt.rawComponentSha256=model.rawComponentSha256;
  const cores=[...selectedTranspileCoresV1(admitTranspileReceiptV1(receipt))];
  if(["receipt","source","descriptor","pack"].includes(row.mutation))browser[(row.mutation==="source"?"sources":row.mutation) as "receipt"|"sources"|"descriptor"|"pack"]=bytes("other");
  if(row.mutation==="raw")receipt.rawComponentSha256="b".repeat(64);
  if(row.mutation==="core")cores.length=0;
  if(row.mutation==="profile"){receipt.profile="prototype";receipt.optimized=[];}
  const relation=db.query("select ?1=?2 and ?3=?4 and ?5=?6 and ?7=?8 and ?9=?10 and ?11='release' and ?12>0 as ok").get(sha(model.receipt),sha(browser.receipt),sha(model.sources),sha(browser.sources),sha(bytes(projection.browser)),sha(browser.descriptor),sha(model.pack),sha(browser.pack),model.rawComponentSha256,receipt.rawComponentSha256,receipt.profile,cores.length) as {ok:number};
  expect(Boolean(relation.ok),row.id).toBe(row.accepted);
  if(row.accepted)expect(()=>verifyOrdinaryBrowserBindingV1(model,browser,receipt,cores)).not.toThrow();
  else expect(()=>verifyOrdinaryBrowserBindingV1(model,browser,receipt,cores)).toThrow();
 }}finally{db.close()}
});

test("a model mismatch refuses before output publication",async()=>{
 const {publishViteAfterValidationV1}=await import("../../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🟦️.ts");
 const receipt=structuredClone(original),model={root:resolve("fixture-browser"),pluginId:projection.pluginId,receipt:bytes("model-A"),sources:bytes("source-A"),descriptor:bytes(projection.model),pack,rawComponentSha256:"a".repeat(64),base:receipt.transpile.key.tools.base};
 receipt.componentReceiptSha256=sha(model.receipt);receipt.rawComponentSha256=model.rawComponentSha256;
 const cores=selectedTranspileCoresV1(admitTranspileReceiptV1(receipt)),events:string[]=[];
 await expect(publishViteAfterValidationV1(async()=>{verifyOrdinaryBrowserBindingV1(model,{...model,receipt:bytes("model-B")},receipt,cores)},async()=>{events.push("published")})).rejects.toThrow();
 expect(events).toEqual([]);
 await publishViteAfterValidationV1(async()=>{verifyOrdinaryBrowserBindingV1(model,{...model,descriptor:bytes(projection.browser)},receipt,cores)},async()=>{events.push("published")});
 expect(events).toEqual(["published"]);
});

test("selected ordinary browser group encloses publication and refuses a different model",async()=>{
 const {loadProductFunctionsV1}=await import("@semio-tech/process/testing/extracted-function");
 const {verifyInspectedBrowserReceiptV1}=await import("../../🧾️browser-receipt/🟦️.ts");
 const {publishViteAfterValidationV1}=await import("../../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🟦️.ts");
 for(const scenario of ["valid","valid-scope","pinned","mismatch","cancel"] as const){
  const mismatch=scenario==="mismatch",controller=new AbortController();
  const events:string[]=[],phase={signal:controller.signal},modelReceipt=bytes("model-A"),model={control:phase,root:"/model",descriptor:"/model/descriptor",descriptorPack:"/model/pack",sources:{rows:[],sourceTreeDigest:"a".repeat(64)},receipt:{packageId:"pkg",sourceTreeDigest:"a".repeat(64),provenanceSha256:"b".repeat(64),wasmSha256:"c".repeat(64)},recheck:async()=>{events.push("model-recheck")}};
  const transpile=structuredClone(original);transpile.componentReceiptSha256=sha(modelReceipt);transpile.rawComponentSha256=model.receipt.wasmSha256;transpile.optimization="omitted";transpile.optimized=[];const core=bytes("core"),base=transpile.transpile.key.tools.base,coreName=base+".core.wasm";transpile.transpile.files.find(row=>row.path===coreName)!.sha256=sha(core);transpile.transpile.files.find(row=>row.path===coreName)!.bytes=core.length;
  const module="/modules/alpha",proof="/modules/.r/alpha",files=new Map<string,Uint8Array>([
   [module+"/component-receipt",mismatch?bytes("model-B"):modelReceipt],[module+"/sources",bytes("sources")],[module+"/🔣️.json",bytes(projection.browser)],[module+"/🛂️.descriptor.semio",pack],[module+"/🧾️transpile.json",bytes(JSON.stringify(transpile))],[module+"/"+base+".js",bytes("js")],[module+"/"+coreName,core],
   ["/model/sources",bytes("sources")],["/model/descriptor",bytes(projection.model)],["/model/pack",pack]
  ]);
  const names=[...files.keys()].filter(name=>name.startsWith(module+"/")).map(name=>name.slice(module.length+1)).sort(),identity={owner:"module:crate/a",plugin:"alpha",package:"example",profile:"release",sourceTreeDigest:model.receipt.sourceTreeDigest,provenanceSha256:model.receipt.provenanceSha256,sourceCutDigest:null};
  const digests=Object.fromEntries(names.map(name=>[name,sha(files.get(module+"/"+name)!)])),sizes=Object.fromEntries(names.map(name=>[name,files.get(module+"/"+name)!.length]));
  files.set(proof+"/receipt.json",bytes(JSON.stringify({version:1,identity,files:names.map(name=>({path:name,bytes:sizes[name],sha256:digests[name]}))})));
  const artifacts=[{path:module,owner:identity.owner,files:names,fileDigests:digests,fileBytes:sizes},{path:proof,owner:"browser-receipt:crate/a",files:["receipt.json"]},{path:"/modules/vendor",owner:"browser-support:preview2",files:["file"]},{path:"/modules/shard",owner:"browser-support:shard",files:["file"]}];
  const groupToken={},ports={
   requirePinnedLocalSiteSelectionV1:()=>{},
   requireIssuedResourceControlDescendantV1:(parent:unknown,child:unknown)=>{expect(parent).toBe(phase);expect(child).toBe(phase)},
   withFrozenLocalSiteHeldModelsV1:async(_i:unknown,actual:unknown,lane:unknown,models:any[],body:any)=>{expect(actual).toBe(phase);expect(lane).toBe("lane");expect(models).toEqual([model]);return body(async()=>{events.push("source-check")})},
   localSiteBrowserSupportRequestsV1:()=>[{version:1,path:"/modules/vendor",owner:"browser-support:preview2",maximumBytes:100000,maximumFiles:100},{version:1,path:"/modules/shard",owner:"browser-support:shard",maximumBytes:100000,maximumFiles:100}],
   join:(...parts:string[])=>parts.join("/"), builtPluginModulesRootIn:()=>"/modules",registryModuleDirectories:(x:unknown)=>x,moduleDirectoryName:()=>"alpha", componentModuleOwnerV1:()=>"module:crate/a", PREVIEW2_VENDOR_RELATIVE:"vendor",MODULE_SHARD_DIRECTORY:"shard",
   artifactsStorageSchema:{definitions:{Protocol:{const:{maximumOutputBytes:100000,maximumFiles:100}}}}, maximumEvidenceBytes:100000,decode:(b:Uint8Array)=>new TextDecoder().decode(b),
   COMPONENT_RECEIPT_FILE:"component-receipt",COMPONENT_SOURCES_FILE:"sources",encodeComponentReceiptV1:()=>new TextDecoder().decode(modelReceipt),verifyOrdinaryBrowserBindingV1,verifyInspectedBrowserReceiptV1,
   readArtifactBytesV1:async(p:string)=>{const b=files.get(p);if(!b)throw Error("missing "+p);return b;},
   withComponentModelV1:async(_w:unknown,_i:unknown,_req:unknown,_phase:unknown,body:(m:unknown)=>Promise<unknown>)=>{events.push("hold-model");try{return await body(model)}finally{events.push("release-model")}},
   withLocalSiteSourceProofV1:async(_w:unknown,_m:unknown,_d:unknown,_s:unknown,body:any)=>body(async()=>{events.push("source-check")}),
   withRepositoryCacheStoreV1:async(_w:unknown,_n:unknown,_i:unknown,_p:unknown,body:(s:unknown,c:unknown)=>Promise<unknown>)=>body({storage:{},control:phase},phase),
   withRepositoryArtifactGroupV1:async(_o:unknown,body:(g:unknown)=>Promise<unknown>)=>{events.push("hold-group");try{return await body(groupToken)}finally{events.push("release-group")}},
   withRepositoryArtifactGroupTaskV1:async(_g:unknown,_i:unknown,body:(h:unknown)=>Promise<unknown>)=>body({artifacts,control:phase,recheck:async()=>{events.push("artifact-recheck")}}),
  };
  const loaded=await loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url),["withLocalSiteBrowserGroupV1"],ports);
  let published=false;
  const run=loaded.withLocalSiteBrowserGroupV1("/workspace",{},phase,[{pluginId:"alpha",packageId:"pkg",packageName:"example",cratePath:"crate/a",directoryName:"alpha",role:"plugin"}],["alpha"],async(recheck:()=>Promise<void>,_control:unknown,_requests:unknown,observed:unknown)=>{expect(observed).toEqual([{pluginId:"alpha",directory:"alpha",role:"plugin",file:coreName,path:module+"/"+coreName,bytes:core.length,sha256:sha(core)}]);if(scenario==="cancel"){controller.abort();throw Error("cancelled");}return publishViteAfterValidationV1(recheck,async()=>{published=true;events.push("publish")})},scenario==="valid-scope"?async(group:unknown,body:()=>Promise<unknown>)=>{expect(group).toBe(groupToken);events.push("scope-before");const result=await body();events.push("scope-after");return result}:undefined,scenario==="pinned"?{lane:"lane",control:phase}:undefined);
  if(scenario!=="valid"&&scenario!=="valid-scope"&&scenario!=="pinned"){await expect(run).rejects.toThrow();expect(published).toBe(false)}else{await expect(run).resolves.toBeUndefined();expect(published).toBe(true);expect(events.indexOf("artifact-recheck")).toBeLessThan(events.indexOf("publish"))}
  if(scenario==="valid-scope"){expect(events.indexOf("scope-before")).toBeLessThan(events.indexOf("publish"));expect(events.indexOf("scope-after")).toBeGreaterThan(events.indexOf("publish"))}expect(events.at(-1)).toBe("release-model");expect(events).toContain("release-group");
 }
});

test("browser group acquisition occurs inside Vite compiler capacity",async()=>{
 const {readFile}=await import("node:fs/promises");
 const source=await readFile(new URL("../../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🟦️.ts",import.meta.url),"utf8");
 const body=source.slice(source.indexOf("export async function buildViteArtifact("),source.indexOf("\nexport type ViteService"));
 const capacity=body.indexOf("withViteCompilerCapacityV1("),extra=body.indexOf("withAdditionalViteInputsV1("),inputs=body.indexOf("withViteArtifactInputsV1(");
 expect(capacity).toBeGreaterThan(-1);expect(extra).toBeGreaterThan(capacity);expect(inputs).toBeGreaterThan(extra);
});

test("browser custody and real Vite inputs have disjoint bounded roots",async()=>{
 const {join}=await import("node:path"),{readRepositoryArtifactGroupRequestsV1}=await import("@semio-tech/repo-lib/artifacts");
 const {distributionArtifactInputsV1}=await import("../../../../../🧑‍💻dev/🚚️distribution/🧩️engines/🟦️.ts");
 const {builtPluginModulesRootIn}=await import("../../../../../🧑‍💻dev/♻️activation/🟦️.ts");
 const {repositoryCachePartitionRootDataV1}=await import("@semio-tech/repo-lib/storage");
 const {PREVIEW2_VENDOR_RELATIVE}=await import("../../../🕸️imports/🟦️.ts");
 const {MODULE_SHARD_DIRECTORY}=await import("../../../../📇️registry/📦️deployment/🟦️.ts");
 const workspace=process.cwd(),products=repositoryCachePartitionRootDataV1(workspace,"products"),modules=builtPluginModulesRootIn(workspace,"release");
 const rows=["alpha",".r/alpha",PREVIEW2_VENDOR_RELATIVE,MODULE_SHARD_DIRECTORY].map((p,i)=>({version:1 as const,path:join(modules,p),owner:"fixture:"+i,maximumBytes:1024,maximumFiles:10}));
 const inputs=distributionArtifactInputsV1(products,"release",{},[]);
 const db=new Database(":memory:");
 try{
  for(const a of rows)for(const b of inputs){
   const oracle=db.query("select ?1=?2 or instr(?1,?2||'/')=1 or instr(?2,?1||'/')=1 as overlap").get(a.path,b.path) as {overlap:number};
   expect(oracle.overlap).toBe(0);
  }
  expect(()=>readRepositoryArtifactGroupRequestsV1([...rows,...inputs])).not.toThrow();
  expect(()=>readRepositoryArtifactGroupRequestsV1([...rows,...inputs,{...rows[0]!,path:join(rows[0]!.path,"child")}])).toThrow();
  expect(()=>readRepositoryArtifactGroupRequestsV1([{...rows[0]!,path:join(modules,"x".repeat(257))}])).toThrow();
 }finally{db.close()}
});

test("additional Vite input scope accepts exactly one issued task and cannot swallow refusal",async()=>{
 const {loadProductFunctionsV1}=await import("@semio-tech/process/testing/extracted-function");
 const parent={},child={},loaded=await loadProductFunctionsV1(new URL("../../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🟦️.ts",import.meta.url),["withAdditionalViteInputsV1"],{requireIssuedResourceControlRefinementV1:(a:unknown,b:unknown)=>{if(a!==parent||b!==child)throw Error("foreign control")}});
 let calls=0;
 const run=loaded.withAdditionalViteInputsV1;
 await expect(run(async()=>{},parent,async()=>{calls++})).rejects.toThrow("not accepted");
 await expect(run(async(_p:unknown,body:(c:unknown,r:()=>Promise<void>)=>Promise<void>)=>{await body(child,async()=>{});await body(child,async()=>{});},parent,async()=>{calls++})).rejects.toThrow("One live additional Vite input task required");
 expect(calls).toBe(1);
 await expect(run(async(_p:unknown,body:(c:unknown,r:()=>Promise<void>)=>Promise<void>)=>{try{await body(child,async()=>{})}catch{}},parent,async()=>{throw Error("refused")})).rejects.toThrow("refused");
 await expect(run(async(_p:unknown,body:(c:unknown,r:()=>Promise<void>)=>Promise<void>)=>body({},async()=>{}),parent,async()=>{})).rejects.toThrow("foreign control");
});

test("browser JSON must be the exact canonical projection of the held semantic Pack",async()=>{
 const {encodePackValue}=await import("@semio-tech/framework/packs"),{default:vector}=await import("./🔣️projection.json",{with:{type:"json"}}),{default:projectionSchema}=await import("./🔣️projection-schema.json",{with:{type:"json"}});
 expect(new Ajv({strict:true}).validate(projectionSchema,vector)).toBe(true);
 const db=new Database(":memory:");
 try{
  expect((db.query("select json_extract(?1,'$.executionProtocol.appChannelVersion') = json_extract(?2,'$.executionProtocol.appChannelVersion') as equal").get(vector.model,vector.browser) as {equal:number}).equal).toBe(1);
  const receipt=structuredClone(original),model={root:resolve("fixture-browser"),pluginId:vector.pluginId,receipt:bytes("model-A"),sources:bytes("source-A"),descriptor:bytes(vector.model),pack:encodePackValue(JSON.parse(vector.model)),rawComponentSha256:"a".repeat(64),base:receipt.transpile.key.tools.base};
  receipt.componentReceiptSha256=sha(model.receipt);receipt.rawComponentSha256=model.rawComponentSha256;
  const cores=selectedTranspileCoresV1(admitTranspileReceiptV1(receipt)),browser={...model,descriptor:bytes(vector.browser)};
  expect(()=>verifyOrdinaryBrowserBindingV1(model,browser,receipt,cores)).not.toThrow();
  for(const changed of [vector.noncanonical,vector.changed])expect(()=>verifyOrdinaryBrowserBindingV1(model,{...browser,descriptor:bytes(changed)},receipt,cores)).toThrow();
  expect(()=>verifyOrdinaryBrowserBindingV1({...model,pluginId:"foreign"},browser,receipt,cores)).toThrow();
  expect(()=>verifyOrdinaryBrowserBindingV1({...model,descriptor:bytes(vector.changed)},browser,receipt,cores)).toThrow();
 }finally{db.close()}
});
