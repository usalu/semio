import{mkdir,readFile,rename,rm,writeFile}from"node:fs/promises";
import{dirname,join}from"node:path";
import{bindCatalogV1,handleTextV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import{replaceOriginFileV1,storePathsV1}from"../../📒️journal/🟦️.ts";
import type{FleetReportV1}from"../../🩺️attest/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 🧩️ How a machine that differs from the fleet in a field that is not a shared file mends itself: the rule rows (field, the private exclude rules present or not, a refused code verdict or none, the remedy and whether this machine applies it itself), the cadence of the local tend and the heartbeat of the record.
 * @see ./🧬️schema/🔣️.json */
export const CONVERGE_POLICY_V1=schema.definitions.Policy.const;
/** 🗣️ The bilingual texts of the convergence notices and details. */
export const CONVERGE_TEXTS_V1=bindCatalogV1("replica-converge",schema.definitions.Messages.const);
export type ConvergePolicyV1=typeof CONVERGE_POLICY_V1;
export type ConvergeRemedyV1=ConvergePolicyV1["remedies"][number];
export type ConvergeStatusNameV1=ConvergePolicyV1["statuses"][number];
export type ConvergeItemV1=Readonly<{remedy:ConvergeRemedyV1;auto:boolean;fields:readonly string[];paths:readonly string[];healed:boolean;detail:string}>;
export type ConvergeRecordV1=Readonly<{version:1;origin:string;atMs:number;status:ConvergeStatusNameV1;items:readonly ConvergeItemV1[]}>;
export type ConvergePlanRowV1=Readonly<{remedy:ConvergeRemedyV1;auto:boolean;fields:readonly string[]}>;
export type ConvergeJudgementV1=Readonly<{fields:readonly string[];refused:Readonly<{code:string;reason:string}>|null}>;
export type ConvergeCleared=Readonly<{rules:readonly string[];kept:string}>;
export type ConvergeEventV1=Readonly<{event:"repaired";stage:"converge";reason:ConvergeRemedyV1|"converged";path:string;count:number;message:string}>;
export type ConvergePortsV1=Readonly<{
 origin:string;
 now:()=>number;
 clear:()=>Promise<ConvergeCleared|null>;
 publish:(record:ConvergeRecordV1)=>Promise<void>;
 say:(event:ConvergeEventV1)=>void;
}>;
export type ConvergeV1=Readonly<{tend(force?:boolean):Promise<void>;judge(judgement:ConvergeJudgementV1):Promise<ConvergeRecordV1>;record():ConvergeRecordV1|undefined}>;

const policy=CONVERGE_POLICY_V1,ORDER=policy.remedies as readonly string[];

/** 🧴 One message in both languages joined by ` / ` (the daemon assumes no language). */
export function convergeTextV1(key:string,values:Readonly<Record<string,string|number>>,languages:readonly string[]=["en","de"]):string{
 return languages.map(language=>handleTextV1(CONVERGE_TEXTS_V1,key,language,values)).join(" / ");
}

/** 🗺️ The remedy per differing field: every field is looked up in the rule rows (the rows that name `exclude` or `pending` apply only when private exclude rules are present or a refused code verdict exists), fields with the same remedy are one row, rows in the order of the remedies of the policy, fields in the order they were given.
 * @see ./🧪️tests/🟦️.ts */
export function convergePlanV1(input:Readonly<{fields:readonly string[];exclude:"present"|"absent";pending:"refused"|"none"}>,limits:ConvergePolicyV1=policy):readonly ConvergePlanRowV1[]{
 const rows=new Map<string,{auto:boolean;fields:string[]}>();
 for(const field of input.fields){
  const rule=limits.rules.find(row=>row.field===field&&("exclude"in row?row.exclude===input.exclude:true)&&("pending"in row?row.pending===input.pending:true));
  if(rule===undefined)continue;
  const row=rows.get(rule.remedy)??{auto:rule.auto,fields:[]};
  row.fields.push(field);rows.set(rule.remedy,row);
 }
 return Object.freeze([...rows].sort((left,right)=>ORDER.indexOf(left[0])-ORDER.indexOf(right[0])).map(([remedy,row])=>Object.freeze({remedy:remedy as ConvergeRemedyV1,auto:row.auto,fields:Object.freeze(row.fields)})));
}

/** 🚦️ The status name of a plan: `converged` without rows, `blocked` while a row needs another change than this machine can make, `healing` when a remedy was applied in this very round, else `waiting` for the remedies that run by themselves.
 * @see ./🧪️tests/🟦️.ts */
export function convergeStatusV1(rows:readonly ConvergePlanRowV1[],healed:boolean):ConvergeStatusNameV1{
 return rows.length===0?"converged":rows.some(row=>!row.auto)?"blocked":healed?"healing":"waiting";
}

/** 🔭️ What the fleet verdict says about one origin: the differing fields of a `diverged` row (none for every other verdict) and the code verdict the attester refused or is waiting on.
 * @see ./🧪️tests/🟦️.ts */
export function convergeJudgementOfV1(report:FleetReportV1,originId:string,pending:Readonly<{code:string;ok:false;reason:string}>|null):ConvergeJudgementV1{
 const row=report.rows.find(item=>item.originId===originId);
 return Object.freeze({fields:row?.verdict==="diverged"?row.differs:[],refused:pending===null?null:{code:pending.code,reason:pending.reason}});
}

const detailOf=(row:ConvergePlanRowV1,paths:readonly string[],refused:ConvergeJudgementV1["refused"]):string=>{
 const variables:Record<string,Readonly<Record<string,string>>>={"clear-exclude":{paths:paths.slice(0,3).join(", ")+(paths.length>3?` +${paths.length-3}`:"")},"guards-differ":{fields:row.fields.join(", ")},"code-refused":{digest:(refused?.code??"").slice(0,12),reason:(refused?.reason??"").slice(0,policy.maximumReasonCharacters)}};
 return convergeTextV1(`detail.${row.remedy}`,variables[row.remedy]??{});
};

/** 🪪️ The record of one judgement: the plan rows with the paths they name (the private rules for `clear-exclude`), the detail in both languages and whether the remedy was applied in this round.
 * @see ./🧪️tests/🟦️.ts */
export function convergeRecordV1(origin:string,atMs:number,judgement:ConvergeJudgementV1,cleared:ConvergeCleared|null):ConvergeRecordV1{
 const rows=convergePlanV1({fields:judgement.fields,exclude:cleared!==null?"present":"absent",pending:judgement.refused===null?"none":"refused"}),items=rows.map(row=>{
  const healed=row.remedy==="clear-exclude"&&cleared!==null,paths=healed?cleared.rules.slice(0,policy.maximumPaths):[];
  return Object.freeze({remedy:row.remedy,auto:row.auto,fields:row.fields,paths,healed,detail:detailOf(row,paths,judgement.refused)});
 });
 return Object.freeze({version:1,origin,atMs,status:convergeStatusV1(rows,items.some(item=>item.healed)),items:Object.freeze(items)});
}

const sameRecord=(left:ConvergeRecordV1|undefined,right:ConvergeRecordV1):boolean=>left!==undefined&&JSON.stringify({...left,atMs:0})===JSON.stringify({...right,atMs:0});

/** 🧩️ The convergence of one replica. `tend` runs every `tendMilliseconds` at most (or at once with `force`) and clears private exclude rules that appeared after the start; `judge` takes what the fleet verdict says about this machine (the differing fields and the refused code verdict of the attester) and states the plan. A record is published when it changed and every `heartbeatMilliseconds`; the daemon says one event when rules were cleared and one when the machine agrees again. Ports never throw into the loop.
 * @see ./🧪️tests/🟦️.ts */
export function createConvergeV1(ports:ConvergePortsV1,limits:ConvergePolicyV1=policy):ConvergeV1{
 let last:ConvergeRecordV1|undefined,lastPublishedAt=0,tendedAt=-Infinity,judgement:ConvergeJudgementV1={fields:[],refused:null},cleared:ConvergeCleared|null=null,busy:Promise<unknown>=Promise.resolve();
 const publish=async(next:ConvergeRecordV1):Promise<void>=>{
  const changed=!sameRecord(last,next),due=ports.now()-lastPublishedAt>=limits.heartbeatMilliseconds;
  if(!changed&&!due)return;
  const before=last;
  last=next;lastPublishedAt=ports.now();
  try{await ports.publish(next);}catch{lastPublishedAt=0;}
  if(next.status==="converged"&&before!==undefined&&before.status!=="converged")ports.say({event:"repaired",stage:"converge",reason:"converged",path:"",count:0,message:convergeTextV1("notice.converged",{})});
  const blocked=next.items.filter(item=>!item.auto);
  if(blocked.length>0&&!sameRecord(before,next))ports.say({event:"repaired",stage:"converge",reason:blocked[0]!.remedy,path:"",count:blocked.length,message:convergeTextV1("notice.blocked",{remedies:blocked.map(item=>item.remedy).join(", "),fields:blocked.flatMap(item=>item.fields).join(", ")})});
 };
 const clear=async():Promise<void>=>{
  let found:ConvergeCleared|null=null;
  try{found=await ports.clear();}catch{found=null;}
  if(found===null)return;
  cleared=found;
  ports.say({event:"repaired",stage:"converge",reason:"clear-exclude",path:found.kept,count:found.rules.length,message:convergeTextV1("notice.cleared",{count:found.rules.length,rules:found.rules.slice(0,3).join("; ")+(found.rules.length>3?` +${found.rules.length-3}`:""),kept:found.kept})});
 };
 const run=<T>(work:()=>Promise<T>):Promise<T>=>{const next=busy.then(work,work);busy=next.catch(()=>{});return next;};
 return Object.freeze({
  tend:(force=false)=>run(async()=>{
   const now=ports.now();
   if(!force&&now-tendedAt<limits.tendMilliseconds)return;
   tendedAt=now;
   await clear();
   if(cleared!==null)await publish(convergeRecordV1(ports.origin,now,{...judgement,fields:judgement.fields.includes("guards.infoExclude")?judgement.fields:["guards.infoExclude",...judgement.fields]},cleared));
  }),
  judge:judged=>run(async()=>{
   judgement=judged;
   const wants=convergePlanV1({fields:judged.fields,exclude:"present",pending:"none"}).some(row=>row.remedy==="clear-exclude");
   if(wants)await clear();
   const record=convergeRecordV1(ports.origin,ports.now(),judged,cleared);
   if(record.items.every(item=>!item.healed))cleared=null;
   await publish(record);
   return record;
  }),
  record:()=>last,
 });
}

/** 📮️ The state of an origin in the store (`origins/<origin>/converge.json`, tmp + fsync + rename) and, first, in `.cache/f/converge.json` of the worktree, so that the agent on the machine reads it while the store stalls. Never throws. */
export async function writeConvergeV1(storeRoot:string,worktree:string,record:ConvergeRecordV1,limits:ConvergePolicyV1=policy):Promise<void>{
 const text=JSON.stringify(record),local=join(worktree,".cache","f",limits.localName),temporary=`${local}.${process.pid}.tmp`;
 try{await mkdir(dirname(local),{recursive:true});await writeFile(temporary,text);await rename(temporary,local);}catch{await rm(temporary,{force:true}).catch(()=>{});}
 await replaceOriginFileV1(storeRoot,record.origin,limits.recordName,text);
}

/** 👀️ Reads the record of an origin; `undefined` when missing, torn or not of the closed shape. */
export async function readConvergeV1(storeRoot:string,originId:string,limits:ConvergePolicyV1=policy):Promise<ConvergeRecordV1|undefined>{
 try{
  const value=JSON.parse(await readFile(join(storePathsV1(storeRoot).origins,originId,limits.recordName),"utf8")) as ConvergeRecordV1;
  const names=limits.statuses as readonly string[];
  return typeof value==="object"&&value!==null&&value.version===1&&typeof value.origin==="string"&&Number.isSafeInteger(value.atMs)&&names.includes(value.status)&&Array.isArray(value.items)&&value.items.every(item=>ORDER.includes(item.remedy)&&Array.isArray(item.fields)&&Array.isArray(item.paths))?value:undefined;
 }catch{return undefined;}
}
