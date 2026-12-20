import {mkdir,rename,rm,writeFile} from "node:fs/promises";
import {readFileSync,statSync} from "node:fs";
import {dirname,join} from "node:path";
import {execFile} from "node:child_process";
import {compileJsonSchemaSubset,type CompiledJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import fleetSchema from "../../../📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json" with {type:"json"};
import {readNativeFleetV1} from "../../../📚️library/🏗️build/🚢️fleet-status/📥️readers/🦀️native/🟦️.ts";

/** ✂️ The live applied cut of a replica: the segment and byte it has applied of every origin. */
export type ReplicaCutV1=Readonly<Record<string,Readonly<{segment:number;bytes:number}>>>;

/** ✂️ The record of the live cut at `.cache/f/replica-cut.json` (schema `ReplicaCutRecord` of fleet-status). */
export type ReplicaCutRecordV1=Readonly<{version:1;origin:string;wallMs:number;cursors:ReplicaCutV1}>;

export type ReplicaCutPublisherV1=Readonly<{tick(cursors:ReplicaCutV1):Promise<boolean>;refusal():ReplicaCutRefusalV1|undefined}>;

export type ReplicaCutRefusalV1=Readonly<{code:"replica-cut-schema-behind";en:string;de:string}>;

/** 📌️ The policy of the live cut, bound into the code snapshot at promotion time (the Rust twin binds it with `include_str!` at compile time): never read from the schema while the replica runs, because a replica that is behind may not hold the schema revision yet. The test of this module proves it equals `ReplicaCutPolicy`.
 * @see ../../../📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json `ReplicaCutPolicy` */
export const REPLICA_CUT_POLICY_V1=Object.freeze({fileName:"replica-cut.json",freshMilliseconds:30000,heartbeatMilliseconds:2000,maximumBytes:65536,maximumOrigins:512});

/** 🚫️ The typed finding of a tree whose schema does not carry the bound cut, bound like the policy and equal to `ReplicaCutRefusal`.
 * @see ../../../📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json `ReplicaCutRefusal` */
export const REPLICA_CUT_REFUSAL_V1:ReplicaCutRefusalV1=Object.freeze({code:"replica-cut-schema-behind",en:"The fleet-status schema of this tree does not match the live cut bound into the code (a replica that is still catching up); no replica cut is published until it does, the replica keeps syncing",de:"Das Fleet-Status-Schema dieses Baums passt nicht zum im Code gebundenen Live-Schnitt (ein Replikat, das noch aufholt); bis dahin wird kein Replikat-Schnitt veröffentlicht, das Replikat synchronisiert weiter"});

export type ReplicaCutSchemaV1=Readonly<{definitions?:Readonly<Record<string,unknown>>}>;

const policy=REPLICA_CUT_POLICY_V1;
const validators=new WeakMap<object,CompiledJsonSchemaSubset>();

/** 🧭️ `undefined` when `schema` carries `ReplicaCutRecord` and a `ReplicaCutPolicy` equal to the bound one, else the typed refusal. Pure: never throws, whatever the schema holds. */
export function replicaCutRefusalV1(schema:ReplicaCutSchemaV1=fleetSchema as ReplicaCutSchemaV1):ReplicaCutRefusalV1|undefined{
 const held=(schema?.definitions?.ReplicaCutPolicy as {const?:unknown}|undefined)?.const;
 return schema?.definitions?.ReplicaCutRecord!==undefined&&held!==undefined&&JSON.stringify(held,Object.keys(policy).sort())===JSON.stringify(policy,Object.keys(policy).sort())?undefined:REPLICA_CUT_REFUSAL_V1;
}

/** 📍️ The record file below the worktree, named by the policy. */
export const replicaCutPathV1=(worktree:string):string=>join(worktree,".cache","f",policy.fileName);

/** 🛡️ Throws unless the record is of the closed shape of `ReplicaCutRecord`. */
export function requireReplicaCutV1(value:unknown,schema:ReplicaCutSchemaV1=fleetSchema as ReplicaCutSchemaV1):void{
 const refusal=replicaCutRefusalV1(schema);
 if(refusal!==undefined)throw Error(`${policy.fileName}: ${refusal.code}`);
 let validator=validators.get(schema);
 if(validator===undefined){validator=compileJsonSchemaSubset({$ref:"#/definitions/ReplicaCutRecord"},schema as never);validators.set(schema,validator);}
 const errors=validator.validate(value);
 if(errors.length)throw Error(`${policy.fileName}: ${errors[0]}`);
}

/** 🧭️ The cut a record serves at `now`: closed shape, no more than `maximumOrigins` origins and not older than `freshMilliseconds`; `undefined` otherwise, so a replica whose cut is unknown is never served.
 * @see ../../../📚️library/🏗️build/🚢️fleet-status/📥️readers/✂️replica-cut/🦀️.rs the Rust twin
 * @see ./🧪️cases.json the shared cases */
export function replicaCutServedV1(value:unknown,now:number):ReplicaCutV1|undefined{
 try{requireReplicaCutV1(value);}catch{return undefined;}
 const record=value as ReplicaCutRecordV1;
 return Math.abs(now-record.wallMs)>policy.freshMilliseconds||Object.keys(record.cursors).length>policy.maximumOrigins?undefined:record.cursors;
}

/** 📖️ Reads the record of a worktree in this process: `undefined` when it is missing, oversized, damaged or stale. */
export function readReplicaCutV1(worktree:string,now:number):ReplicaCutV1|undefined{
 try{
  const file=replicaCutPathV1(worktree);
  if(statSync(file).size>policy.maximumBytes)return undefined;
  return replicaCutServedV1(JSON.parse(readFileSync(file,"utf8")),now);
 }catch{return undefined;}
}

/** 🔌️ Reads through the bound native reader; an explicitly unsupported flag uses the same validated local reader. */
export async function readNativeReplicaCutV1(executable:string,worktree:string,now:number,signal:AbortSignal,clock:()=>number=()=>now):Promise<ReplicaCutV1|undefined>{
 signal.throwIfAborted();
 let held:ReplicaCutV1|undefined;
 const complete=await readNativeFleetV1<{type:"cut"}&Record<string,unknown>>({executable,store:worktree,nowMs:now,signal,section:"replica-cut"},message=>{if(message.type==="cut"&&held===undefined){const {type:_type,...record}=message;held=replicaCutServedV1(record,now);}});
 signal.throwIfAborted();
 if(complete)return held;
 const unsupported=await new Promise<boolean>(resolve=>execFile(executable,["--read-fleet","replica-cut",worktree,String(now)],{signal,timeout:2000,maxBuffer:1024,windowsHide:true},(error,stdout,stderr)=>resolve(error!==null&&error.code===1&&stdout===""&&stderr.trim()==="unknown flag: --read-fleet")));
 signal.throwIfAborted();
 return unsupported?readReplicaCutV1(worktree,clock()):undefined;
}

/** 💾️ Validates and replaces the record through tmp + rename; false when it is too large or cannot be written. Never throws. */
export async function writeReplicaCutV1(worktree:string,record:ReplicaCutRecordV1,schema:ReplicaCutSchemaV1=fleetSchema as ReplicaCutSchemaV1):Promise<boolean>{
 const file=replicaCutPathV1(worktree),temporary=`${file}.${process.pid}.tmp`;
 try{
  requireReplicaCutV1(record,schema);
  const text=JSON.stringify(record);
  if(Buffer.byteLength(text)>policy.maximumBytes)return false;
  await mkdir(dirname(file),{recursive:true});
  await writeFile(temporary,text);
  await rename(temporary,file);
  return true;
 }catch{await rm(temporary,{force:true}).catch(()=>{});return false;}
}

/** 📡️ Publishes the cut whenever a cursor moved and at least every `heartbeatMilliseconds`, so the stamp stays fresh while the replica idles. One write runs at a time.
 * @see ../../../📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json `ReplicaCutPolicy` */
export function createReplicaCutPublisherV1(ports:Readonly<{worktree:string;origin:string;now:()=>number;schema?:ReplicaCutSchemaV1}>):ReplicaCutPublisherV1{
 let published:string|undefined,at=-Infinity,running=false;
 return {
  refusal:()=>replicaCutRefusalV1(ports.schema),
  async tick(cursors){
   if(replicaCutRefusalV1(ports.schema)!==undefined)return false;
   const now=ports.now(),key=JSON.stringify(cursors);
   if(running||published===key&&now-at<policy.heartbeatMilliseconds)return false;
   running=true;
   try{
    const ok=await writeReplicaCutV1(ports.worktree,{version:1,origin:ports.origin,wallMs:now,cursors},ports.schema);
    if(ok){published=key;at=now;}
    return ok;
   }finally{running=false;}
  }
 };
}
