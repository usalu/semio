import { refuseCachingV1 } from "../../../../../📖️texts/🟦️.ts";
/** 🚦️ Queues selected SDK reads of one native namespace below the shared reader limit instead of refusing them; the shared reader pool then never overflows across concurrent handoff checks. @see ../../🧬️schema/🔣️.json */
export interface SelectedSdkAdmissionV1{run<T>(signal:AbortSignal,task:()=>Promise<T>):Promise<T>}
export function createSelectedSdkAdmissionV1(limit:number):SelectedSdkAdmissionV1{
 if(!Number.isInteger(limit)||limit<1)throw refuseCachingV1("invalid","graph.positive-selected-sdk-admission-limit-required");
 let active=0;const waiting:Array<{grant:()=>void;drop:()=>void}>=[];
 const release=()=>{active--;const next=waiting.shift();if(next){active++;next.grant();}};
 return Object.freeze({async run<T>(signal:AbortSignal,task:()=>Promise<T>):Promise<T>{
  signal.throwIfAborted();
  if(active>=limit)await new Promise<void>((grant,refuse)=>{const entry={grant:()=>{signal.removeEventListener("abort",entry.drop);grant();},drop:()=>{const index=waiting.indexOf(entry);if(index>=0)waiting.splice(index,1);refuse(signal.reason);}};waiting.push(entry);signal.addEventListener("abort",entry.drop,{once:true});});
  else active++;
  try{return await task();}finally{release();}
 }});
}
const gates=new Map<string,{admission:SelectedSdkAdmissionV1}>();
/** 🧭️ One gate per native namespace directory for the whole process. */
export function selectedSdkAdmissionOfV1(directory:string,limit:number):SelectedSdkAdmissionV1{let gate=gates.get(directory);if(!gate){gate={admission:createSelectedSdkAdmissionV1(limit)};gates.set(directory,gate);}return gate.admission;}
