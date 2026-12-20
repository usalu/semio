import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import type {HostWardenDecisionV1,HostWardenGrantV1,HostWardenHostV1,HostWardenSubjectV1} from "../../🟦️.ts";
import {processIdentityVerdictV1} from "../../../../../🔖️identity/🟦️.ts";

const policy=schema.definitions.PressureCheckpointPolicy.const;
type CensusRow=Readonly<{pid:number;parent:number;start:string;elapsedSeconds:number;birthEpochMs?:number;residentKilobytes?:number}>;
export type PressureCheckpointInputV2=Readonly<{atMs:number;startedAtMs?:number;host:HostWardenHostV1;decision:Pick<HostWardenDecisionV1,"level"|"trigger"|"hold">;subjects:readonly HostWardenSubjectV1[];grants:readonly HostWardenGrantV1[];rows:readonly CensusRow[]}>;
type Census=Readonly<{row:CensusRow;birth:number;windows:boolean;start:string}>;
type Category={processes:number;missingResident:number;residentKilobytes:number|null;overflow:boolean};
const identifier=(s:string|undefined):string|null=>s!==undefined&&/^[A-Za-z0-9._-]{1,64}$/u.test(s)?s:null;
const category=():Category=>({processes:0,missingResident:0,residentKilobytes:0,overflow:false});
const censusBirth=(row:CensusRow,at:number):Census|undefined=>{
 if(Number.isSafeInteger(row.birthEpochMs)&&row.birthEpochMs!>0&&row.birthEpochMs!<=at){const birth=row.birthEpochMs!,date=new Date(birth);if(Number.isFinite(date.getTime()))return {row,birth,windows:true,start:date.toISOString()};}
 if(row.birthEpochMs!==undefined)return undefined;
 if(!row.start)return undefined;
 const birth=Date.parse(row.start);return Number.isFinite(birth)&&birth<=at?{row,birth,windows:false,start:row.start.slice(0,64)}:undefined;
};
const matchesGrant=(row:Census,grant:HostWardenGrantV1):boolean=>{
 if(!Number.isSafeInteger(grant.startMs)||grant.startMs!<=0)return false;
 const recorded=row.windows?grant.startMs!:Math.floor(grant.startMs!/1000)*1000,seen=row.windows?row.birth:Math.floor(row.birth/1000)*1000;
 return recorded>0&&seen>0&&processIdentityVerdictV1({pid:grant.pid,startMs:recorded},seen,0)==="same";
};
const matchesSubject=(row:Census,subject:HostWardenSubjectV1):boolean=>row.windows?(!subject.start||subject.start===row.start):!!subject.start&&subject.start===row.row.start;

