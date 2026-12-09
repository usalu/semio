import {appendFileSync,renameSync,statSync} from "node:fs";
import {join} from "node:path";
import schema from "./🔣️schema.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

type Diagnostic=Readonly<{atMs:number;trigger:string;action:string;role:string|null;incomingBytes:number;usedBytes:number|null;capBytes:number;proportionalCapBytes?:number|null;freeBytes:number|null;reserveBytes:number|null;targetBytes:number|null;automatic:boolean;status?:string|null;freedBytes?:number|null;evictedEntries?:number|null}>;
/** 🧾️ Copies the bounded collection quote and observed outcome. */
export function casGuardDiagnosticV1(value:Diagnostic){const row={version:1 as const,...value,proportionalCapBytes:value.proportionalCapBytes??null,status:value.status??null,freedBytes:value.freedBytes??null,evictedEntries:value.evictedEntries??null};if(validateJsonSchemaSubset(schema,row).length)throw refuseBuildV1("invalid","cas.invalid-cas-collection-diagnostic");return Object.freeze(row);}
/** 📓️ Records one best-effort collection quote without unbounded log growth. */
export function recordCasGuardDiagnosticV1(root:string,value:Diagnostic):void{try{const path=join(root,"v1","guard-collections.jsonl");try{if(statSync(path).size>=1048576)renameSync(path,path+".1");}catch{}appendFileSync(path,JSON.stringify(casGuardDiagnosticV1(value))+"\n");}catch{}}
