import { createHash, randomBytes } from "node:crypto";
import { lstat, open, readdir, readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { withMountedUploaderV1 } from "./uploader-mounted-owner.ts";

const library=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const units=join(library,"⚡️caching/🦀️cargo/🗃️unit-cache");
const cas=join(library,"🏗️build/🗄️cas");
const { newestBuildRunV1, newestEntryV1, readSpilledEntryV1 }=await import(join(units,"💾️store/🟦️.ts"));
const { spoolDirectoryV1 }=await import(join(units,"🛰️fleet/📏️spool-size/🟦️.ts"));
const { drainUploadsV1 }=await import(join(units,"🛰️fleet/📤️uploader/🟦️.ts"));
const { withDeadline }=await import(resolve("🧰️framework/🔨️modules/⏳️async/🔔️event-wait/🟦️.ts"));
const { casObjectPathV1 }=await import(join(cas,"🗃️store/🟦️.ts"));
const { casPinDirectoryV1, pinCasV1, releaseCasPinsV1 }=await import(join(cas,"📌️pins/🟦️.ts"));
const { CAS_POLICY_V1 }=await import(join(cas,"🧬️schema/🟦️.ts"));
const schema=(await import(join(units,"🛰️fleet/🧬️schema/🔣️.json"),{with:{type:"json"}})).default;
const { validateJsonSchemaSubset }=await import(resolve("🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts"));
const { processIdentityForPidV1 }=await import(resolve("🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts"));

const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const digestPattern=/^[0-9a-f]{64}$/u;
type SpoolHandOffBounds=Readonly<{jobs:number;recordBytes:number;digests:number}>;
type SpoolHandOffInput=Readonly<{root:string;hostCas:string;maximum:SpoolHandOffBounds;signal:AbortSignal}>;
type SpoolHandOffJob=Readonly<{version:1;key:string;localKey:string;run?:boolean}>;

async function readRecord(path:string,maximum:number):Promise<string>{
 const first=await lstat(path,{bigint:true});
 if(!first.isFile()||first.size<=0n||first.size>BigInt(maximum))throw Error("unreadable spool record");
 const file=await open(path,"r");
 try{
  const entry=await file.stat({bigint:true});
  if(entry.ino!==first.ino||entry.dev!==first.dev||entry.size!==first.size||entry.mtimeNs!==first.mtimeNs)throw Error("changed spool record");
  const buffer=Buffer.alloc(Number(first.size));
  let offset=0;
  while(offset<buffer.length){
   const {bytesRead}=await file.read(buffer,offset,buffer.length-offset,offset);
   if(bytesRead===0)throw Error("incomplete spool record");
   offset+=bytesRead;
  }
  const last=await lstat(path,{bigint:true});
  if(last.ino!==first.ino||last.dev!==first.dev||last.mtimeNs!==first.mtimeNs||last.size!==first.size)throw Error("changed spool record");
  return buffer.toString("utf8");
 }finally{await file.close();}
}

async function captureQueue(input:SpoolHandOffInput){
 const directory=spoolDirectoryV1(input.root),names=(await readdir(directory)).filter(name=>name.endsWith(".json")).sort();
 if(names.length>input.maximum.jobs)throw Error("spool membership exceeds the handoff budget");
 const content=new Set<string>(),manifest=createHash("sha256");
 for(const name of names){
  input.signal.throwIfAborted();
  const raw=await readRecord(join(directory,name),input.maximum.recordBytes),job=JSON.parse(raw) as SpoolHandOffJob;
  if(validateJsonSchemaSubset(schema.definitions.SpoolJob,job,schema).length||!name.endsWith("-"+job.key.slice(0,16)+".json"))throw Error("invalid spool job identity");
  const entry=job.run===true?newestBuildRunV1(input.root,job.localKey):newestEntryV1(input.root,job.localKey)??readSpilledEntryV1(input.root,job.localKey);
  if(!entry)throw Error("spooled artifact entry unavailable");
  const digests=[...new Set<string>([...entry.outputs.map((item:{sha256:string})=>item.sha256),entry.stdout,entry.stderr].filter((value):value is string=>typeof value==="string"))].sort();
  if(digests.some(value=>!digestPattern.test(value)))throw Error("invalid spool artifact identity");
  for(const digest of digests)content.add(digest);
  if(content.size>input.maximum.digests)throw Error("spool manifests exceed the handoff budget");
  manifest.update(JSON.stringify([name,sha(raw),digests])+"\n");
 }
 return {generation:manifest.digest("hex"),objects:[...content].sort(),jobs:names.length};
}

async function requireObjects(hostCas:string,objects:readonly string[],signal?:AbortSignal){
 for(const digest of objects){
  signal?.throwIfAborted();
  const stat=await lstat(casObjectPathV1(hostCas,digest)).catch(error=>{if(error.code!=="ENOENT")throw error;});
  if(!stat?.isFile())throw Error("queued object has no host CAS custody");
 }
}

/** 🪪️ Acquires independent host pins for a bounded, mounted queue snapshot. Call while holding the exact mounted reader. */
export async function prepareUploaderSpoolHandoffV1(input:SpoolHandOffInput,ports:Readonly<{afterPin?:()=>Promise<void>}>={}){
 if(!Object.values(input.maximum).every(n=>Number.isSafeInteger(n)&&n>0))throw Error("closed spool budget required");
 const snapshot=await captureQueue(input),holder="unit-handoff-"+sha(input.root).slice(0,16)+"-"+randomBytes(8).toString("hex");
 const owner=processIdentityForPidV1(process.pid),pinPath=join(casPinDirectoryV1(input.hostCas),holder+".json");
 const verify=async()=>{
  const record=JSON.parse(await readFile(pinPath,"utf8"));
  if(record.holder!==holder||record.pid!==owner.pid||record.startMs!==owner.startMs||record.expiresAtMs<=Date.now()||JSON.stringify(record.digests)!==JSON.stringify(snapshot.objects))throw Error("spool pin publication lost custody");
  return record.expiresAtMs as number;
 };
 const publish=()=>pinCasV1(input.hostCas,CAS_POLICY_V1,holder,snapshot.objects,CAS_POLICY_V1.leaseMaxMs,Date.now());
 let published=false;
 try{
  await requireObjects(input.hostCas,snapshot.objects,input.signal);
  await publish();
  published=true;
  await ports.afterPin?.();
  const expiresAtMs=await verify();
  const confirmed=await captureQueue(input);
  if(confirmed.generation!==snapshot.generation)throw Error("spool membership changed before handoff");
  await requireObjects(input.hostCas,snapshot.objects,input.signal);
  input.signal.throwIfAborted();
  let active:Promise<unknown>=Promise.resolve(),closed:Promise<void>|undefined;
  const renew=(signal?:AbortSignal)=>{
   if(closed!==undefined)return Promise.reject(Error("closed spool handoff pin"));
   const next=active.then(async()=>{
    signal?.throwIfAborted();
    await verify();
    await requireObjects(input.hostCas,snapshot.objects,signal);
    signal?.throwIfAborted();
    await publish();
    return verify();
   });
   active=next.catch(()=>undefined);
   return next;
  };
  const release=()=>closed??=active.then(()=>releaseCasPinsV1(input.hostCas,holder));
  return Object.freeze({holder,generation:snapshot.generation,jobs:snapshot.jobs,objects:snapshot.objects.length,expiresAtMs,renew,release});
 }catch(error){
  if(published)await releaseCasPinsV1(input.hostCas,holder);
  throw error;
 }
}

/** 🛟️ Keeps a prepared host pin provisional until the exact mounted reader has verified and released custody. */
export async function prepareMountedUploaderHandoffV1(input:SpoolHandOffInput,mounted:Parameters<typeof withMountedUploaderV1>[0],timeoutMs:number,port:Parameters<typeof withMountedUploaderV1>[3],seams:Parameters<typeof prepareUploaderSpoolHandoffV1>[1]={}){
 let prepared:Awaited<ReturnType<typeof prepareUploaderSpoolHandoffV1>>|undefined;
 try{
  return await withMountedUploaderV1(mounted,input.signal,timeoutMs,port,async root=>{
   if(root!==input.root)throw Error("exact mounted handoff root required");
   prepared=await prepareUploaderSpoolHandoffV1(input,seams);
   return prepared;
  });
 }catch(error){await prepared?.release();throw error;}
}

/** ⏳️ Drains one bounded uploader turn between provisional and successor CAS pins while both image readers are held. */
export async function drainMountedUploaderTurnV1(input:SpoolHandOffInput,mounted:Parameters<typeof withMountedUploaderV1>[0],limits:Readonly<{leaseMs:number;turnMs:number}>,port:Parameters<typeof withMountedUploaderV1>[3],environment:Readonly<Record<string,string|undefined>>,drain:typeof drainUploadsV1=drainUploadsV1){
 if(!Number.isSafeInteger(limits.turnMs)||limits.turnMs<=0)throw Error("bounded uploader turn required");
 let before:Awaited<ReturnType<typeof prepareUploaderSpoolHandoffV1>>|undefined;
 let after:Awaited<ReturnType<typeof prepareUploaderSpoolHandoffV1>>|undefined;
 try{
  return await withMountedUploaderV1(mounted,input.signal,limits.leaseMs,port,async root=>{
   if(root!==input.root)throw Error("exact mounted handoff root required");
   before=await prepareUploaderSpoolHandoffV1(input);
   const result=await withDeadline(limits.turnMs,input.signal,signal=>drain(root,environment,{idleMilliseconds:0,signal}));
   if(result==="busy")throw Error("another drainer holds the spool claim");
   input.signal.throwIfAborted();
   after=await prepareUploaderSpoolHandoffV1(input);
   return Object.freeze({result,handoff:after});
  });
 }catch(error){await after?.release();throw error;}
 finally{await before?.release();}
}