/** A bounded same-census observation. No process command or ownership label is persisted. */
export function pressureCheckpointV2(input:PressureCheckpointInputV2,code:string){
 const counts=new Map<number,CensusRow[]>();
 const within=input.rows.length>0&&input.rows.length<=policy.maximumCensusRows;
 if(within)for(const row of input.rows)if(Number.isSafeInteger(row.pid)&&row.pid>0){const values=counts.get(row.pid)??[];values.push(row);counts.set(row.pid,values);}
 const observed=new Map<number,Census>();
 const censusAt=input.startedAtMs!==undefined&&input.startedAtMs>0&&input.startedAtMs<=input.atMs?input.startedAtMs:input.atMs;
 for(const [pid,rows] of counts)if(rows.length===1){const born=censusBirth(rows[0]!,censusAt);if(born)observed.set(pid,born);}
 const grants=[...input.grants].sort((a,b)=>b.reservedMegabytes-a.reservedMegabytes||a.pid-b.pid||(a.id<b.id?-1:a.id>b.id?1:0));
 const grantIds=new Map<string,number>();for(const grant of grants){const id=identifier(grant.id);if(id!==null)grantIds.set(id,(grantIds.get(id)??0)+1);}
 const identified=(grant:HostWardenGrantV1)=>{const id=identifier(grant.id);return id!==null&&grantIds.get(id)===1;};
 const selectedGrants=grants.slice(0,policy.maximumRows);
 const subjects=[...input.subjects].sort((a,b)=>b.megabytes-a.megabytes||a.pid-b.pid||(a.kind<b.kind?-1:a.kind>b.kind?1:0)).slice(0,policy.maximumRows);
 const matching=(pid:number)=>{const row=observed.get(pid);return row?grants.filter(grant=>grant.pid===pid&&identified(grant)&&matchesGrant(row,grant)):[];};
 const roots=new Map<number,"managed"|"unknown">();
 for(const grant of grants){const prior=roots.get(grant.pid),row=observed.get(grant.pid);roots.set(grant.pid,prior==="managed"||row&&identified(grant)&&matchesGrant(row,grant)?"managed":"unknown");}
 for(const subject of input.subjects){const row=observed.get(subject.pid);if(!roots.has(subject.pid))roots.set(subject.pid,row&&matchesSubject(row,subject)?"managed":"unknown");}
 const follow=(pid:number):{chain:{pid:number;depth:number}[];unverified:boolean;category:"managed"|"unmanaged"|"unknown"}=>{
  const chain:{pid:number;depth:number}[]=[],seen=new Set<number>();let current=pid,depth=0,managed=false,uncertain=false,blocked=false;
  for(;;){
   const row=observed.get(current);
   if(!row||seen.has(current)||depth>policy.maximumAncestorDepth)return {chain,unverified:true,category:managed?"managed":"unknown"};
   seen.add(current);chain.push({pid:current,depth});
   const root=roots.get(current);if(root==="managed"&&!blocked)managed=true;else if(root==="unknown"){uncertain=true;if(!managed)blocked=true;}
   const parent=row.row.parent;
   if(parent<=1)return {chain,unverified:uncertain,category:managed?"managed":uncertain?"unknown":"unmanaged"};
   const next=observed.get(parent);
   if(!next||(row.windows&&next.windows?next.birth>=row.birth:next.birth>row.birth))return {chain,unverified:true,category:managed?"managed":"unknown"};
   current=parent;depth++;
  }
 };
 const memory=within?{managed:category(),unmanaged:category(),unknown:category()}:null;
 if(memory)for(const [pid,rows] of counts){
  const selected=rows.length===1?follow(pid).category:"unknown",bucket=memory[selected];bucket.processes++;
  const rss=rows.length===1?rows[0]!.residentKilobytes:undefined;
  if(!Number.isSafeInteger(rss)||rss!<0)bucket.missingResident++;
  else if(!bucket.overflow){const total=(bucket.residentKilobytes??0)+rss!;if(!Number.isSafeInteger(total)){bucket.overflow=true;bucket.residentKilobytes=null;}else bucket.residentKilobytes=total;}
 }
 if(memory)for(const bucket of Object.values(memory))if(bucket.processes>0&&bucket.processes===bucket.missingResident)bucket.residentKilobytes=null;
 const outputGrants=()=>selectedGrants.map(grant=>{const row=observed.get(grant.pid);return {id:identifier(grant.id),parentId:identifier(grant.parentId),pid:grant.pid,startMs:grant.startMs??null,observedStart:row&&identified(grant)&&matchesGrant(row,grant)?row.start:null,reservedMegabytes:grant.reservedMegabytes};});
 const outputSubjects=()=>subjects.map(subject=>{
  const row=observed.get(subject.pid),valid=!!row&&matchesSubject(row,subject),walk=valid?follow(subject.pid):{chain:[],unverified:true};
  const all=walk.chain.flatMap(({pid,depth})=>matching(pid).map(grant=>({grant,depth})));
  const links=all.flatMap(({grant,depth})=>{const index=selectedGrants.indexOf(grant);return index<0?[]:[{grant:index,depth}];}).slice(0,policy.maximumLinks);
  return {pid:subject.pid,start:row&&valid?row.start:subject.start?.slice(0,64)||null,kind:subject.kind.slice(0,32),scope:subject.scope??"process",megabytes:subject.megabytes,residentMegabytes:subject.residentMegabytes??null,ownership:{links,omitted:all.length-links.length,unverified:walk.unverified}};
 });
 const result={version:2 as const,atMs:input.atMs,...input.startedAtMs!==undefined&&Number.isSafeInteger(input.startedAtMs)&&input.startedAtMs>0&&input.startedAtMs<=input.atMs?{startedAtMs:input.startedAtMs}:{},code,level:input.decision.level,trigger:input.decision.trigger,hold:input.decision.hold,host:input.host,memory,subjects:outputSubjects(),omittedSubjects:input.subjects.length-subjects.length,grants:outputGrants(),omittedGrants:input.grants.length-selectedGrants.length};
 while(Buffer.byteLength(JSON.stringify(result))>policy.maximumBytes&&(subjects.length||selectedGrants.length)){
  if(subjects.length>=selectedGrants.length){subjects.pop();result.omittedSubjects++;}else{selectedGrants.pop();result.omittedGrants++;}
  result.subjects=outputSubjects();result.grants=outputGrants();
 }
 if(Buffer.byteLength(JSON.stringify(result))>policy.maximumBytes)throw new Error("pressure checkpoint exceeds byte budget");
 return result;
}
