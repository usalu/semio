import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {spawn} from "node:child_process";
import {closeSync,fsyncSync,lstatSync,mkdirSync,mkdtempSync,openSync,readFileSync,realpathSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import Ajv from "ajv";

const root=process.cwd();
const storage="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage";
const store="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store";
const load=(path:string)=>import(pathToFileURL(join(root,path)).href);
const {openNativeFixedPlatformV1}=await load(storage+"/🧱️fixed/🟦️.ts");
const {acquireNativeStorageOwnerV1,recoverNativeStorageReservationV1}=await load(storage+"/🟦️.ts");
const {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope}=await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const {acquireQueuedResourceLease}=await load("🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts");
const {withRepositoryRuntimeEntriesV1}=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts");
const {planRepositoryGraphFormatV1}=await load(store+"/📇️format/🟦️.ts");
const document=(path:string)=>JSON.parse(readFileSync(join(root,path),"utf8"));
const formats=document(store+"/📇️format/🧬️schema/🔣️.json").$defs;
const quoteSchema=document(store+"/🧬️schema/🔣️.json");
const ajv=new Ajv({strict:true});
const validMarker=ajv.compile(formats.Marker),validQuote=ajv.compile(quoteSchema);
const parent=realpathSync(resolve(process.env.SEMIO_DIRECTORY_WITNESS_ROOT!));
const scratch=mkdtempSync(join(parent,"g-")),directory=join(scratch,"i"),leaseDirectory=join(scratch,"l"),foreign=join(scratch,"x");
mkdirSync(leaseDirectory);mkdirSync(foreign);
const binary=process.env.SEMIO_GRAPH_CUSTODY_BINARY!;
const filesystemBytes=33554432,maximumPhysicalBytes=34603008,owner="repository:graph-store";
const children=new Set<ReturnType<typeof spawn>>();

function publish(path:string,value:unknown) {
 const stage=path+".stage";
 const descriptor=openSync(stage,"wx",0o600);
 try{writeFileSync(descriptor,JSON.stringify(value)+"\n");fsyncSync(descriptor);}finally{closeSync(descriptor);}
 renameSync(stage,path);
}

function worker(mode:string) {
 const child=spawn(binary,[leaseDirectory,directory,mode,String(filesystemBytes),String(maximumPhysicalBytes),foreign],{stdio:["pipe","pipe","pipe"]});
 children.add(child);
 let out="",error="",ended=false;
 child.stdout!.on("data",chunk=>out+=chunk);
 child.stderr!.on("data",chunk=>error+=chunk);
 const result=new Promise<{code:number|null;signal:NodeJS.Signals|null}>((done,fail)=>{
  child.once("error",fail);child.once("close",(code,signal)=>{ended=true;children.delete(child);done({code,signal});});
 });
 return {child,result,output:()=>out,error:()=>error,ended:()=>ended};
}

async function waitLine(process:ReturnType<typeof worker>,line:string) {
 const until=Date.now()+10000;
 while(!process.output().split("\n").includes(line)){
  if(process.ended()||Date.now()>until)throw Error("Worker did not emit "+line+": "+process.error());
  await Bun.sleep(10);
 }
}

async function finish(process:ReturnType<typeof worker>) {
 process.child.stdin!.end("\n");
 const ended=await Promise.race([process.result,Bun.sleep(10000).then(()=>{throw Error("Worker did not exit: "+process.error());})]);
 assert.equal(ended.code,0,process.error());assert.equal(ended.signal,null);
}

try {
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"directory-graph-custody",maximumElapsedMilliseconds:0},{},Date.now()),async(original:any)=>{
  const control=createIssuedResourceControlV1(original,"cache:directory-graph-custody",90000);
  await withRepositoryRuntimeEntriesV1(root,original,control,async()=>{
   const options={directory,leaseDirectory,filesystemBytes,maximumPhysicalBytes,control};
   const first=await openNativeFixedPlatformV1(options);
   const policy={version:1,root:first.root,leaseDirectory,capacityBytes:maximumPhysicalBytes,maximumWorkspaceBytes:filesystemBytes,maximumArtifactBytes:filesystemBytes};
   const imageKey="native-fixed-image:"+directory,mappingKey="native-storage-mapping:"+createHash("sha256").update(first.root).digest("hex");
   const metadata=lstatSync(first.image);
   const {version,partition,format,snapshotVersion,recordEncoding,file}=formats.Protocol.const;
   const marker={version,partition,format,snapshotVersion,recordEncoding,backing:metadata.ino+":"+metadata.size};
   assert(validMarker(marker));
   const fixedIdentity={root:String(lstatSync(first.root).ino),backing:[metadata.dev,metadata.ino,metadata.size].join(":")};
   assert.deepEqual(planRepositoryGraphFormatV1({marker,allocationCount:0,names:[],identity:fixedIdentity}),{initialize:false,discard:false});
   try{
    const publication=await first.withExclusiveMaintenance({version:1,wait:true},async(port:any,held:any)=>{
     const backing=await port.observe(policy,held.control);
     publish(join(first.root,file),marker);
     await port.syncMetadata(backing,first.root,held.control);
    });
    assert(publication.acquired);
   }finally{await first.close();}

   const image=await openNativeFixedPlatformV1(options);
   let held:ReturnType<typeof worker>|undefined;
   let journalKey:string|undefined;
   const write=(resource:string,timeoutMs:number,directory=leaseDirectory)=>acquireQueuedResourceLease({directory,resource,mode:"exclusive",owner:"three-original-writer",signal:control.signal,timeoutMs});
   let journalEvents: string[]=[];
   try {
    const reservation=await acquireNativeStorageOwnerV1({policy,control,port:image.port,owner,kind:"artifact-publication",bytes:filesystemBytes});
    assert.equal(reservation.allocation.phase,"committed");
    journalKey="native-storage:"+reservation.backing.identity;
    const quote={version:1,allocation:reservation.allocation.id,owner,bytes:filesystemBytes};
    assert(validQuote(quote));
    const quoteWriter=await write("repository-cache-charge:"+image.root,5000);
    try{
     publish(join(image.root,"graph.json"),quote);
     await image.port.syncMetadata(reservation.backing,image.root,control);
    }finally{quoteWriter.release();}
    const retained=await recoverNativeStorageReservationV1({policy,control,port:image.port,id:quote.allocation});
    await retained.recheck();
    assert.deepEqual(retained.allocation,reservation.allocation);
    const journal=readFileSync(join(image.root,"storage-events.jsonl"),"utf8").trimEnd().split("\n").map(line=>JSON.parse(line));
    journalEvents=journal.map(row=>row.type);
    assert.deepEqual(journalEvents,["reserved","committed"]);
    assert.equal(journal[0].allocation.id,quote.allocation);
    assert.equal(journal[1].id,quote.allocation);
    (await write(journalKey,5000,foreign)).release();

    for(const [mode,line] of [["three-swapped","refused"],["three-foreign","refused"],["three-cancelled","cancelled"]]){
     const process=worker(mode);await waitLine(process,line);await finish(process);
    }
    (await write(journalKey,5000)).release();
    held=worker("three");await waitLine(held,"current");
   }finally{await image.close();}

   assert(held&&journalKey);
   const keys=[imageKey,mappingKey,journalKey];
   for(const resource of keys){
    await assert.rejects(async()=>{const grant=await write(resource,300);grant.release();},/timed out/i,resource);
   }
   await finish(held);
   for(const resource of keys)(await write(resource,5000)).release();
   console.log(JSON.stringify({version:1,currentMarker:true,journalEvents,swappedThirdRefused:true,foreignThirdRefused:true,projectionCancelled:true,allExclusiveWritersWaited:true,allExclusiveWritersAfterRelease:true}));
  });
 });
}finally{
 for(const child of children)child.stdin?.end("\n");
 await Promise.all([...children].map(child=>new Promise<void>((done,fail)=>{
  const deadline=setTimeout(()=>{child.kill();fail(Error("Private custody worker still held during teardown"));},10000);
  child.once("close",()=>{clearTimeout(deadline);done();});
 })));
 rmSync(scratch,{recursive:true,force:true});
}
