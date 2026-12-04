import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {mkdirSync,renameSync,rmSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(), mount=process.env.SEMIO_FIXTURE_MOUNT!, workspace=join(mount,"w"), directory=join(workspace,".cache/b/l"), leaseDirectory=join(workspace,".cache/b/c");
const load=(p:string)=>import(pathToFileURL(join(root,p)).href);
const storage="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage";
const opening="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
const {openNativeFixedPlatformV1}=await load(storage+"/🧱️fixed/🟦️.ts");
const {withRepositoryCommandCustodyV1,withExistingRepositoryLeaseNamespaceV1,repositoryLeaseDirectoryV1}=await load(opening);
const {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope}=await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const {withRepositoryRuntimeEntriesV1}=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts");
mkdirSync(leaseDirectory,{recursive:true});
const leaseModule=join(root,"🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts");
const childCode=`const {acquireQueuedResourceLease}=await import(process.env.LEASE_MODULE); try {const l=await acquireQueuedResourceLease({directory:process.env.LEASE_DIR,resource:process.env.LEASE_RESOURCE,mode:"exclusive",owner:"namespace-witness-child",signal:new AbortController().signal,timeoutMs:400});l.release();console.log("granted")}catch(e){if(!String(e).match(/timed out/i))throw e;console.log("blocked")}`;
function probe(resource:string){const c=Bun.spawnSync([process.execPath,"-e",childCode],{cwd:root,env:{...process.env,LEASE_MODULE:leaseModule,LEASE_DIR:leaseDirectory,LEASE_RESOURCE:resource},stdout:"pipe",stderr:"pipe"});assert.equal(c.exitCode,0,c.stderr.toString());return c.stdout.toString().trim();}
try {
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"lease-namespace-proof",maximumElapsedMilliseconds:0},{},Date.now()),async (original:any)=>{
  const control=createIssuedResourceControlV1(original,"cache:lease-namespace-proof",90000);
  await withRepositoryRuntimeEntriesV1(root,original,control,async()=>{
   const image=await openNativeFixedPlatformV1({directory,leaseDirectory,filesystemBytes:33554432,maximumPhysicalBytes:34603008,control});
   try {
    const data=repositoryLeaseDirectoryV1(workspace); mkdirSync(data,{recursive:true});
    const imageResource="native-fixed-image:"+directory, mappingResource="native-storage-mapping:"+createHash("sha256").update(image.root).digest("hex");
    await withRepositoryCommandCustodyV1(workspace,image,async()=>{
     const answer=await withExistingRepositoryLeaseNamespaceV1(workspace,control,async(actual:string)=>{
      assert.equal(actual,data); assert.equal(probe(imageResource),"blocked"); assert.equal(probe(mappingResource),"granted"); return 42;
     });assert.equal(answer,42);
     await assert.rejects(withExistingRepositoryLeaseNamespaceV1(workspace,control,async()=>{renameSync(data,data+"-old");mkdirSync(data);}),/Original command lease namespace changed/);
     rmSync(data,{recursive:true});renameSync(data+"-old",data);
    });
    if (process.env.SEMIO_NAMESPACE_BINARY) {
     for (const replace of [false,true]) {
      const child=Bun.spawn([process.env.SEMIO_NAMESPACE_BINARY,leaseDirectory,directory,"namespace-read","33554432","34603008"],{stdin:"pipe",stdout:"pipe",stderr:"pipe"});
      const reader=child.stdout.getReader();const first=await reader.read();assert.equal(new TextDecoder().decode(first.value).trim(),"held");
      assert.equal(probe(imageResource),"blocked");assert.equal(probe(mappingResource),"granted");
      if(replace){renameSync(data,data+"-old");mkdirSync(data);}
      child.stdin.write("\n");child.stdin.end();const status=await child.exited;
      const rest=await new Response(new ReadableStream({async pull(controller){const row=await reader.read();if(row.done)controller.close();else controller.enqueue(row.value);}})).text();
      if(replace){assert.notEqual(status,0);rmSync(data,{recursive:true});renameSync(data+"-old",data);}else{assert.equal(status,0);assert.match(rest,/accepted/);}
     }
     console.log(JSON.stringify({rustSharedImageHeld:true,rustMappingAvailable:true,rustStableAccepted:true,rustReplacementRejected:true}));
    }
    console.log(JSON.stringify({genuineOriginal:true,callbackAccepted:true,imageWriterBlocked:true,mappingWriterGranted:true,replacementRejected:true}));
   } finally {await image.close();}
   assert.equal(probe("native-fixed-image:"+directory),"granted");
   if(process.env.SEMIO_NAMESPACE_BINARY){
    const child=Bun.spawn([process.env.SEMIO_NAMESPACE_BINARY,leaseDirectory,directory,"namespace-read","33554432","34603008"],{stdin:"pipe",stdout:"pipe",stderr:"pipe"});
    const reader=child.stdout.getReader();const first=await reader.read();assert.equal(new TextDecoder().decode(first.value).trim(),"held");
    assert.equal(probe("native-fixed-image:"+directory),"blocked");
    child.stdin.write("\n");child.stdin.end();assert.equal(await child.exited,0);
    assert.equal(probe("native-fixed-image:"+directory),"granted");
    console.log(JSON.stringify({soloRustWriterBlocked:true,writerAfterRustExit:true}));
   }
   console.log(JSON.stringify({imageWriterAfterClose:true}));
  });
 });
} finally {rmSync(workspace,{recursive:true,force:true});}
