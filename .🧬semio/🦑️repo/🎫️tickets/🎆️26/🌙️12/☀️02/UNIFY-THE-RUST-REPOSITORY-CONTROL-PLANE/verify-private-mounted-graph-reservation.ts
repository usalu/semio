import {strict as assert} from "node:assert";
import {mkdirSync,readFileSync,rmSync,writeFileSync,existsSync,lstatSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
const sourceRoot=process.cwd(),state=resolve(process.env.SEMIO_PRIVATE_MOUNT_ROOT!,"s"),workspace=state,directory=join(state,".cache/b/g"),leases=join(state,".cache/b/l/m/data"),mount=join(directory,"m");
if(existsSync(state))throw Error("Fresh private machine-state directory required");mkdirSync(leases,{recursive:true});delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
const load=(path:string)=>import(pathToFileURL(join(sourceRoot,path)).href);
const {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope}=await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const {withRepositoryRuntimeEntriesV1}=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts");
const {repositoryCacheBudgetV1}=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts");
const {repositoryCacheStoreReservationV1}=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🎟️reservation/🟦️.ts");
const {openNativePlatformStorageV1}=await load("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts");
const {createGenerationStoreV1}=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/🟨️.mjs");
const material=JSON.parse(readFileSync(join(import.meta.dir,"graph-sealed-head-material.json"),"utf8")),binary=process.env.SEMIO_GRAPH_CUSTODY_BINARY;

try{await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"private-graph-reservation",maximumElapsedMilliseconds:0},{},Date.now()),async(original:any)=>{
 const control=createIssuedResourceControlV1(original,"cache:private-reservation",120000);
 await withRepositoryRuntimeEntriesV1(sourceRoot,original,control,async()=>{const policy=repositoryCacheBudgetV1(workspace).partitions.graph;assert.equal(policy.directory,directory);
 const options={directory,leaseDirectory:leases,filesystemBytes:policy.filesystemBytes,maximumPhysicalBytes:policy.capacityBytes,control};
 let image=await openNativePlatformStorageV1(options);
 const initialized=await image.withExclusiveMaintenance({version:1,wait:true},async(_port:any,custody:any)=>{assert.equal(custody.kind,"kernel-ex");const f=lstatSync(image.image,{bigint:true});writeFileSync(join(image.root,"format.json"),JSON.stringify({version:1,partition:"graph",format:"graph-records-v3",snapshotVersion:2,recordEncoding:"gzip",backing:String(f.ino)+":"+String(f.size)})+"\n",{flag:"wx"});});assert(initialized.acquired);await image.close();image=await openNativePlatformStorageV1(options);
 const native=()=>spawnSync(binary!,[leases,directory,"mounted-read",String(policy.filesystemBytes),String(policy.capacityBytes),String(policy.maximumArtifactBytes)],{encoding:"utf8",timeout:15000});
 try{const created=await repositoryCacheStoreReservationV1(workspace,"graph",image,control);const recovered=await repositoryCacheStoreReservationV1(workspace,"graph",image,control,true);assert.deepEqual(recovered.allocation,created.allocation);await recovered.recheck();const path=join(image.root,"graph.json"),bytes=readFileSync(path),receipt=JSON.parse(bytes.toString());assert.equal(receipt.allocation,recovered.allocation.id);assert.equal(receipt.owner,"repository:graph-store");
 if(binary){const accepted=native();assert.equal(accepted.status,0,accepted.stderr);assert.equal(accepted.stdout.trim(),"Current");}
 const generations=join(image.root,"generations"),head=JSON.parse(Buffer.from(material.pointer,"base64").toString()),document=JSON.parse(Buffer.from(material.manifest,"base64").toString());mkdirSync(join(generations,"m"),{recursive:true});mkdirSync(join(generations,"o"));writeFileSync(join(generations,"current.json"),Buffer.from(material.pointer,"base64"));writeFileSync(join(generations,"m",head.manifest+".json"),Buffer.from(material.manifest,"base64"));for(const [digest,body] of Object.entries(material.fragments))writeFileSync(join(generations,"o",digest+".json.br"),Buffer.from(body as string,"base64"));
 const store=createGenerationStoreV1({root:generations,holds:async()=>true,resources:{facts:"private-graph-facts"}}),current=await store.read(control.signal);assert.equal(current.manifest.identity,material.identity);assert.equal(current.pointer.generation,document.generation);const listing=await store.catalog(current,{signal:control.signal});assert.deepEqual(listing.projects.map((row:any)=>row.name),["p0"]);assert.equal(listing.unavailable.length,1);await recovered.recheck();await image.recheck();
 const headBinary=process.env.SEMIO_GRAPH_HEAD_BINARY;if(headBinary){
  const request={version:1,subject:"projects",presentation:"names",backend:"mounted",image:directory,namespace:leases,capacityBytes:policy.capacityBytes,filesystemBytes:policy.filesystemBytes,artifactBytes:policy.maximumArtifactBytes,identity:material.identity,implementation:document.implementation};
  const query=(changes:object={})=>spawnSync(headBinary,["--native-current-catalogue"],{input:JSON.stringify({...request,...changes}),encoding:"utf8",timeout:20000,maxBuffer:1048576});
  const accepted=query();assert.equal(accepted.status,0,accepted.stderr);const currentNative=JSON.parse(accepted.stdout);assert.equal(currentNative.version,1);assert.deepEqual(currentNative.current.catalogue.names,listing.projects.map((row:any)=>row.name).sort());assert.deepEqual(currentNative.current.catalogue.unavailable,listing.unavailable);assert.equal(currentNative.current.generation,head.generation);assert.equal(currentNative.current.stale,false);
  const drift=query({implementation:"0".repeat(64)});assert.equal(drift.status,0,drift.stderr);assert.equal(JSON.parse(drift.stdout).current.stale,true);
  const pointer=join(generations,"current.json"),originalPointer=readFileSync(pointer);try{writeFileSync(pointer,JSON.stringify({version:1,generation:head.generation+1,manifest:null,parent:head.manifest,reason:"closure-missing"}));const invalid=query();assert.equal(invalid.status,75,invalid.stderr);assert.equal(invalid.stdout,"");}finally{writeFileSync(pointer,originalPointer);}
  const global=join(generations,"o",document.global+".json.br"),originalGlobal=readFileSync(global);try{writeFileSync(global,"corrupt");const corrupt=query();assert.equal(corrupt.status,75,corrupt.stderr);assert.equal(corrupt.stdout,"");}finally{writeFileSync(global,originalGlobal);}
  const again=query();assert.equal(again.status,0,again.stderr);assert.deepEqual(JSON.parse(again.stdout).current.catalogue,currentNative.current.catalogue);console.log(JSON.stringify({version:1,nativeCurrent:true,implementationDrift:true,invalidatedRefused:true,corruptFragmentRefused:true,restored:true}));
 }


 try{writeFileSync(path,JSON.stringify({...receipt,owner:"foreign"}));if(binary){const foreign=native();assert.notEqual(foreign.status,0,foreign.stdout);}
 await assert.rejects(()=>repositoryCacheStoreReservationV1(workspace,"graph",image,control,true));}finally{writeFileSync(path,bytes);}
 if(binary){const restored=native();assert.equal(restored.status,0,restored.stderr);assert.equal(restored.stdout.trim(),"Current");}
 const recoveredAgain=await repositoryCacheStoreReservationV1(workspace,"graph",image,control,true);assert.equal(recoveredAgain.allocation.id,created.allocation.id);await recoveredAgain.recheck();console.log(JSON.stringify({version:1,existingOnlyRecovered:true,foreignReceiptRefused:true,restoredReceiptRecovered:true,retainedSealedCatalogue:true,nativeMountedRead:!!binary,allocation:recovered.allocation,backing:recovered.backing,policy}));
 }finally{await image.close();}
 });
});}finally{if(existsSync(mount)){const detached=spawnSync("repo",["tools","exec","--light","hdiutil","--","detach",mount],{encoding:"utf8"});if(detached.status!==0)throw Error("Private image detach failed: "+detached.stderr);}rmSync(state,{recursive:true,force:true});}
