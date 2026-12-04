import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {mkdtempSync,mkdirSync,readFileSync,rmSync,lstatSync,realpathSync} from "node:fs";
import {join,resolve} from "node:path";
import {spawn,spawnSync} from "node:child_process";
import {pathToFileURL} from "node:url";
const root=process.cwd(), storage="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage";
const load=(path:string)=>import(pathToFileURL(join(root,path)).href);
const {openNativeFixedPlatformV1}=await load(storage+"/🧱️fixed/🟦️.ts");
const {nativeDirectoryMappingV1,observeNativeDirectoryStateV1,readNativeDirectoryAnchorFileV1,observeNativeDirectoryIdentityV1}=await load(storage+"/📁️directory/🟦️.ts");
const {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope}=await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const {acquireQueuedResourceLease}=await load("🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts");
const {withRepositoryRuntimeEntriesV1}=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts");
const parent=realpathSync(resolve(process.env.SEMIO_DIRECTORY_WITNESS_ROOT!)), scratch=mkdtempSync(join(parent,"w-")),directory=join(scratch,"i"),leaseDirectory=join(scratch,"l");
mkdirSync(leaseDirectory);
const binary=process.env.SEMIO_GRAPH_CUSTODY_BINARY;
const children=new Set<ReturnType<typeof spawn>>();
function worker(mode:string){
 const child=spawn(binary!,[leaseDirectory,directory,mode],{stdio:["pipe","pipe","pipe"]});children.add(child);let out="",err="",ended=false;
 child.stdout!.on("data",chunk=>out+=chunk);child.stderr!.on("data",chunk=>err+=chunk);
 const result=new Promise<{code:number|null;signal:NodeJS.Signals|null}>((done,fail)=>{child.once("error",fail);child.once("close",(code,signal)=>{ended=true;children.delete(child);done({code,signal});});});
 return {child,result,output:()=>out,error:()=>err,ended:()=>ended};
}
async function waitLine(child:ReturnType<typeof worker>,line:string){const until=Date.now()+10000;while(!child.output().split("\n").includes(line)){if(child.ended())throw Error("Worker exited before "+line+": "+child.error());if(Date.now()>until)throw Error("Worker timed out waiting for "+line+": "+child.error());await Bun.sleep(20);}}
async function finish(child:ReturnType<typeof worker>){const result=await Promise.race([child.result,Bun.sleep(10000).then(()=>{throw Error("Worker did not exit: "+child.error());})]);assert.equal(result.code,0,child.error());assert.equal(result.signal,null);}

