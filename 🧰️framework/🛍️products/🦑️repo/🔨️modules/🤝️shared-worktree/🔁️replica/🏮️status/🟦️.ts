import {mkdir,rename,rm,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import {compileJsonSchemaSubset,type CompiledJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import fleetSchema from "../../../📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json" with {type:"json"};
import {readBacklogFactsV1,type BacklogFactsV1} from "../🌊️backlog/🟦️.ts";
import {auditDirModesV1,type DirModesV1} from "../🔏️dir-modes/🟦️.ts";

/** 🏮️ The status record the daemon publishes at `.cache/f/replica-status.json` (schema `ReplicaStatusRecord` of fleet-status, `source` daemon): `repo doctor` and `repo fleet status` serve a fresh one without touching the store. */
export type ReplicaStatusRecordV1=Readonly<{version:1;source:"daemon";origin:string;wallMs:number;reason:"fresh";backlog:BacklogFactsV1;dirModes?:DirModesV1}>;

export type ReplicaStatusPortsV1=Readonly<{worktree:string;storeRoot:string;origin:string;now:()=>number;facts?:(storeRoot:string,now:number,signal?:AbortSignal)=>Promise<BacklogFactsV1>;heartbeatMilliseconds?:number;factsMilliseconds?:number;dirModes?:(worktree:string,signal?:AbortSignal)=>Promise<DirModesV1>;schema?:ReplicaStatusSchemaV1}>;

export type ReplicaStatusPublisherV1=Readonly<{note(state:string):void;tick(signal?:AbortSignal):Promise<boolean>;refusal():ReplicaStatusRefusalV1|undefined}>;

export type ReplicaStatusRefusalV1=Readonly<{code:"replica-status-schema-behind";en:string;de:string}>;

export type ReplicaStatusSchemaV1=Readonly<{definitions?:Readonly<Record<string,unknown>>}>;

/** 📌️ The part of `NativeBacklogReadPolicy` that the status record uses, bound into the code snapshot at promotion time: never read from the schema while the module loads, because a replica that is behind may hold new code next to an old schema file. The test of this module proves it equals the schema.
 * @see ../../../📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json `NativeBacklogReadPolicy` */
export const REPLICA_STATUS_POLICY_V1=Object.freeze({maximumStatusBytes:1048576,statusFreshMilliseconds:60000});

/** 🚫️ The typed finding of a tree whose schema does not carry the bound status, bound like the policy and equal to `ReplicaStatusRefusal`.
 * @see ../../../📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json `ReplicaStatusRefusal` */
export const REPLICA_STATUS_REFUSAL_V1:ReplicaStatusRefusalV1=Object.freeze({code:"replica-status-schema-behind",en:"The fleet-status schema of this tree does not match the replica status bound into the code (a replica that is still catching up); no status record is published until it does, the replica keeps syncing",de:"Das Fleet-Status-Schema dieses Baums passt nicht zum im Code gebundenen Replikat-Status (ein Replikat, das noch aufholt); bis dahin wird kein Status-Datensatz veröffentlicht, das Replikat synchronisiert weiter"});

const policy=REPLICA_STATUS_POLICY_V1;
const validators=new WeakMap<object,CompiledJsonSchemaSubset>();

/** 🧭️ `undefined` when `schema` carries `ReplicaStatusRecord` and a `NativeBacklogReadPolicy` that agrees with the bound status policy, else the typed refusal. Pure: never throws, whatever the schema holds. */
export function replicaStatusRefusalV1(schema:ReplicaStatusSchemaV1=fleetSchema as ReplicaStatusSchemaV1):ReplicaStatusRefusalV1|undefined{
 const held=(schema?.definitions?.NativeBacklogReadPolicy as {const?:Record<string,unknown>}|undefined)?.const;
 return schema?.definitions?.ReplicaStatusRecord!==undefined&&held!==undefined&&held!==null&&Object.entries(policy).every(([key,value])=>held[key]===value)?undefined:REPLICA_STATUS_REFUSAL_V1;
}

/** 📍️ The record file below the worktree. */
export const replicaStatusPathV1=(worktree:string):string=>join(worktree,".cache","f","replica-status.json");

/** 🛡️ Throws unless the record is of the closed shape of `ReplicaStatusRecord`. */
export function requireReplicaStatusV1(value:unknown,schema:ReplicaStatusSchemaV1=fleetSchema as ReplicaStatusSchemaV1):void{
 const refusal=replicaStatusRefusalV1(schema);
 if(refusal!==undefined)throw Error(`replica-status.json: ${refusal.code}`);
 let validator=validators.get(schema);
 if(validator===undefined){validator=compileJsonSchemaSubset({$ref:"#/definitions/ReplicaStatusRecord"},schema as never);validators.set(schema,validator);}
 const errors=validator.validate(value);
 if(errors.length)throw Error(`replica-status.json: ${errors[0]}`);
}

/** 💾️ Validates and replaces the record through tmp + rename; false when it is too large or cannot be written. Never throws. */
export async function writeReplicaStatusV1(worktree:string,record:ReplicaStatusRecordV1,schema:ReplicaStatusSchemaV1=fleetSchema as ReplicaStatusSchemaV1):Promise<boolean>{
 const file=replicaStatusPathV1(worktree),temporary=`${file}.${process.pid}.tmp`;
 try{
  requireReplicaStatusV1(record,schema);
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
  refusal:()=>replicaStatusRefusalV1(ports.schema),
  async tick(signal){
   const now=ports.now();
   if(replicaStatusRefusalV1(ports.schema)!==undefined)return false;
   if(running||signal?.aborted===true||published===state&&now-at<heartbeat)return false;
   running=true;
   try{
    if(facts===undefined||now-factsAt>=factsEvery){facts=await read(ports.storeRoot,now,signal);modes=await audit(ports.worktree,signal);factsAt=now;}
    const wallMs=ports.now(),ok=await writeReplicaStatusV1(ports.worktree,{version:1,source:"daemon",origin:ports.origin,wallMs,reason:"fresh",backlog:facts,...modes===undefined?{}:{dirModes:modes}},ports.schema);
    if(ok){published=state;at=wallMs;}
    return ok;
   }catch{return false;}finally{running=false;}
  }
 };
}
