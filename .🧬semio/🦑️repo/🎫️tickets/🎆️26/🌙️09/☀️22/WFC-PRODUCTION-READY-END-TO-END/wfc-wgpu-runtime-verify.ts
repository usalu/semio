import { readFileSync, writeFileSync } from "node:fs";
import { join, relative, resolve, dirname } from "node:path";
import { createHash } from "node:crypto";
import { BundleScript, ScriptRouter, findWorkspaceRoot, createIssuedResourceControlV1, scriptInvocationEnvironment } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { createBuildBootstrapCapabilitiesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts";
import { issueRepositoryScriptProvidersV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts";
import { runWorkspaceScriptMain } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🚨️policy/🧭️entrypoints/🟦️.ts";
const root=findWorkspaceRoot(import.meta.dirname);
const lib="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const renderer="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu";
const load=(p:string)=>import(join(root,p));
const hash=(p:string)=>createHash("sha256").update(readFileSync(p)).digest("hex");
class Verify extends BundleScript {
 async run():Promise<void>{
  const invocation=this.invocation;
  const [storeApi,dirsApi,wgpu,lanes,verification,physicalApi,receiptApi,launch,retention,workspaceApi,productsApi,publicationApi,workerApi,bootApi]=await Promise.all([
   load(lib+"/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts"),
   load(lib+"/⚡️caching/🦀️cargo/🗂️directories/🟦️.ts"),
   load(lib+"/🎛️commands/🛠️dev/🎮️playground/🧊️wgpu/🟦️.ts"),
   load(lib+"/🔍️discovery/🕸️runtime/🔎️verification/🛤️wasm-lanes/🟦️.ts"),
   load(lib+"/🔍️discovery/🕸️runtime/🔎️verification/🟦️.ts"),
   load("🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts"),
   load("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts"),
   load(lib+"/⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts"),
   load(lib+"/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/📤️retention/🟦️.ts"),
   load(lib+"/🗂️workspaces/🦀️cargo/🟦️.ts"),
   load(lib+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts"),
   load(renderer+"/🏗️compiler/🌐️wasm/📦️publication/🟦️.ts"),
   load(renderer+"/🎞️frame-worker/🏗️builder/🟦️.ts"),
   load(renderer+"/⚙️browser-build/🟦️.ts")
  ]);
  const manifest=join(root,renderer,"🧩️component/📦️packages/🦀️rust/Cargo.toml"), owner=join(root,renderer,"🏗️compiler/🌐️wasm/📜️script.ts");
  const output=publicationApi.rendererWasmPublicationV1(productsApi.repositoryCachePartitionRootDataV1(root,"products"),{version:1,owner:renderer+"/📦️packages/🦀️rust",mode:"prototype"}).directory;
  const taxonomy=JSON.parse(readFileSync(join(root,lib,"🔣️taxonomy.json"),"utf8"));
  const fixtureCollections=["fixtures","test-tube-fixtures"].flatMap(id=>["fixtures","examples"].filter(slug=>new RegExp(taxonomy.semanticDirectoryKinds[id].slugPattern,"u").test(slug)).map(slug=>taxonomy.semanticDirectoryKinds[id].emoji+slug));
  const control=createIssuedResourceControlV1(invocation,"ticket:wgpu-witness",0);
  await storeApi.withRepositoryCompilerStoreV1(root,"prototype",control,scriptInvocationEnvironment(invocation,process.env),async (store:any,phase:any)=>wgpu.verifyWgpuCompilerStoreV1(store.storage,async()=>{
   const environment=store.environment,directories=dirsApi.cargoDirectories(root,environment),cacheRoot=launch.unitCacheRootV1(store.root);
   const physical=new physicalApi.CurrentPhysicalOwnerV1(root,receiptApi.cargoProvenancePhysicalControlV1({cancelled:()=>phase.signal.aborted,deadlineMs:86400000,remainingMs:()=>phase.remainingMilliseconds(),onProgress:()=>{}}));
   const ctx={buildDirectory:directories.build,buildOwned:(d:string)=>retention.laneBuildDirectoryOwnedV1(cacheRoot,d),cargoHome:resolve(environment.CARGO_HOME),fixtureCollections,checksumOrigin:root};
   const workspaceManifest=resolve(root,workspaceApi.cargoWorkspaceForManifest(root,relative(root,manifest).replaceAll("\\","/")).manifest);
   const diagnostic=process.env.WFC_WGPU_VERIFY_TRACE==="1";
   const observations:Array<{method:string;path:string;result?:string}>=[];
   const port=diagnostic?new Proxy(physical,{
    get(target,key){
     const method=Reflect.get(target,key);
     if(typeof method!=="function")return method;
     if(key!=="digest"&&key!=="read")return method.bind(target);
     return async(path:string)=>{
      const result=await method.call(target,path);
      observations.push({method:String(key),path,result:key==="digest"?result:result===undefined?"missing":"read"});
      return result;
     };
    },
   }):physical;
   const compilerCurrent=async(obs:any,phys:any)=>{
    const current=await verification.runtimeCargoObservationCurrentV1(obs,{...ctx,root,cwd:obs.cwd,outDirectory:"",physical:phys});
    if(diagnostic)console.log(JSON.stringify({compilerCurrent:current,buildDirectory:obs.buildDirectory,cargoHome:ctx.cargoHome}));
    return current;
   };
   if(diagnostic)console.log(JSON.stringify({cacheRoot,workspaceManifest,output,owner}));
   const selected=await lanes.findCurrentLaneWasmV1(cacheRoot,async(r:any)=>{
    const start=observations.length;
    const verified=await verification.runtimeWasmObservationCurrentV1(r,{root,codeRoot:root,profile:"prototype",manifest,workspaceManifest,outputDirectory:output,owner,physical:port,compilerCurrent});
    if(diagnostic&&r.kind==="wgpu-wasm")console.log(JSON.stringify({receipt:r.compiler?.path,verified:!!verified,physicalOperations:observations.length-start,tail:observations.slice(Math.max(start,observations.length-12))}));
    return verified;
   });
   if(!selected)throw Error("No current uncut managed renderer receipt");
   const r=selected.receipt,receiptPath=join(dirname(r.compiler.path),"wasm.json"),receiptHash=hash(receiptPath),wasm=join(output,"semio-renderer-wgpu-component_bg.wasm"),glue=join(output,"semio-renderer-wgpu-component.js");
   const workerRoot=join(root,renderer,"📦️packages/🟦️typescript");
   workerApi.checkFrameWorkerCarrierCensus(workerRoot);
   const canonical=await workerApi.renderFrameWorker(workerRoot);
   const worker=resolve(canonical.path),canonicalWorkerSha256=createHash("sha256").update(canonical.content).digest("hex");
   if(hash(worker)!==canonicalWorkerSha256)throw Error("Published worker differs from canonical source projection");
   const bootRoot=join(root,renderer,"📦️packages/🦀️rust");
   const boots=await Promise.all([bootApi.renderBrowserBoot(bootRoot,root,"browser-boot"),bootApi.renderBrowserBoot(bootRoot,root,"renderer-boot")]);
   const bootHashes=boots.map((b:any)=>createHash("sha256").update(b.content).digest("hex"));
   if(boots.some((b:any,i:number)=>hash(b.path)!==bootHashes[i]))throw Error("Published boot differs from canonical source projection");
   const proof={browserBootSha256:bootHashes[0],rendererBootSha256:bootHashes[1],rendererWasmSha256:hash(wasm),rendererGlueSha256:hash(glue),workerSha256:hash(worker),receiptPath,receiptSha256:receiptHash,compilerPath:r.compiler.path,compilerSha256:r.compiler.sha256,profile:r.profile,sourceCut:null,outputDirectory:output};
   if(!r.outputs.some((x:any)=>x.path===wasm&&x.sha256===proof.rendererWasmSha256)||!r.outputs.some((x:any)=>x.path===glue&&x.sha256===proof.rendererGlueSha256)||hash(receiptPath)!==receiptHash)throw Error("Renderer evidence changed");
   if(JSON.stringify(JSON.parse(readFileSync(receiptPath,"utf8")))!==JSON.stringify(r))throw Error("Selected receipt identity changed");
   await physical.recheck();
   if(boots.some((b:any,i:number)=>hash(b.path)!==bootHashes[i])||hash(worker)!==canonicalWorkerSha256||hash(wasm)!==proof.rendererWasmSha256||hash(glue)!==proof.rendererGlueSha256||hash(receiptPath)!==receiptHash)throw Error("Evidence changed during verification");
   writeFileSync(join(import.meta.dir,"🗑️generated/wfc-wgpu-runtime-proof.json"),JSON.stringify(proof,null,2)+"\n");
   console.log(JSON.stringify(proof));
  }));
 }
}
issueRepositoryScriptProvidersV1(process.env);
await runWorkspaceScriptMain(new ScriptRouter(root,root).register("verify",Verify),{argv:["verify"],freshCapabilities:()=>createBuildBootstrapCapabilitiesV1(root,["run","@semio-tech/framework-renderer-wgpu:check-frame-worker"],process.env)});
