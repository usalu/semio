import {lstat,opendir} from "node:fs/promises";
import type {Dir} from "node:fs";
import {isAbsolute,join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.policy.const;

type BlobFacts=Readonly<{isFile():boolean;mtimeMs:number;blocks?:number;nlink:number}>;
type DirectoryIdentity=Readonly<{dev:bigint;ino:bigint;birthtimeNs:bigint}>;
type EligibilityStatus="complete"|"absent"|"entry-limit"|"deadline"|"cancelled"|"unavailable"|"changed"|"counter-limit";
export type RemoteExecutionBlobEligibilityOptionsV1=Readonly<{maximumEntries?:number;withinMilliseconds?:number}>;
export type RemoteExecutionBlobEligibilityV1=Readonly<{
 version:1;status:EligibilityStatus;entries:number;shards:number;eligibleBlobs:number;
 logicalBytes:number;observedAllocatedBytes:number;observedAllocationCount:number;
}>;
type Reader=Readonly<{run<T>(body:()=>T|Promise<T>):Promise<T>}>;

class ScanStop extends Error {
 constructor(readonly status:EligibilityStatus){super(status);}
}

const code=(error:unknown)=>(error as NodeJS.ErrnoException)?.code;
const same=(left:DirectoryIdentity,right:DirectoryIdentity):boolean=>
 left.dev===right.dev&&left.ino===right.ino&&left.birthtimeNs===right.birthtimeNs;
const pathFits=(path:string):boolean=>path.length<=256;

function positive(value:number|undefined,maximum:number):number{
 const chosen=value??maximum;
 if(!Number.isSafeInteger(chosen)||chosen<1||chosen>maximum)throw new RangeError("Invalid worker blob eligibility scan bound");
 return chosen;
}

/** 🕰️ The cutoff used by worker eviction and read-only inventory. */
export function remoteExecutionBlobProtectionV1(now:number):number{return now-policy.protectionMilliseconds;}

/** 🧾 Classifies the same file metadata for worker eviction and eligibility. */
export function remoteExecutionBlobStateV1(name:string,info:BlobFacts,protectedAfter:number):"excluded"|"temporary"|"recent"|"eligible"{
 if(!info.isFile())return "excluded";
 if(name.endsWith(".tmp"))return "temporary";
 return info.mtimeMs<=protectedAfter?"eligible":"recent";
}

/** 🧱 Returns allocated bytes only for a valid singly linked file observation. */
export function remoteExecutionObservedAllocationV1(info:Pick<BlobFacts,"blocks"|"nlink">):number|null{
 const bytes=(info.blocks??NaN)*512;
 return info.nlink===1&&Number.isSafeInteger(bytes)&&bytes>=0?bytes:null;
}

/** 🔎 Counts observed eligible blobs in one bounded read phase. An incomplete result carries only observed totals. */
export async function inspectRemoteExecutionBlobEligibilityV1(directory:string,reader:Reader,options:RemoteExecutionBlobEligibilityOptionsV1={},signal?:AbortSignal,clocks:Readonly<{wall():number;monotonic():number}>={wall:Date.now,monotonic:()=>performance.now()}):Promise<RemoteExecutionBlobEligibilityV1>{
 const maximumEntries=positive(options.maximumEntries,policy.maximumEntries);
 const deadline=clocks.monotonic()+positive(options.withinMilliseconds,policy.maximumMilliseconds);
 const protectedAfter=remoteExecutionBlobProtectionV1(clocks.wall());
 const observed={entries:0,shards:0,eligibleBlobs:0,logicalBytes:0,observedAllocatedBytes:0,observedAllocationCount:0};
 let status:EligibilityStatus="complete";
 const check=():void=>{
  if(signal?.aborted)throw new ScanStop("cancelled");
  if(clocks.monotonic()>=deadline)throw new ScanStop("deadline");
 };
 const read=async(handle:Dir)=>{
  check();
  if(observed.entries===maximumEntries)throw new ScanStop("entry-limit");
  const entry=await handle.read();
  check();
  if(entry!==null)observed.entries++;
  return entry;
 };
 const physical=async(path:string,root=false)=>{
  check();
  if(!pathFits(path))throw new ScanStop("unavailable");
  const facts=await lstat(path,{bigint:true}).catch(error=>{
   if(code(error)==="ENOENT")throw new ScanStop(root?"absent":"changed");
   throw error;
  });
  if(!facts.isDirectory())throw new ScanStop(root?"unavailable":"changed");
  return facts;
 };
 const scan=async(path:string,identity:DirectoryIdentity,body:(handle:Dir)=>Promise<void>):Promise<void>=>{
  check();
  const handle=await opendir(path,{bufferSize:policy.directoryBufferEntries});
  try{
   if(!same(identity,await physical(path)))throw new ScanStop("changed");
   await body(handle);
   if(!same(identity,await physical(path)))throw new ScanStop("changed");
  }finally{await handle.close();}
 };
 const visit=async(path:string,name:string,device:bigint):Promise<void>=>{
  check();
  if(!pathFits(path))throw new ScanStop("unavailable");
  const info=await lstat(path).catch(error=>{
   if(code(error)==="ENOENT")throw new ScanStop("changed");
   throw error;
  });
  check();
  if(info.isFile()&&(!Number.isSafeInteger(info.dev)||BigInt(info.dev)!==device))throw new ScanStop("changed");
  if(remoteExecutionBlobStateV1(name,info,protectedAfter)!=="eligible")return;
  const allocation=remoteExecutionObservedAllocationV1(info);
  const bytes=observed.logicalBytes+info.size,observedBytes=observed.observedAllocatedBytes+(allocation??0);
  if(info.size<0||!Number.isSafeInteger(bytes)||!Number.isSafeInteger(observedBytes))throw new ScanStop("counter-limit");
  observed.eligibleBlobs++;
  observed.logicalBytes=bytes;
  observed.observedAllocatedBytes=observedBytes;
  if(allocation!==null)observed.observedAllocationCount++;
 };
 try{
  check();
  if(!isAbsolute(directory)||!pathFits(directory))throw new ScanStop("unavailable");
  await reader.run(async()=>{
   const owner=await physical(directory,true);
   await scan(directory,owner,async(root)=>{
    for(let entry=await read(root);entry!==null;entry=await read(root)){
     if(!entry.isDirectory())continue;
     const shard=join(directory,entry.name),identity=await physical(shard);
     if(identity.dev!==owner.dev)throw new ScanStop("changed");
     await scan(shard,identity,async(child)=>{
      observed.shards++;
      for(let file=await read(child);file!==null;file=await read(child))await visit(join(shard,file.name),file.name,owner.dev);
     });
    }
   });
  });
  check();
 }catch(error){status=signal?.aborted?"cancelled":error instanceof ScanStop?error.status:code(error)==="ENOENT"?"changed":"unavailable";}
 return Object.freeze({version:1,status,...observed});
}
