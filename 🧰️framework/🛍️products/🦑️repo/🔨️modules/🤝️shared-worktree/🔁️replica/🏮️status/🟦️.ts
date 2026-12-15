import {mkdir,rename,rm,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import {compileJsonSchemaSubset,type CompiledJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import fleetSchema from "../../../📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json" with {type:"json"};
import {readBacklogFactsV1,type BacklogFactsV1} from "../🌊️backlog/🟦️.ts";
import {auditDirModesV1,type DirModesV1} from "../🔏️dir-modes/🟦️.ts";

/** 🏮️ The status record the daemon publishes at `.cache/f/replica-status.json` (schema `ReplicaStatusRecord` of fleet-status, `source` daemon): `repo doctor` and `repo fleet status` serve a fresh one without touching the store. */
export type ReplicaStatusRecordV1=Readonly<{version:1;source:"daemon";origin:string;wallMs:number;reason:"fresh";backlog:BacklogFactsV1;dirModes?:DirModesV1}>;

export type ReplicaStatusPortsV1=Readonly<{worktree:string;storeRoot:string;origin:string;now:()=>number;facts?:(storeRoot:string,now:number,signal?:AbortSignal)=>Promise<BacklogFactsV1>;heartbeatMilliseconds?:number;factsMilliseconds?:number;dirModes?:(worktree:string,signal?:AbortSignal)=>Promise<DirModesV1>}>;

export type ReplicaStatusPublisherV1=Readonly<{note(state:string):void;tick(signal?:AbortSignal):Promise<boolean>}>;

const policy=fleetSchema.definitions.NativeBacklogReadPolicy.const;
let validator:CompiledJsonSchemaSubset|undefined;

/** 📍️ The record file below the worktree. */
export const replicaStatusPathV1=(worktree:string):string=>join(worktree,".cache","f","replica-status.json");

/** 🛡️ Throws unless the record is of the closed shape of `ReplicaStatusRecord`. */
export function requireReplicaStatusV1(value:unknown):void{
 validator??=compileJsonSchemaSubset({$ref:"#/definitions/ReplicaStatusRecord"},fleetSchema);
 const errors=validator.validate(value);
 if(errors.length)throw Error(`replica-status.json: ${errors[0]}`);
}

/** 💾️ Validates and replaces the record through tmp + rename; false when it is too large or cannot be written. Never throws. */
export async function writeReplicaStatusV1(worktree:string,record:ReplicaStatusRecordV1):Promise<boolean>{
 const file=replicaStatusPathV1(worktree),temporary=`${file}.${process.pid}.tmp`;
 try{
  requireReplicaStatusV1(record);
  const text=JSON.stringify(record,null,1);
  if(Buffer.byteLength(text)>policy.maximumStatusBytes)return false;
  await mkdir(dirname(file),{recursive:true});
  await writeFile(temporary,text);
  await rename(temporary,file);
  return true;
 }catch{await rm(temporary,{force:true}).catch(()=>{});return false;}
}

/** 📡️ Publishes on every change of the noted state and at least every `heartbeatMilliseconds` (default: a third of the freshness window). The backlog facts are read from the store at most every `factsMilliseconds` and reused in between; a failed read publishes nothing, so the record goes stale and the readers fall back to the store. One publication runs at a time. */
export function createReplicaStatusPublisherV1(ports:ReplicaStatusPortsV1):ReplicaStatusPublisherV1{
 const heartbeat=ports.heartbeatMilliseconds??Math.floor(policy.statusFreshMilliseconds/3),factsEvery=ports.factsMilliseconds??Math.floor(policy.statusFreshMilliseconds/4),read=ports.facts??readBacklogFactsV1,audit=ports.dirModes??auditDirModesV1;
 let state="",published:string|undefined,at=-Infinity,facts:BacklogFactsV1|undefined,modes:DirModesV1|undefined,factsAt=-Infinity,running=false;
 return {
  note(next){state=next;},
  async tick(signal){
   const now=ports.now();
   if(running||signal?.aborted===true||published===state&&now-at<heartbeat)return false;
   running=true;
   try{
    if(facts===undefined||now-factsAt>=factsEvery){facts=await read(ports.storeRoot,now,signal);modes=await audit(ports.worktree,signal);factsAt=now;}
    const wallMs=ports.now(),ok=await writeReplicaStatusV1(ports.worktree,{version:1,source:"daemon",origin:ports.origin,wallMs,reason:"fresh",backlog:facts,...modes===undefined?{}:{dirModes:modes}});
    if(ok){published=state;at=wallMs;}
    return ok;
   }catch{return false;}finally{running=false;}
  }
 };
}
