import {strict as assert} from "node:assert";
import {mkdirSync, mkdtempSync, lstatSync, readFileSync, renameSync, writeFileSync, rmSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const source=process.cwd(), workspace=mkdtempSync(join(process.env.SEMIO_FIXTURE_VOLUME!,"budget-graph-"));
const storage="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage", library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library", budget=library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget";
const load=(relative:string)=>import(pathToFileURL(join(source,relative)).href);
const {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope}=await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const {withRepositoryRuntimeEntriesV1}=await load(library+"/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts");
const {openNativePlatformStorageV1}=await load(storage+"/🌐️platform/🟦️.ts");
const {repositoryCacheBudgetV1}=await load(budget+"/🟦️.ts");
const {repositoryCacheStoreReservationV1}=await load(budget+"/📥️opening/🏪️store/🎟️reservation/🟦️.ts");
delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
try {
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"budgeted-graph",maximumElapsedMilliseconds:0},{},Date.now()),async(original:any)=>{
  const control=createIssuedResourceControlV1(original,"cache:budgeted-graph",90000);
  await withRepositoryRuntimeEntriesV1(source,original,control,async()=>{
   const owner=repositoryCacheBudgetV1(workspace);
   mkdirSync(owner.controlDirectory,{recursive:true});
   const lease=owner.partitions.leases, graph=owner.partitions.graph;
   const open=(part:any,namespace:string)=>openNativePlatformStorageV1({directory:part.directory,leaseDirectory:namespace,filesystemBytes:part.filesystemBytes,maximumPhysicalBytes:part.capacityBytes,control});
   const image=await open(lease,owner.controlDirectory);
   const namespace=join(image.root,"data"); mkdirSync(namespace,{recursive:true});
   try {
    for(const [id,part] of Object.entries(owner.partitions) as [string,any][]){
     if(id==="leases"||id==="graph")continue;
     const other=await open(part,namespace);await other.close();
    }
    let store=await open(graph,namespace);
    try {
     const prepared=await store.withExclusiveMaintenance({version:1,wait:true},async()=>{
      const f=lstatSync(store.image,{bigint:true});
      writeFileSync(join(store.root,"format.json"),JSON.stringify({version:1,partition:"graph",format:"graph-records-v3",snapshotVersion:2,recordEncoding:"gzip",backing:String(f.ino)+":"+String(f.size)})+"\n",{flag:"wx"});
     });
     assert.equal(prepared.acquired,true);
    } finally {await store.close();}
    store=await open(graph,namespace);
    try {
     const charge=await repositoryCacheStoreReservationV1(workspace,"graph",store,control);
     await charge.recheck();
    } finally {await store.close();}
   } finally {await image.close();}
   const run=()=>Bun.spawnSync([process.env.SEMIO_NAMESPACE_BINARY!,"repository-graph-read",join(workspace,".cache/b")],{stdout:"pipe",stderr:"pipe",timeout:20000});
   const good=run();assert.equal(good.exitCode,0,good.stderr.toString());assert.equal(good.stdout.toString().trim(),"Current");
   const imageReceipt=join(graph.directory,"image.json"),prior=readFileSync(imageReceipt);
   try {
    writeFileSync(imageReceipt,JSON.stringify({...JSON.parse(prior.toString()),maximumPhysicalBytes:graph.capacityBytes+1048576}));
    assert.notEqual(run().exitCode,0);
   }finally{writeFileSync(imageReceipt,prior);}
   const receipt=join(graph.directory,"m/graph.json"),bytes=readFileSync(receipt);
   writeFileSync(receipt,JSON.stringify({...JSON.parse(bytes.toString()),owner:"foreign"}));
   try {assert.notEqual(run().exitCode,0);}finally{writeFileSync(receipt,bytes);}
   renameSync(namespace,namespace+"-prior");
   try {assert.notEqual(run().exitCode,0);}finally{renameSync(namespace+"-prior",namespace);}
   const child=Bun.spawn([process.env.SEMIO_NAMESPACE_BINARY!,"repository-graph-held",join(workspace,".cache/b")],{stdin:"pipe",stdout:"pipe",stderr:"pipe"});
   const reader=child.stdout.getReader();
   assert.equal(new TextDecoder().decode((await reader.read()).value).trim(),"held");
   const otherReceipt=join(owner.partitions.diagnostics.directory,"image.json");
   renameSync(otherReceipt,otherReceipt+"-prior");
   try {
    writeFileSync(otherReceipt,readFileSync(otherReceipt+"-prior"));
    child.stdin.write("\n");child.stdin.end();
    assert.notEqual(await child.exited,0);assert.match(await new Response(child.stderr).text(),/Changed/);
   }finally{rmSync(otherReceipt,{force:true});renameSync(otherReceipt+"-prior",otherReceipt);}
   const restored=run();assert.equal(restored.exitCode,0,restored.stderr.toString());assert.equal(restored.stdout.toString().trim(),"Current");
   console.log(JSON.stringify({issuedPartitions:Object.keys(owner.partitions).length,unrelatedReceiptReplacementRefused:true,originalAllocated:true,afterOriginalClosed:true,heldGraph:"Current",wrongSizeRefused:true,foreignChargeRefused:true,missingNamespaceRefused:true,restored:true}));
  });
 });
}finally{rmSync(workspace,{recursive:true,force:true});}
