import {mkdir,rename,rm,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import type {HostWardenDecisionV1,HostWardenGrantV1,HostWardenHostV1,HostWardenSubjectV1} from "../🟦️.ts";
import {pressureCheckpointV2,type PressureCheckpointInputV2} from "./🆕️v2/🟦️.ts";
export {pressureCheckpointV2} from "./🆕️v2/🟦️.ts";

const policy=schema.definitions.PressureCheckpointPolicy.const;
type Input=Readonly<{atMs:number;startedAtMs?:number;host:HostWardenHostV1;decision:Pick<HostWardenDecisionV1,"level"|"trigger"|"hold">;subjects:readonly HostWardenSubjectV1[];grants:readonly HostWardenGrantV1[]}>;

/** 📸️ Builds a bounded pressure observation without process commands or ownership labels. */
export function pressureCheckpointV1(input:Input,code:string){
 const subjects=[...input.subjects].sort((a,b)=>b.megabytes-a.megabytes||a.pid-b.pid).slice(0,policy.maximumRows).map(row=>({pid:row.pid,start:row.start?.slice(0,64)??null,kind:row.kind.slice(0,32),scope:row.scope??"process",megabytes:row.megabytes,residentMegabytes:row.residentMegabytes??null}));
 const grants=[...input.grants].sort((a,b)=>b.reservedMegabytes-a.reservedMegabytes||a.pid-b.pid).slice(0,policy.maximumRows).map(row=>({pid:row.pid,startMs:row.startMs??null,reservedMegabytes:row.reservedMegabytes}));
 const result={version:1 as const,atMs:input.atMs,...input.startedAtMs!==undefined&&Number.isSafeInteger(input.startedAtMs)&&input.startedAtMs>0&&input.startedAtMs<=input.atMs?{startedAtMs:input.startedAtMs}:{},code,level:input.decision.level,trigger:input.decision.trigger,hold:input.decision.hold,host:input.host,subjects,omittedSubjects:input.subjects.length-subjects.length,grants,omittedGrants:input.grants.length-grants.length};
 while(Buffer.byteLength(JSON.stringify(result))>policy.maximumBytes&&(subjects.length>0||grants.length>0)){if(subjects.length>=grants.length){subjects.pop();result.omittedSubjects++;}else{grants.pop();result.omittedGrants++;}}
 if(Buffer.byteLength(JSON.stringify(result))>policy.maximumBytes)throw new Error("pressure checkpoint exceeds byte budget");
 return result;
}

/** 🗂️ Publishes bounded transition and active-pressure observations without accumulating waiters. */
export function createPressureCheckpointsV1(directory:string,code:string,publish:(path:string,text:string)=>Promise<void>=atomicPressureCheckpointV1):(input:Input)=>Promise<void>{
 return createPressureCheckpointsV1With(directory,code,pressureCheckpointV1,publish);
}

/** 📸️ Publishes same-census V2 checkpoints with the existing bounded scheduling and atomic writer. */
export function createPressureCheckpointsV2(directory:string,code:string,publish:(path:string,text:string)=>Promise<void>=atomicPressureCheckpointV1):(input:PressureCheckpointInputV2)=>Promise<void>{
 return createPressureCheckpointsV1With(directory,code,pressureCheckpointV2,publish);
}

function createPressureCheckpointsV1With<T extends Input>(directory:string,code:string,build:(input:T,code:string)=>unknown,publish:(path:string,text:string)=>Promise<void>):(input:T)=>Promise<void>{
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
  let text:string;try{text=JSON.stringify(build(input,code));}catch(error){return Promise.reject(error);}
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
