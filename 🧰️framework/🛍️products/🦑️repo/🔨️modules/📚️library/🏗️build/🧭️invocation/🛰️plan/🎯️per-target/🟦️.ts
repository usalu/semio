import {randomBytes} from "node:crypto";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🎯️ The declared numbers of the plans per target: from how many targets a command is split and how many of its plans are asked at once (the in-flight limit of the graph service). See `./🧬️schema/🔣️.json`. */
export const PER_TARGET_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});

/** 🌐️ A text of the plans per target in English and German in one line. */
export function perTargetTextV1(key:keyof typeof schema.definitions.Texts.const.en,fields:Readonly<Record<string,string|number>>={}):string{
 const fill=(language:"en"|"de"):string=>schema.definitions.Texts.const[language][key].replace(/\{(\w+)\}/gu,(_all,name:string)=>String(fields[name]??""));
 return `${fill("en")} / ${fill("de")}`;
}

/** 🧾️ One task of a plan reply as far as the merge looks at it. */
export type PlanTaskRowV1=Readonly<{id:string;dependsOn:readonly string[];stale:boolean;key?:string|null}>&Readonly<Record<string,unknown>>;

/** 📨️ One answered plan as far as the merge looks at it; the rest of the result is carried along unchanged. */
export type PlanAnswerV1=Readonly<{reply:Readonly<{slice?:Readonly<{hash:string;size:number}>;revision:string;manifest?:string;pin?:Readonly<{version:1;revision:string;holder:string;expiresMs:number}>;cacheHits:number}&Record<string,unknown>>;welcome:Readonly<{service:Readonly<{pid:number;instance?:string}>}>;plan:Readonly<{tasks:readonly PlanTaskRowV1[]}>}>&Readonly<Record<string,unknown>>;

/** ✂️ The targets a command is split into, or undefined when it is asked as one plan: fewer targets than the policy names, more than it allows, or a roster request (`*:*`). A target is asked once. */
export function splitTargetsV1(targets:readonly string[]):readonly string[]|undefined{
 const unique=[...new Set(targets)];
 return unique.length<PER_TARGET_POLICY_V1.minimumTargets||unique.length>PER_TARGET_POLICY_V1.maximumTargets||unique.includes("*:*")?undefined:unique;
}

/** 🧮️ The merge of the answers of single-target plans: `{merged}` equals what the combined plan answers, `{disagree}` names the first thing the answers disagree about (then nothing is merged). The tasks come in sorted target order (the order the service walks a combined request), every task once, the dependency order of each answer kept; the pin that expires first is kept. */
export function mergeTargetPlansV1<R extends PlanAnswerV1>(targets:readonly string[],answers:readonly R[]):Readonly<{merged:R}>|Readonly<{disagree:string}>{
 if(answers.length===0||answers.length!==targets.length)return{disagree:"count"};
 const first=answers[0]!,slice=first.reply.slice?.hash;
 const ids=new Map<string,string>(),byTarget=new Map<string,R>(targets.map((target,at)=>[target,answers[at]!]));
 let pin=first.reply.pin;
 for(const answer of answers){
  const reply=answer.reply;
  if(reply.slice?.hash!==slice)return{disagree:"slice"};
  if(reply.revision!==first.reply.revision)return{disagree:"revision"};
  if(reply.manifest!==first.reply.manifest)return{disagree:"manifest"};
  if(answer.welcome.service.pid!==first.welcome.service.pid||answer.welcome.service.instance!==first.welcome.service.instance)return{disagree:"service"};
  if((reply.pin===undefined)!==(pin===undefined))return{disagree:"pin"};
  if(reply.pin!==undefined&&pin!==undefined){
   if(reply.pin.revision!==pin.revision||reply.pin.holder!==pin.holder)return{disagree:"pin"};
   if(reply.pin.expiresMs<pin.expiresMs)pin=reply.pin;
  }
 }
 const tasks:PlanTaskRowV1[]=[];
 for(const target of [...targets].sort()){
  for(const task of byTarget.get(target)!.plan.tasks){
   const text=JSON.stringify(task),have=ids.get(task.id);
   if(have===undefined){ids.set(task.id,text);tasks.push(task);}
   else if(have!==text)return{disagree:"task "+task.id};
  }
 }
 const reply={...first.reply,plan:{tasks},cacheHits:Math.max(...answers.map(answer=>answer.reply.cacheHits)),...pin===undefined?{}:{pin}};
 return{merged:{...first,reply,plan:{tasks}} as unknown as R};
}