try{await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"directory-identity-witness",maximumElapsedMilliseconds:0},{},Date.now()),async (original:any)=>{
 const control=createIssuedResourceControlV1(original,"cache:directory-identity-witness",90000),filesystemBytes=33554432,maximumPhysicalBytes=34603008;
 await withRepositoryRuntimeEntriesV1(root,original,control,async()=>{
 let held:ReturnType<typeof worker>|undefined;
 const image=await openNativeFixedPlatformV1({directory,leaseDirectory,filesystemBytes,maximumPhysicalBytes,control});
 try{
  const policy={version:1,root:image.root,leaseDirectory,capacityBytes:maximumPhysicalBytes,maximumWorkspaceBytes:filesystemBytes,maximumArtifactBytes:filesystemBytes};
  const read=async()=>{await image.recheck(control);const anchor=lstatSync(image.image),rootStat=lstatSync(image.root),placeholder=lstatSync(join(directory,"v")),receiptBytes=readFileSync(join(directory,"image.json")),receipt=JSON.parse(receiptBytes.toString()),mapping=nativeDirectoryMappingV1(directory),backing=await image.port.observe(policy,control);assert(backing);return {anchor:{dev:anchor.dev,ino:anchor.ino,size:anchor.size,nlink:anchor.nlink},root:{dev:rootStat.dev,ino:rootStat.ino,mode:rootStat.mode},placeholder:{dev:placeholder.dev,ino:placeholder.ino,mode:placeholder.mode},receipt,receiptSha256:createHash("sha256").update(receiptBytes).digest("hex"),mapping,backing,state:observeNativeDirectoryStateV1(directory),anchorData:readNativeDirectoryAnchorFileV1(directory)};};
  const first=await read(),second=await read();assert.deepEqual(first,second);const result=spawnSync("repo",["tools","exec","--light","python","--",join(import.meta.dir,"verify-directory-partition-oracle.py"),directory],{encoding:"utf8",cwd:root});assert.equal(result.status,0,result.stderr);const oracle=JSON.parse(result.stdout);for(const field of ["anchor","root","placeholder","receipt","receiptSha256","mapping"] as const)assert.deepEqual(first[field],oracle[field]);assert.equal(first.backing.identity,oracle.identity);assert.equal(first.state,"attached");assert.equal(first.anchor.nlink,1);const expected=JSON.stringify({kind:"directory-partition",anchor:[first.anchor.dev,first.anchor.ino,first.anchor.size],volume:observeNativeDirectoryIdentityV1(image.root)});assert.equal(first.mapping,expected);assert.equal(first.backing.identity,JSON.stringify([process.platform,first.anchor.dev,first.anchor.ino,first.anchor.size,expected]));assert.equal(first.backing.root,image.root);assert.equal(first.backing.maximumPhysicalBytes,maximumPhysicalBytes);assert.equal(first.anchorData.underlying.dev,String(first.placeholder.dev));assert.equal(first.anchorData.underlying.ino,String(first.placeholder.ino));if(binary){
   await image.port.withJournal(control,async()=>{
    for(const mode of ["swapped","foreign"]){const rejected=worker(mode);await waitLine(rejected,"refused");rejected.child.stdin!.end("\n");await finish(rejected);}
    held=worker("bound");await waitLine(held,"held");
   });
  }
  const attachment=process.env.SEMIO_DIRECTORY_ATTACHMENT_BINARY;
  if(attachment){
   const {default:Ajv}=await import("ajv");
   const tests=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/📁️directory/📋️observation/🧪️tests");
   const corpus=JSON.parse(readFileSync(join(tests,"🧫️fixtures","🔣️.json"),"utf8"));
   assert(new Ajv({strict:true}).compile(JSON.parse(readFileSync(join(tests,"🧬️schema","🔣️.json"),"utf8")))(corpus));
   const native=await image.port.withJournal(control,()=>Promise.resolve(spawnSync(attachment,["--exact","directory::observation::tests::original_owner_probe","--nocapture"],{encoding:"utf8",timeout:10000,env:{...process.env,SEMIO_REAL_DIRECTORY_ATTACHMENT:directory,SEMIO_DIRECTORY_FILESYSTEM_BYTES:String(filesystemBytes),SEMIO_DIRECTORY_MAXIMUM_PHYSICAL_BYTES:String(maximumPhysicalBytes)}})));
   assert.equal(native.status,0,native.stderr);const line=native.stdout.split("\n").find(line=>line.startsWith("original-attachment "));assert(line);
   assert.deepEqual(JSON.parse(line.slice("original-attachment ".length)),{root:image.root,backing:image.image,resource:"native-storage:"+oracle.identity,maximumPhysicalBytes});
   console.log(JSON.stringify({version:1,nativeAttachmentMatchesOriginal:true}));
  }
  console.log(JSON.stringify({version:1,directory,leaseDirectory,...first}));
 }finally{await image.close();}
 if(binary){
  assert(held);
  const resources=["native-fixed-image:"+directory,"native-storage-mapping:"+createHash("sha256").update(image.root).digest("hex")];
  const writer=async(resource:string,timeoutMs:number)=>acquireQueuedResourceLease({directory:leaseDirectory,resource,mode:"exclusive",owner:"interop-writer",signal:new AbortController().signal,timeoutMs});
  for(const resource of resources){let granted=false;try{const lease=await writer(resource,350);granted=true;lease.release();}catch(error){assert.match(String(error),/timed out/i);}assert.equal(granted,false,resource);}
  held.child.stdin!.end("\n");await finish(held);
  for(const resource of resources){const lease=await writer(resource,5000);lease.release();}
  console.log(JSON.stringify({version:1,correctNamespaceHeld:true,swappedAndForeignRefused:true,bothExclusiveWaited:true,bothExclusiveAfterRelease:true}));
 }
 });
});}finally{for(const child of children)child.kill();rmSync(scratch,{recursive:true,force:true});}
