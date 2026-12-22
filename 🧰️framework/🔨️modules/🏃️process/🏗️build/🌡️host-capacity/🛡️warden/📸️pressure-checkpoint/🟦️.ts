import {mkdir,rename,rm,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import {parsePosixProcessStartV1} from "../../../../🔖️identity/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import type {HostWardenDecisionV1,HostWardenGrantV1,HostWardenHostV1,HostWardenRowV1,HostWardenSubjectV1} from "../🟦️.ts";

const policy=schema.definitions.PressureCheckpointPolicy.const;
type Input=Readonly<{atMs:number;startedAtMs?:number;host:HostWardenHostV1;decision:Pick<HostWardenDecisionV1,"level"|"trigger"|"hold">;subjects:readonly HostWardenSubjectV1[];grants:readonly HostWardenGrantV1[]}>;

const checkpointHeader=(input:Input,code:string)=>({atMs:input.atMs,...input.startedAtMs!==undefined&&Number.isSafeInteger(input.startedAtMs)&&input.startedAtMs>0&&input.startedAtMs<=input.atMs?{startedAtMs:input.startedAtMs}:{},code,level:input.decision.level,trigger:input.decision.trigger,hold:input.decision.hold,host:input.host});

/** 📸️ Builds a bounded pressure observation without process commands or ownership labels. */
export function pressureCheckpointV1(input:Input,code:string){
 const subjects=[...input.subjects].sort((a,b)=>b.megabytes-a.megabytes||a.pid-b.pid).slice(0,policy.maximumRows).map(row=>({pid:row.pid,start:row.start?.slice(0,64)??null,kind:row.kind.slice(0,32),scope:row.scope??"process",megabytes:row.megabytes,residentMegabytes:row.residentMegabytes??null}));
 const grants=[...input.grants].sort((a,b)=>b.reservedMegabytes-a.reservedMegabytes||a.pid-b.pid).slice(0,policy.maximumRows).map(row=>({pid:row.pid,startMs:row.startMs??null,reservedMegabytes:row.reservedMegabytes}));
 const result={version:1 as const,...checkpointHeader(input,code),subjects,omittedSubjects:input.subjects.length-subjects.length,grants,omittedGrants:input.grants.length-grants.length};
 while(Buffer.byteLength(JSON.stringify(result))>policy.maximumBytes&&(subjects.length>0||grants.length>0)){if(subjects.length>=grants.length){subjects.pop();result.omittedSubjects++;}else{grants.pop();result.omittedGrants++;}}
 if(Buffer.byteLength(JSON.stringify(result))>policy.maximumBytes)throw new Error("pressure checkpoint exceeds byte budget");
 return result;
}

type Row=Pick<HostWardenRowV1,"pid"|"parent"|"start"|"elapsedSeconds"|"birthEpochMs"|"residentKilobytes">;
type InputV2=Input&Readonly<{rows:readonly Row[]}>;
type Birth=Readonly<{at:number;stamp:string;exact:boolean}>;
type Sample=Readonly<{row:Row;birth:Birth|null}>;
type MemoryCategory={processes:number;missingResident:number;residentKilobytes:number|null;overflow:boolean};
type MemoryKind="managed"|"unmanaged"|"unknown";

function birthOf(row:Row,input:InputV2):Birth|null{
 const {atMs:at,startedAtMs:started}=input;
 if(row.birthEpochMs!==undefined){
  const born=row.birthEpochMs;
  return Number.isSafeInteger(born)&&born>0&&born<=at&&born<=8.64e15?{at:born,stamp:new Date(born).toISOString(),exact:true}:null;
 }
 const wall=parsePosixProcessStartV1(row.start);
 if(wall===null)return null;
 const day=86400000,offsets=new Set([wall-day,wall,wall+day].map(time=>new Date(time).getTimezoneOffset()));
 const candidates=[...offsets].map(offset=>wall+offset*60000)
  .filter(born=>born>0&&born<=at&&born-new Date(born).getTimezoneOffset()*60000===wall);
 const possible=candidates.length<=1?candidates:started!==undefined&&started>0&&started<=at&&Number.isSafeInteger(row.elapsedSeconds)&&row.elapsedSeconds>=0
  ?candidates.filter(born=>born+row.elapsedSeconds*1000<=at&&born+row.elapsedSeconds*1000+1998>=started):[];
 return possible.length===1?{at:possible[0]!,stamp:row.start,exact:false}:null;
}

function censusOf(input:InputV2):Map<number,Sample|null>{
 const rows=new Map<number,Sample|null>();
 if(input.rows.length>policy.maximumCensusRows)return rows;
 for(const row of input.rows){
  if(Number.isSafeInteger(row.pid)&&row.pid>0)rows.set(row.pid,rows.has(row.pid)?null:{row,birth:birthOf(row,input)});
 }
 return rows;
}

function ancestryOf(rows:ReadonlyMap<number,Sample|null>,pid:number,terminal:(sample:Sample)=>boolean){
 const path:Sample[]=[],seen=new Set<number>();
 let current=rows.get(pid);
 while(current?.birth&&path.length<=policy.maximumAncestorDepth&&!seen.has(current.row.pid)){
  path.push(current);seen.add(current.row.pid);
  if(current.row.parent===0||terminal(current))return {path,unverified:false};
  const parent=rows.get(current.row.parent);
  if(!parent?.birth||parent.birth.exact!==current.birth.exact||parent.birth.at>current.birth.at||current.birth.exact&&parent.birth.at===current.birth.at)break;
  current=parent;
 }
 return {path,unverified:true};
}

function isSubjectBirth(subject:HostWardenSubjectV1,sample:Sample|null|undefined):boolean{
 const birth=sample?.birth;
 return Boolean(birth&&(birth.exact?(subject.start==null||subject.start===""||subject.start===birth.stamp):subject.start===birth.stamp));
}

function matchingGrant(birth:Birth|null|undefined,grant:HostWardenGrantV1,at:number):boolean{
 const start=grant.startMs;
 return birth!=null&&start!==undefined&&Number.isSafeInteger(start)&&start>0&&start<=at&&
  (birth.exact?start===birth.at:Math.floor(start/1000)===birth.at/1000);
}

function memoryOf(rows:ReadonlyMap<number,Sample|null>,roots:ReadonlyMap<number,boolean>){
 if(!rows.size)return null;
 const category=():MemoryCategory=>({processes:0,missingResident:0,residentKilobytes:0,overflow:false});
 const result={managed:category(),unmanaged:category(),unknown:category()};
 for(const [pid,sample] of rows){
  const {path,unverified}=ancestryOf(rows,pid,row=>roots.has(row.row.pid));
  const root=path.at(-1),managed=root===undefined?undefined:roots.get(root.row.pid);
  const kind:MemoryKind=unverified||managed===false?"unknown":managed===true?"managed":"unmanaged";
  const total=result[kind],value=sample?.row.residentKilobytes;
  total.processes++;
  if(value===undefined||!Number.isSafeInteger(value)||value<0)total.missingResident++;
  else if(total.residentKilobytes!==null){
   const sum=total.residentKilobytes+value;
   if(Number.isSafeInteger(sum))total.residentKilobytes=sum;
   else{total.residentKilobytes=null;total.overflow=true;}
  }
 }
 for(const total of Object.values(result))if(total.processes>0&&total.processes===total.missingResident)total.residentKilobytes=null;
 return result;
}

const checkpointId=(id:string|undefined)=>id!==undefined&&/^[A-Za-z0-9._-]{1,64}$/u.test(id)?id:null;

/** 📷️ Records verifiable, bounded ownership and resident memory from the pressure census. */
export function pressureCheckpointV2(input:InputV2,code:string){
 const rows=censusOf(input),roots=new Map<number,boolean>(),matches=new Map<number,number[]>();
 const allGrants=[...input.grants].sort((a,b)=>b.reservedMegabytes-a.reservedMegabytes||a.pid-b.pid||a.id.localeCompare(b.id,"en")||(a.startMs??0)-(b.startMs??0)||(a.parentId??"").localeCompare(b.parentId??"","en"));
 const grantRows=allGrants.map((grant,index)=>{
  const birth=rows.get(grant.pid)?.birth,matched=matchingGrant(birth,grant,input.atMs);
  roots.set(grant.pid,matched||roots.get(grant.pid)===true);
  if(matched){
   const indices=matches.get(grant.pid)??[];indices.push(index);matches.set(grant.pid,indices);
  }
  return {id:checkpointId(grant.id),parentId:checkpointId(grant.parentId),pid:grant.pid,startMs:grant.startMs??null,observedStart:matched?birth!.stamp:null,reservedMegabytes:grant.reservedMegabytes};
 });
 const allSubjects=[...input.subjects].sort((a,b)=>b.megabytes-a.megabytes||a.pid-b.pid||a.id.localeCompare(b.id,"en"));
 for(const subject of allSubjects)if(!roots.has(subject.pid))roots.set(subject.pid,isSubjectBirth(subject,rows.get(subject.pid)));
 const associations=allSubjects.slice(0,policy.maximumRows).map(subject=>{
  const sample=rows.get(subject.pid),direct=isSubjectBirth(subject,sample);
  const {path,unverified}=direct?ancestryOf(rows,subject.pid,row=>!row.birth!.exact&&row.row.parent===1):{path:[],unverified:true};
  const byDepth=path.map(({row},depth)=>({depth,grants:matches.get(row.pid)??[]}));
  const associations=byDepth.reduce((count,row)=>count+row.grants.length,0);
  const start=(sample?.birth?.exact&&direct?sample.birth.stamp:subject.start)?.slice(0,64)||null;
  return {subject,start,byDepth,unverified,associations};
 });
 const grants=grantRows.slice(0,policy.maximumRows);
 const subjectRows=()=>associations.map(({subject,start,byDepth,unverified,associations:total})=>{
  const links:{grant:number;depth:number}[]=[];
  for(const {depth,grants:indices} of byDepth)for(const grant of indices){
   if(grant>=grants.length||links.length>=policy.maximumLinks)break;
   links.push({grant,depth});
  }
  return {pid:subject.pid,start,kind:subject.kind.slice(0,32),scope:subject.scope??"process",megabytes:subject.megabytes,residentMegabytes:subject.residentMegabytes??null,ownership:{links,omitted:total-links.length,unverified}};
 });
 const subjects=subjectRows(),result={...checkpointHeader(input,code),version:2 as const,memory:memoryOf(rows,roots),subjects,omittedSubjects:allSubjects.length-subjects.length,grants,omittedGrants:allGrants.length-grants.length};
 while(Buffer.byteLength(JSON.stringify(result))>policy.maximumBytes&&(subjects.length>0||grants.length>0)){
  if(subjects.length>=grants.length){subjects.pop();associations.pop();result.omittedSubjects++;}
  else{grants.pop();subjects.splice(0,subjects.length,...subjectRows());result.omittedGrants++;}
 }
 if(Buffer.byteLength(JSON.stringify(result))>policy.maximumBytes)throw new Error("pressure checkpoint exceeds byte budget");
 return result;
}

/** 🗂️ Publishes bounded transition and active-pressure observations without accumulating waiters. */
export function createPressureCheckpointsV1(directory:string,code:string,publish=atomicPressureCheckpointV1):(input:Input)=>Promise<void>{
 return checkpointSchedule(directory,input=>pressureCheckpointV1(input,code),publish);
}

/** 📁️ Publishes the current pressure checkpoint format using the bounded scheduler. */
export function createPressureCheckpointsV2(directory:string,code:string,publish=atomicPressureCheckpointV1):(input:InputV2)=>Promise<void>{
 return checkpointSchedule<InputV2>(directory,input=>pressureCheckpointV2(input,code),publish);
}

function checkpointSchedule<T extends Input>(directory:string,record:(input:T)=>unknown,publish:(path:string,text:string)=>Promise<void>):(input:T)=>Promise<void>{
 type Level=Input["decision"]["level"];
 type Entry={level:Level;signature:string;file:string;text:string;resolve:()=>void;reject:(error:unknown)=>void};
 const queued=new Map<Level,Entry>(),scheduled=new Map<Level,string>(),retry=new Set<Level>();
 let active=false,observed:string|undefined;
 const pump=()=>{
  if(active||queued.size===0)return;
  const entry=queued.values().next().value as Entry;queued.delete(entry.level);active=true;
  void Promise.resolve().then(()=>publish(entry.file,entry.text)).then(()=>entry.resolve(),error=>{
   if(scheduled.get(entry.level)===entry.signature){scheduled.delete(entry.level);retry.add(entry.level);}
   entry.reject(error);
  }).finally(()=>{active=false;pump();});
 };
 return input=>{
  const {level,trigger,hold}=input.decision,signature=JSON.stringify([level,trigger,hold]),bucket=Math.floor(input.atMs/policy.bucketMilliseconds),stamp=JSON.stringify([bucket,signature]);
  const changed=observed!==undefined&&observed!==signature;
  if(!(changed||retry.has(level)||(level!=="calm"&&(observed===undefined||scheduled.get(level)!==stamp)))){observed=signature;return Promise.resolve();}
  let text:string;try{text=JSON.stringify(record(input));}catch(error){return Promise.reject(error);}
  observed=signature;retry.delete(level);scheduled.set(level,stamp);
  const file=join(directory,policy.prefix+"-"+(bucket%policy.buckets)+"-"+level+".json"),existing=queued.get(level);
  if(existing){existing.signature=stamp;existing.file=file;existing.text=text;queued.delete(level);queued.set(level,existing);return Promise.resolve();}
  let resolve!:()=>void,reject!:(error:unknown)=>void;const result=new Promise<void>((ok,fail)=>{resolve=ok;reject=fail;});
  queued.set(level,{level,signature:stamp,file,text,resolve,reject});pump();return result;
 };
}

async function atomicPressureCheckpointV1(file:string,text:string):Promise<void>{
 const temporary=file+"."+process.pid+".tmp";
 try{await mkdir(dirname(file),{recursive:true});await writeFile(temporary,text);await rename(temporary,file);}catch(error){await rm(temporary,{force:true}).catch(()=>{});throw error;}
}
