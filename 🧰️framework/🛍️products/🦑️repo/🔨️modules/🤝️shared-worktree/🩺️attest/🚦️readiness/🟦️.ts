import {readFile,readdir} from "node:fs/promises";
import {join} from "node:path";
import {compileJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import readySchema from "../../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json" with {type:"json"};

type ReadinessMessageV1=Readonly<{en:string;de:string}>;
type ReadinessReceiptV1=Readonly<{origin:string;state:string;ready:boolean;digest:string;stage:string|null;stageIndex:number;stageCount:number;attempts:number;exit:number|null;peakMegabytes:number|null;refusal:ReadinessMessageV1|null;reason:ReadinessMessageV1|null;tail:readonly string[];updatedMs:number}>;

/** 🚦️ Readiness evidence from a worker's latest valid receipt. Current readiness expires with the Ready sidecar's foreground freshness window. */
export type ReadinessRowV1=Readonly<{originId:string;kind:"worker"|"server";freshness:"fresh"|"stale"|"future"|"missing";currentReady:boolean|null;lastReport:ReadinessReceiptV1|null;ageSeconds:number|null}>;

/** 📌️ What the readiness report takes from the Ready sidecar schemas (`Policy` of the ready schema and of its process tree), bound into the code snapshot at promotion time and never read from them while the module loads (a replica that is behind may hold this code next to an old schema file); `../🧪️tests/🔒️bound-policies.test.ts` proves every value equals its schema.
 * @see ../../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json `Policy`
 * @see ../../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🌲️process-tree/🧬️schema/🔣️.json `Policy` */
export const READINESS_POLICY_V1=Object.freeze({statusName:"ready.json",foregroundFreshMilliseconds:600_000});

const policy=READINESS_POLICY_V1;
const freshnessMilliseconds=READINESS_POLICY_V1.foregroundFreshMilliseconds;

/** 📋️ Reads the origins in name order and reports only current evidence from valid, origin-bound receipts. The group server has no readiness sidecar. */
export async function readinessReportV1(storeRoot:string,now?:number):Promise<readonly ReadinessRowV1[]>{
 const base=join(storeRoot,"v1","origins");
 let names:string[];
 try{names=(await readdir(base,{withFileTypes:true})).filter(entry=>entry.isDirectory()).map(entry=>entry.name).sort();}catch{return[];}
 const schema=compileJsonSchemaSubset(readySchema.definitions.Status,readySchema);
 return Promise.all(names.map(async originId=>{
  const kind=originId.endsWith("-server")?"server":"worker";
  const empty:ReadinessRowV1={originId,kind,freshness:"missing",currentReady:null,lastReport:null,ageSeconds:null};
  if(kind==="server")return empty;
  let value:unknown;
  try{value=JSON.parse(await readFile(join(base,originId,policy.statusName),"utf8"));}catch{return empty;}
  if(schema.validate(value).length!==0)return empty;
  const lastReport=value as ReadinessReceiptV1;
  if(lastReport.origin!==originId)return empty;
  const age=(now??Date.now())-lastReport.updatedMs;
  const freshness=age<0?"future":age>freshnessMilliseconds?"stale":"fresh";
  const currentReady=freshness==="fresh"?lastReport.ready&&lastReport.state==="ready"&&lastReport.stage===null&&lastReport.refusal===null:null;
  return {originId,kind,freshness,currentReady,lastReport,ageSeconds:age<0?null:Math.round(age/1000)};
 }));
}
