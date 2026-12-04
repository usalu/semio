import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {casAdmitVerdictV1} from "../⚖️budget/🟦️.ts";

/** 🗂️ The three storage classes: pinned inputs and artifacts, resumable receipts, disposable scratch. */
export type CasStorageClassV1="pinned"|"receipt"|"scratch";
/** 🗂️ The declared class budgets (basis points of the cap in force, summing to 10000), the soft floor of the cap at which cold scratch goes first, the idle age that makes scratch cold and the eviction tiers (single source: the sibling schema document, definition `Classes`). */
export type CasStorageClassesV1=Readonly<{version:1;classes:readonly Readonly<{id:CasStorageClassV1;budgetBasisPoints:number}>[];softFloorBasisPoints:number;coldMilliseconds:number;tiers:readonly ("scratch-cold"|"scratch-warm"|"receipt"|"pinned")[]}>;
/** 🗂️ The default class policy of the schema. */
export const CAS_STORAGE_CLASSES_V1:CasStorageClassesV1=Object.freeze(JSON.parse(JSON.stringify(schema.definitions.Classes.const)) as CasStorageClassesV1);
/** 🗣️ The EN+DE texts of the classes. */
export const CAS_STORAGE_MESSAGES_V1=Object.freeze(schema.definitions.Messages.const);

/** 🗂️ One entry of the store: its class, bytes, last access, owner (alive or gone) and lease end (`null` is no lease). */
export type CasStorageEntryV1=Readonly<{id:string;cls:CasStorageClassV1;bytes:number;accessMs:number;owner:string;ownerAlive:boolean;leaseUntilMs:number|null}>;
/** 🗂️ Why an entry is reclaimed: its class is over its budget, the store is above the soft floor (cold scratch) or the caller needs bytes (eviction order). */
export type CasReclaimReasonV1="budget"|"soft-floor"|"need";
/** 🗂️ A reclamation plan in the order it is carried out, the bytes it frees and what stays missing of the need. */
export type CasClassPlanV1=Readonly<{picks:readonly Readonly<{id:string;reason:CasReclaimReasonV1;bytes:number}>[];freedBytes:number;shortfallBytes:number}>;
/** 🗂️ What a class holds: all bytes, the leased bytes that are never reclaimed, its budget and whether it is over it. */
export type CasClassUsageV1=Readonly<Record<CasStorageClassV1,Readonly<{bytes:number;leasedBytes:number;budgetBytes:number;over:boolean}>>>;

const leased=(entry:CasStorageEntryV1,nowMs:number):boolean=>entry.leaseUntilMs!==null&&entry.leaseUntilMs>nowMs;
/** 🔒️ Whether an entry may be reclaimed: never while leased; scratch once its lease is over, a receipt or pinned entry only when its owner is gone as well. */
export const casEntryReclaimableV1=(entry:CasStorageEntryV1,nowMs:number):boolean=>!leased(entry,nowMs)&&(entry.cls==="scratch"||!entry.ownerAlive);
/** 🧊️ The eviction tier of a reclaimable entry (index into the declared tiers). */
export function casEntryTierV1(entry:CasStorageEntryV1,nowMs:number,policy:Pick<CasStorageClassesV1,"coldMilliseconds">=CAS_STORAGE_CLASSES_V1):0|1|2|3{
 if(entry.cls==="scratch")return nowMs-entry.accessMs>=policy.coldMilliseconds?0:1;
 return entry.cls==="receipt"?2:3;
}

/** 📏️ Meters every class separately against its own budget (`capBytes` is the cap in force). */
export function casClassUsageV1(entries:readonly CasStorageEntryV1[],capBytes:number,nowMs:number,policy:Pick<CasStorageClassesV1,"classes">=CAS_STORAGE_CLASSES_V1):CasClassUsageV1{
 const out={} as Record<CasStorageClassV1,{bytes:number;leasedBytes:number;budgetBytes:number;over:boolean}>;
 for(const row of policy.classes)out[row.id]={bytes:0,leasedBytes:0,budgetBytes:Math.floor(capBytes*row.budgetBasisPoints/10000),over:false};
 for(const entry of entries){const row=out[entry.cls];row.bytes+=entry.bytes;if(leased(entry,nowMs))row.leasedBytes+=entry.bytes;}
 for(const row of Object.values(out))row.over=row.bytes>row.budgetBytes;
 return Object.freeze(out);
}

const order=(left:CasStorageEntryV1,right:CasStorageEntryV1):number=>left.accessMs-right.accessMs||(left.id<right.id?-1:left.id>right.id?1:0);

