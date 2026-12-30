import {appendFileSync,renameSync,statSync} from "node:fs";
import {readFile} from "node:fs/promises";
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
/** 🔎️ The outcome and the arriving bytes of the last recorded collection quote, from the log or, right after a rotation, its predecessor; `undefined` without a readable row. Failed rows in a row answer the largest arriving bytes among them: a process that is leaving records a refusal for every late write, which must not hide what the cut collection was called for. */
export async function readLastCasGuardDiagnosticV1(root:string):Promise<Readonly<{status:string|null;incomingBytes:number}>|undefined>{
 const path=join(root,"v1","guard-collections.jsonl");
 for(const file of [path,path+".1"])try{
  const lines=(await readFile(file,"utf8")).trimEnd().split("\n");
  if(lines.at(-1)==="")continue;
  const row=JSON.parse(lines.at(-1)!) as Diagnostic;
  if(validateJsonSchemaSubset(schema,row).length)return undefined;
  let incomingBytes=row.incomingBytes;
  for(let at=lines.length-2;row.status==="failed"&&at>=0;at--){const before=JSON.parse(lines[at]!) as Diagnostic;if(before.status!=="failed")break;incomingBytes=Math.max(incomingBytes,before.incomingBytes);}
  return Object.freeze({status:row.status??null,incomingBytes});
 }catch{}
 return undefined;
}
/** 📓️ Records one best-effort collection quote without unbounded log growth. */
export function recordCasGuardDiagnosticV1(root:string,value:Diagnostic):void{try{
 const key=[value.status,value.trigger,value.action,value.automatic].join("|"),seen=quiet.get(root);
 if((value.status==="locked"||value.status==="idle")&&seen?.key===key&&value.atMs>=seen.atMs&&value.atMs-seen.atMs<CAS_GUARD_QUIET_MILLISECONDS_V1){seen.suppressed++;return;}
 const repeated=seen?.suppressed??0;quiet.set(root,{key,atMs:value.atMs,suppressed:0});
 value={...value,...repeated>0?{repeated}:{}};
const path=join(root,"v1","guard-collections.jsonl");try{if(statSync(path).size>=1048576)renameSync(path,path+".1");}catch{}appendFileSync(path,JSON.stringify(casGuardDiagnosticV1(value))+"\n");}catch{}}
