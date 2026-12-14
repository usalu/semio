const assert=require("node:assert/strict");
const {readFileSync}=require("node:fs");
const {createHash}=require("node:crypto");
const {dirname,join,resolve}=require("node:path");
const {pathToFileURL}=require("node:url");
const {stripTypeScriptTypes}=require("node:module");

(async()=>{
 const file="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🕸️wasm/👓️reading/🟦️.ts";
 const packageSource="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/📋️manifest/🟦️.ts";
 const actualModule=await import(pathToFileURL(resolve(packageSource)).href);
 const {validateJsonSchemaSubset}=await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts")).href);
 const schema=JSON.parse(readFileSync(join(dirname(file),"../🧬️schema/🔣️.json"),"utf8"));
 const source=readFileSync(file,"utf8"),start=source.indexOf("async function readWasmPackageV1<"),end=source.indexOf("/** 📌️",start);
 assert(start>=0&&end>start,"Actual package reader source range");
 const selectedOwner="🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust";
 const rows=[{path:"src/lib.rs",kind:"file",digest:createHash("sha256").update("fn main() {}").digest("hex"),bytes:12},{path:"src/optional.rs",kind:"absent"}];
 const sha256=createHash("sha256").update(JSON.stringify({version:1,rows})).digest("hex");
 const members=["framework_surface_bg.wasm","framework_surface.js","framework_surface.d.ts","framework_surface_bg.wasm.d.ts"];
 const output={name:"@semio-tech/framework-surface-rs",version:"0.1.0",type:"module",files:members,semioWasmOwner:{version:1,sourceOwner:selectedOwner,mode:"prototype"}};
 const moved=resolve("live-products");
 const control={signal:new AbortController().signal,remainingMilliseconds:()=>60000,publish(){},async yieldContinuation(){}};
 const bindings={...actualModule,validateJsonSchemaSubset,schema,join,packages:new WeakMap(),repositoryWasmPackageRequestV1:(root,intent)=>({path:join(root,intent.sourceOwner)}),
  withRepositoryCacheStoreV1:async(_workspace,_kind,_invocation,_control,body)=>body({root:moved,control,storage:{}},control),
  withRepositoryArtifactGroupV1:async(_options,body)=>body({}),withOptionalRepositoryArtifactGroupV1:async(_options,body)=>body({}),
  withRepositoryArtifactGroupTaskV1:async(_reader,_invocation,body)=>body({artifacts:[{path:moved,files:[...members,".gitignore","package.json"],fileDigests:{"package.json":sha256},control,recheck:async()=>sequence.push("artifact recheck")}]}),
  readPackageManifestV1:async(file)=>{assert.equal(file,join(moved,"package.json"));return JSON.parse(manifest);}
 };
 let manifest=null,sequence=[];
 const run=Function(...Object.keys(bindings),stripTypeScriptTypes(source.slice(start,end),{mode:"transform"})+"\nreturn readWasmPackageV1;")(...Object.values(bindings));
 const invoke=async()=>run({},control,resolve("source-tree"),{version:1,sourceOwner:selectedOwner,mode:"prototype"},root=>root,async value=>{sequence.push("consumer");return value;});
 manifest=actualModule.renderWasmPackageManifestV1(output,{version:1,sha256,paths:rows.length,rows},1048576);
 const observed=await invoke();
 assert.deepEqual(sequence,["artifact recheck","consumer"]);
 assert.deepEqual(observed.discovery.rows,rows);
 assert.equal(observed.discovery.absent,1);
 assert(Object.isFrozen(observed.discovery.rows)&&Object.isFrozen(observed.discovery.rows[0]));
 sequence=[];
 manifest=actualModule.renderWasmPackageManifestV1(output,undefined,1048576);
 assert.equal((await invoke()).discovery,undefined);
 assert.deepEqual(sequence,["artifact recheck","consumer"]);
 sequence=[];
 manifest=JSON.stringify({...output,semioWasmDiscovery:{version:1,coverage:"admitted-discovery-only",absent:0,sha256,rows}});
 await assert.rejects(invoke,/observation digest/);
 assert.deepEqual(sequence,[]);
 console.log("Published package reader validates, carries and bounds discovery metadata");
})().catch(error=>{console.error(error);process.exitCode=1;});