/** ♻️ Plans the reclamation of `needBytes`: first every class above its own budget gives back its reclaimable entries oldest first (scratch, receipt, pinned), then, while the store (with `externalBytes` outside the classes) is above the soft floor of the cap, cold scratch goes oldest first, then what is still needed is taken in the eviction order cold scratch, warm scratch, receipts, pinned entries, oldest first within a tier. A leased entry is never picked; an entry with a live owner is never picked unless it is scratch. Pure and deterministic; the independent Python oracle in the tests judges the same cases. */
export function casClassReclaimPlanV1(input:Readonly<{entries:readonly CasStorageEntryV1[];capBytes:number;externalBytes?:number;needBytes:number;nowMs:number}>,policy:CasStorageClassesV1=CAS_STORAGE_CLASSES_V1):CasClassPlanV1{
 const {entries,capBytes,nowMs}=input,taken=new Set<string>(),picks:{id:string;reason:CasReclaimReasonV1;bytes:number}[]=[],usage=casClassUsageV1(entries,capBytes,nowMs,policy);
 let freed=0;const take=(entry:CasStorageEntryV1,reason:CasReclaimReasonV1):void=>{taken.add(entry.id);picks.push({id:entry.id,reason,bytes:entry.bytes});freed+=entry.bytes;};
 const free=entries.filter(entry=>casEntryReclaimableV1(entry,nowMs)).sort(order);
 for(const cls of ["scratch","receipt","pinned"] as const){
  let held=usage[cls].bytes;
  for(const entry of free)if(held>usage[cls].budgetBytes&&entry.cls===cls){take(entry,"budget");held-=entry.bytes;}
 }
 const floor=Math.floor(capBytes*policy.softFloorBasisPoints/10000);let used=(input.externalBytes??0)+entries.reduce((sum,entry)=>sum+entry.bytes,0)-freed;
 for(const entry of free)if(!taken.has(entry.id)&&used>floor&&casEntryTierV1(entry,nowMs,policy)===0){take(entry,"soft-floor");used-=entry.bytes;}
 const rest=free.filter(entry=>!taken.has(entry.id)).sort((left,right)=>casEntryTierV1(left,nowMs,policy)-casEntryTierV1(right,nowMs,policy)||order(left,right));
 for(const entry of rest){if(input.needBytes-freed<=0)break;take(entry,"need");}
 return Object.freeze({picks:Object.freeze(picks),freedBytes:freed,shortfallBytes:Math.max(0,input.needBytes-freed)});
}

/** 🛫️ The verdict of a peak reservation: start at once, start after the plan reclaimed room, or wait. */
export type CasPeakVerdictV1=Readonly<{action:"start"|"reclaim"|"wait";reason:"fits"|"evicting"|"hard-floor"|"nothing-evictable";needBytes:number;peakBytes:number;plan:CasClassPlanV1}>;

/** 🛫️ Reserves the expected peak of a native link plus its Wasm output before the work starts: the peak (`nativeLinkBytes` + `wasmOutputBytes`) is judged with the admission rule of the store (`casAdmitVerdictV1`) against the free bytes and the cap after the live reservations of others (`reservedBytes`); a shortfall is covered by the reclamation plan of the classes (never a leased entry), else the work waits instead of failing half way. The caller books the peak as a scratch lease of the owner. */
export function casPeakReservationV1(input:Readonly<{nativeLinkBytes:number;wasmOutputBytes:number;reservedBytes:number;freeBytes:number;reserveBytes:number;capBytes:number;externalBytes?:number;entries:readonly CasStorageEntryV1[];nowMs:number}>,admission:Readonly<{hardFloorShare:number}>,policy:CasStorageClassesV1=CAS_STORAGE_CLASSES_V1):CasPeakVerdictV1{
 const peak=input.nativeLinkBytes+input.wasmOutputBytes,used=(input.externalBytes??0)+input.entries.reduce((sum,entry)=>sum+entry.bytes,0)+input.reservedBytes,facts={freeBytes:input.freeBytes-input.reservedBytes,reserveBytes:input.reserveBytes,usedBytes:used,capBytes:input.capBytes,incomingBytes:peak},
  empty=Object.freeze({picks:Object.freeze([]),freedBytes:0,shortfallBytes:0}),probe=casAdmitVerdictV1({...facts,evictableBytes:Infinity},admission);
 if(probe.reason==="fits")return Object.freeze({action:"start",reason:"fits",needBytes:0,peakBytes:peak,plan:empty});
 if(probe.action==="refuse")return Object.freeze({action:"wait",reason:probe.reason as "hard-floor",needBytes:probe.needBytes,peakBytes:peak,plan:empty});
 const plan=casClassReclaimPlanV1({entries:input.entries,capBytes:input.capBytes,externalBytes:(input.externalBytes??0)+input.reservedBytes,needBytes:probe.needBytes,nowMs:input.nowMs},policy),verdict=casAdmitVerdictV1({...facts,evictableBytes:plan.freedBytes},admission);
 return Object.freeze({action:verdict.action==="refuse"?"wait":"reclaim",reason:verdict.reason as "evicting",needBytes:verdict.needBytes,peakBytes:peak,plan});
}
