import {appendFileSync,renameSync,statSync} from "node:fs";
import {join} from "node:path";
import schema from "./🔣️schema.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

type Diagnostic=Readonly<{atMs:number;trigger:string;action:string;role:string|null;incomingBytes:number;usedBytes:number|null;capBytes:number;proportionalCapBytes?:number|null;freeBytes:number|null;reserveBytes:number|null;targetBytes:number|null;automatic:boolean;status?:string|null;freedBytes?:number|null;evictedEntries?:number|null;cause?:string|null;repeated?:number}>;
/** 🧾️ Copies the bounded collection quote and observed outcome. */
export function casGuardDiagnosticV1(value:Diagnostic){const row={version:1 as const,...value,proportionalCapBytes:value.proportionalCapBytes??null,status:value.status??null,freedBytes:value.freedBytes??null,evictedEntries:value.evictedEntries??null,...value.cause===undefined||value.cause===null?{}:{cause:value.cause.slice(0,500)},...value.repeated===undefined||value.repeated<=0?{}:{repeated:value.repeated}};if(validateJsonSchemaSubset(schema,row).length)throw refuseBuildV1("invalid","cas.invalid-cas-collection-diagnostic");return Object.freeze(row);}
const quiet=new Map<string,{key:string;atMs:number;suppressed:number}>();
/** 🔇️ How long an answer that changed nothing (`locked`, `idle`) is written only once: the guard asks at every write, so thousands of identical rows an hour said nothing; the next row of another answer, or of the same one after this time, carries the number it stood for in `repeated`. */
export const CAS_GUARD_QUIET_MILLISECONDS_V1=60000;
/** 📓️ Records one best-effort collection quote without unbounded log growth. */
export function recordCasGuardDiagnosticV1(root:string,value:Diagnostic):void{try{
 const key=[value.status,value.trigger,value.action,value.automatic].join("|"),seen=quiet.get(root);
 if((value.status==="locked"||value.status==="idle")&&seen?.key===key&&value.atMs>=seen.atMs&&value.atMs-seen.atMs<CAS_GUARD_QUIET_MILLISECONDS_V1){seen.suppressed++;return;}
 const repeated=seen?.suppressed??0;quiet.set(root,{key,atMs:value.atMs,suppressed:0});
 value={...value,...repeated>0?{repeated}:{}};
const path=join(root,"v1","guard-collections.jsonl");try{if(statSync(path).size>=1048576)renameSync(path,path+".1");}catch{}appendFileSync(path,JSON.stringify(casGuardDiagnosticV1(value))+"\n");}catch{}}
