import {lstat,readFile} from "node:fs/promises";
import {join} from "node:path";
import {processIdentityForPidV1} from "../../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {pinCasV1,releaseCasPinsV1} from "../../../../../../🏗️build/🗄️cas/📌️pins/🟦️.ts";
import {CAS_POLICY_V1} from "../../../../../../🏗️build/🗄️cas/🧬️schema/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export type SpoolPinObservationV1=Readonly<{state:"unknown"|"partial"|"complete";digests:readonly string[]}>;
/** 🧮️ Keeps earlier pins until a complete spool observation replaces or releases them. */
export function planSpoolPinSnapshotV1(previous:readonly string[],observation:SpoolPinObservationV1):Readonly<{digests:readonly string[];release:boolean}>{
 if(!["unknown","partial","complete"].includes(observation.state)||[...previous,...observation.digests].some(value=>!/^[a-f0-9]{64}$/u.test(value)))throw Error("Valid spool pin observation required");
 const digests=[...new Set(observation.state==="complete"?observation.digests:[...previous,...observation.digests])].sort();
 return Object.freeze({digests:Object.freeze(digests),release:observation.state==="complete"&&digests.length===0});
}

type PinPorts=Readonly<{pin(digests:readonly string[]):Promise<void>;release():Promise<void>}>;
/** 📌️ Retains and renews a process-owned pending snapshot between admitted image turns; only a complete empty observation releases it. */
export function createSpoolPinLifetimeV1(input:Readonly<{root:string;holder:string;ports?:PinPorts;refreshMilliseconds?:number}>):Readonly<{observe(row:SpoolPinObservationV1):Promise<void>;refresh():Promise<void>;close():Promise<void>}>{
 const ports=input.ports??{pin:(digests:readonly string[])=>pinCasV1(input.root,CAS_POLICY_V1,input.holder,digests,CAS_POLICY_V1.leaseMaxMs,Date.now()),release:()=>releaseCasPinsV1(input.root,input.holder)},interval=input.refreshMilliseconds??Math.floor(CAS_POLICY_V1.leaseMaxMs/schema.$defs.Policy.const.refreshDivisor);
 if(!Number.isSafeInteger(interval)||interval<1)throw Error("Positive pin refresh interval required");
 let current:readonly string[]=[],pending:Promise<void>=Promise.resolve(),closed=false,closing=false;
 const queue=(work:()=>Promise<void>):Promise<void>=>{if(closed||closing)return Promise.reject(Error("Spool pin lifetime closed"));const next=pending.catch(()=>{}).then(work);pending=next;return next;};
 const refresh=()=>queue(async()=>{if(current.length)await ports.pin(current);});
 const timer=setInterval(()=>{void refresh().catch(()=>{});},interval);timer.unref?.();
 return Object.freeze({
  observe(row){const captured={state:row.state,digests:[...row.digests]};return queue(async()=>{const next=planSpoolPinSnapshotV1(current,captured);if(next.release)await ports.release();else if(next.digests.length)await ports.pin(next.digests);current=next.digests;});},
  refresh,
  async close(){if(closed)return;if(closing)throw Error("Spool pin lifetime is closing");closing=true;try{await pending;if(current.length)throw Error("Pending spool pins still require a live owner");closed=true;clearInterval(timer);}finally{closing=false;}}
 });
}

/** 🧭️ Refuses incomplete snapshots and indistinct or invalid handoff holders. */
export function spoolPinHandoffAdmissibleV1(previous:string,successor:string,observation:SpoolPinObservationV1):boolean{const holder=/^[A-Za-z0-9._-]{1,96}$/u;return holder.test(previous)&&holder.test(successor)&&previous!==successor&&observation.state==="complete"&&observation.digests.length>0&&observation.digests.length<=schema.$defs.Policy.const.maximumHandoffDigests&&observation.digests.every(value=>/^[a-f0-9]{64}$/u.test(value));}

/** 🤝️ Publishes a complete snapshot for a distinct live successor while the caller still owns the drainer claim. */
export async function publishSpoolPinHandoffV1(input:Readonly<{root:string;previousHolder:string;successorHolder:string;successor:Readonly<{pid:number;startMs:number}>;observation:SpoolPinObservationV1}>):Promise<boolean>{
 try{
  const policy=schema.$defs.Policy.const;
  if(!spoolPinHandoffAdmissibleV1(input.previousHolder,input.successorHolder,input.observation))return false;
  const digests=planSpoolPinSnapshotV1([],input.observation).digests,path=join(input.root,"v1","p",input.successorHolder+".json"),same=()=>{const actual=processIdentityForPidV1(input.successor.pid);return actual.pid===input.successor.pid&&actual.startMs===input.successor.startMs;};
  if(!same())return false;
  const previousPath=join(input.root,"v1","p",input.previousHolder+".json"),previousStat=await lstat(previousPath,{bigint:true});
  if(!previousStat.isFile()||previousStat.isSymbolicLink()||previousStat.nlink!==1n||previousStat.size>BigInt(policy.maximumHandoffBytes))return false;
  const previousBytes=await readFile(previousPath),previous=JSON.parse(previousBytes.toString()) as {version?:unknown;holder?:unknown;pid?:unknown;startMs?:unknown;expiresAtMs?:unknown;digests?:unknown},self=processIdentityForPidV1(process.pid);
  if(previous.version!==1||previous.holder!==input.previousHolder||previous.pid!==self.pid||previous.startMs!==self.startMs||typeof previous.expiresAtMs!=="number"||previous.expiresAtMs<=Date.now()||!Array.isArray(previous.digests))return false;
  const held=new Set(previous.digests);if(!digests.every(digest=>held.has(digest)))return false;
  try{await lstat(path);return false;}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")return false;}
  await pinCasV1(input.root,CAS_POLICY_V1,input.successorHolder,digests,CAS_POLICY_V1.leaseMaxMs,Date.now(),input.successor.pid);
  const before=await lstat(path,{bigint:true});if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1n||before.size>BigInt(policy.maximumHandoffBytes))return false;
  const record=JSON.parse(await readFile(path,"utf8")) as {version?:unknown;holder?:unknown;pid?:unknown;startMs?:unknown;expiresAtMs?:unknown;digests?:unknown};
  const after=await lstat(path,{bigint:true}),previousAfter=await lstat(previousPath,{bigint:true}),previousAgain=await readFile(previousPath);
  if(previousStat.dev!==previousAfter.dev||previousStat.ino!==previousAfter.ino||previousStat.size!==previousAfter.size||previousAfter.nlink!==1n||!previousBytes.equals(previousAgain)||previous.expiresAtMs<=Date.now())return false;
  return before.dev===after.dev&&before.ino===after.ino&&before.size===after.size&&after.nlink===1n&&record.version===1&&record.holder===input.successorHolder&&record.pid===input.successor.pid&&record.startMs===input.successor.startMs&&typeof record.expiresAtMs==="number"&&record.expiresAtMs>Date.now()&&Array.isArray(record.digests)&&record.digests.length===digests.length&&record.digests.every((value,index)=>value===digests[index])&&same();
 }catch{return false;}
}
