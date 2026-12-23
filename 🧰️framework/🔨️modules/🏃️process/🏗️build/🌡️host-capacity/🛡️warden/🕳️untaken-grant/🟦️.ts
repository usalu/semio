//! 🕳️ Releases a capacity grant its owner never took up, so a launcher that freezes between admission and its first child cannot hold memory until the ledger's stale bound.
//! The owner finds its grant gone at its next custody check and fails; the warden only frees the memory and names the process, it never ends it.
//! @see ./🧬️schema/🔣️.json

import {readdirSync,readFileSync,rmSync,statSync} from "node:fs";
import {dirname,join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import receipt from "../../🎫️gate/📜️receipt/🧬️schema/🔣️.json" with {type:"json"};
import {releaseHostLockV1,takeHostLockV1} from "../../🎫️gate/🟦️.ts";
import type {HostCapacityPolicyV1} from "../../📏️decision/🟦️.ts";

/** 🎚️ How long a grant stays silent before it counts as never taken up. */
export const UNTAKEN_GRANT_POLICY_V1=schema.definitions.Policy.const;

/** 🎫️ The fields of a grant row this judgement reads; a row of either writer, Rust or TypeScript. */
export type UntakenGrantRowV1=Readonly<{id:string;pid:number;operation:string;reservedMegabytes:number;observedMegabytes:number|null;revision?:number;attachments?:readonly unknown[];quiet?:boolean;retainReservation?:boolean;footprintUnknown?:boolean;holder?:string;nestedIn?:string;lentSinceMs?:number;foreign?:unknown;handover?:unknown;phase?:string}>;

/** 🔎️ What the process table and the file system say about the owner of one grant. */
export type UntakenGrantFactsV1=Readonly<{grant:UntakenGrantRowV1;silentMilliseconds:number;children:number;stopped:boolean;attached:boolean}>;

/** 🕳️ Whether the owner never took its grant up: still the row of the admission, silent past the bound, and nothing runs or is attached for it. A stopped owner cannot beat and is left alone. */
export function untakenHostGrantV1(facts:UntakenGrantFactsV1):boolean{
 const {grant}=facts;
 return grant.observedMegabytes===null&&(grant.revision??1)===1&&facts.silentMilliseconds>=UNTAKEN_GRANT_POLICY_V1.silentMilliseconds&&facts.children===0&&!facts.stopped&&!facts.attached&&(grant.attachments?.length??0)===0
  &&grant.quiet!==true&&grant.retainReservation!==true&&grant.footprintUnknown!==true&&!UNTAKEN_GRANT_POLICY_V1.exemptOperations.includes(grant.operation)
  &&[grant.holder,grant.nestedIn,grant.lentSinceMs,grant.foreign,grant.handover,grant.phase].every(value=>value===undefined);
}

type Row=Readonly<{pid:number;parent:number;stopped:boolean}>;

/** 👁️ Watches the grants beside one warden directory and releases, under the ledger lock, each one that stayed never taken up for the confirmation window as well, so a host that just slept frees nothing before its owners could beat again. */
export function createUntakenGrantWatchV1(options:Readonly<{directory:string;policy:HostCapacityPolicyV1;write:(line:string)=>void}>):Readonly<{tick:(rows:readonly Row[],nowMs:number)=>readonly string[]}>{
 const root=dirname(options.directory),folder=join(root,"grants"),since=new Map<string,number>();
 const judge=(name:string,rows:readonly Row[],nowMs:number):UntakenGrantRowV1|undefined=>{
  try{
   const path=join(folder,name),grant=JSON.parse(readFileSync(path,"utf8")) as UntakenGrantRowV1,owner=rows.find(row=>row.pid===grant.pid);
   if(name!==`${grant.id}.json`||owner===undefined)return undefined;
   const attached=statSync(join(folder,`${grant.id}.attached`),{throwIfNoEntry:false})!==undefined;
   return untakenHostGrantV1({grant,silentMilliseconds:nowMs-statSync(path).mtimeMs,children:rows.filter(row=>row.parent===grant.pid).length,stopped:owner.stopped,attached})?grant:undefined;
  }catch{return undefined;}
 };
 const release=(name:string,rows:readonly Row[],nowMs:number):UntakenGrantRowV1|undefined=>{
  if(!takeHostLockV1(root,nowMs,options.policy,process.pid))return undefined;
  try{
   const grant=judge(name,rows,nowMs);
   if(grant===undefined)return undefined;
   for(const suffix of[".json",...receipt.definitions.Sidecars.const])rmSync(join(folder,`${grant.id}${suffix}`),{force:true,recursive:true});
   return grant;
  }finally{releaseHostLockV1(root,process.pid);}
 };
 return{tick:(rows,nowMs)=>{
  let names:string[]=[];try{names=readdirSync(folder).filter(name=>name.endsWith(".json"));}catch{}
  const released:string[]=[],seen=new Set<string>();
  for(const name of names){
   if(judge(name,rows,nowMs)===undefined)continue;
   seen.add(name);
   const first=since.get(name)??nowMs;since.set(name,first);
   if(nowMs-first<UNTAKEN_GRANT_POLICY_V1.confirmMilliseconds)continue;
   const grant=release(name,rows,nowMs);if(grant===undefined)continue;
   released.push(grant.id);since.delete(name);
   for(const language of["en","de"] as const)options.write(schema.definitions.Messages.const[language].replace("{id}",grant.id).replace("{operation}",grant.operation).replace("{megabytes}",String(grant.reservedMegabytes)).replace("{pid}",String(grant.pid)).replace("{seconds}",String(Math.round(UNTAKEN_GRANT_POLICY_V1.silentMilliseconds/1000))));
  }
  for(const name of[...since.keys()])if(!seen.has(name))since.delete(name);
  return released;
 }};
}