/** 🔖️ A fresh token for the plans of one command: 16 URL-safe characters, as the plan request declares. */
export const newBatchTokenV1=():string=>randomBytes(12).toString("base64url");

/** 🛰️ What one single-target ask is given: its target, the batch token, its own cancellation and where its progress goes. */
export type TargetAskV1<F>=Readonly<{targets:readonly string[];batch?:string;signal:AbortSignal;onProgress:(frame:F)=>void}>;

/** 🎯️ Asks the graph service for a command's targets as separate plans of one batch (at most `maximumConcurrent` at once) and merges the answers into the combined plan; a plan that fails ends the others at once and its error (the one of the first failing target) is thrown unchanged, a cancellation reaches every plan, progress of the plans is passed on once per distinct line, and answers that disagree (a hand-over in between, an edit) are replaced by the combined request. A command that is not split is one combined ask.
 * @see ./🧪️tests/🟦️.ts */
export async function requestPerTargetPlansV1<R extends PlanAnswerV1,F extends Readonly<{phase?:string;observed?:boolean;message?:Readonly<Record<string,string>>}>>(input:Readonly<{targets:readonly string[];ask:(request:TargetAskV1<F>)=>Promise<R>;signal?:AbortSignal;onProgress?:(frame:F)=>void;notice?:(line:string)=>void;maximumConcurrent?:number;batch?:string}>):Promise<R>{
 const split=splitTargetsV1(input.targets),onProgress=input.onProgress??(()=>undefined),notice=input.notice??(()=>undefined);
 const combined=(signal:AbortSignal):Promise<R>=>input.ask({targets:input.targets,signal,onProgress});
 if(split===undefined){const controller=new AbortController(),stop=():void=>controller.abort(input.signal?.reason);if(input.signal?.aborted)stop();input.signal?.addEventListener("abort",stop,{once:true});try{return await combined(controller.signal);}finally{input.signal?.removeEventListener("abort",stop);}}
 const batch=input.batch??newBatchTokenV1(),controller=new AbortController(),stop=():void=>controller.abort(input.signal?.reason);
 if(input.signal?.aborted)stop();else input.signal?.addEventListener("abort",stop,{once:true});
 const said=new Map<string,string>(),answers:(R|undefined)[]=split.map(()=>undefined),failures:{at:number;error:unknown}[]=[];
 const forward=(frame:F):void=>{const line=JSON.stringify(frame.message??null),phase=frame.phase??"";if(frame.observed!==true&&said.get(phase)===line)return;said.set(phase,line);onProgress(frame);};
 notice(perTargetTextV1("split",{targets:split.length}));
 let next=0;
 const worker=async():Promise<void>=>{
  for(;;){
   const at=next++;if(at>=split.length||controller.signal.aborted)return;
   try{answers[at]=await input.ask({targets:[split[at]!],batch,signal:controller.signal,onProgress:forward});}
   catch(error){failures.push({at,error});if(!controller.signal.aborted)controller.abort(error);return;}
  }
 };
 try{
  await Promise.all(Array.from({length:Math.min(input.maximumConcurrent??PER_TARGET_POLICY_V1.maximumConcurrent,split.length)},worker));
 }finally{input.signal?.removeEventListener("abort",stop);}
 if(input.signal?.aborted)throw input.signal.reason??new Error("aborted");
 if(failures.length>0){
  const genuine=failures.filter(row=>(row.error as Error|undefined)?.name!=="AbortError");
  throw (genuine.length>0?genuine:failures).sort((left,right)=>left.at-right.at)[0]!.error;
 }
 const merged=mergeTargetPlansV1(split,answers as R[]);
 if("merged" in merged)return merged.merged;
 notice(perTargetTextV1("disagree",{reason:merged.disagree}));
 const again=new AbortController(),abort=():void=>again.abort(input.signal?.reason);
 if(input.signal?.aborted)abort();else input.signal?.addEventListener("abort",abort,{once:true});
 try{return await combined(again.signal);}finally{input.signal?.removeEventListener("abort",abort);}
}
