import {sayV1} from "../🏗️build/🗣️language/📣️progress/🟦️.ts";
import type {TextValuesV1} from "../🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {PROCESS_TEXTS_V1,refuseProcessV1,type ProcessTextKeyV1} from "../📖️texts/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const STAGE_WAIT_POLICY_V1=Object.freeze({...schema.const.policy});
/** 📢️ Says one catalog line; tests replace it to observe the progress. */
export type StageSayV1=(key:ProcessTextKeyV1,values:TextValuesV1)=>void;
export type StageWaitOptionsV1=Readonly<{signal?:AbortSignal;deadlineMilliseconds?:number;armed?:Promise<unknown>;progressMilliseconds?:number;say?:StageSayV1}>;
const defaultSay:StageSayV1=(key,values)=>sayV1(PROCESS_TEXTS_V1,key,values);

/** ⏳️ Awaits one named stage of a long operation and never lets it park silently: every progress interval says the stage still waits (en and de), the end says how long it took, the signal cancels the wait with its own reason, and a finite deadline (counted from `armed` when the leading part of the wait is legitimately long) refuses with a typed bilingual stall naming the stage. The awaited work is abandoned, not killed; its owner still settles it.
 * @see ./🧬️schema/🔣️.json */
export function withStageWaitV1<T>(stage:string,body:()=>Promise<T>,options:StageWaitOptionsV1={}):Promise<T>{
 const deadline=options.deadlineMilliseconds??STAGE_WAIT_POLICY_V1.stageDeadlineMilliseconds,every=options.progressMilliseconds??STAGE_WAIT_POLICY_V1.progressMilliseconds,say=options.say??defaultSay,signal=options.signal,started=performance.now();
 const seconds=()=>String(Math.round((performance.now()-started)/1000));
 return new Promise<T>((resolve,reject)=>{
  let progress:ReturnType<typeof setInterval>|undefined,limit:ReturnType<typeof setTimeout>|undefined,settled=false;
  const end=()=>{settled=true;if(progress)clearInterval(progress);if(limit)clearTimeout(limit);signal?.removeEventListener("abort",abort);};
  const abort=()=>{if(settled)return;end();reject(signal!.reason);};
  if(signal?.aborted){reject(signal.reason);return;}
  signal?.addEventListener("abort",abort,{once:true});
  progress=setInterval(()=>{if(!settled)say("wait.stage-waiting",{stage,seconds:seconds()});},every);
  const arm=()=>{if(settled)return;const armedAt=performance.now();limit=setTimeout(()=>{if(settled)return;const waited=String(Math.round((performance.now()-armedAt)/1000));end();reject(refuseProcessV1("failed","wait.stage-stalled",{stage,seconds:waited}));},deadline);};
  if(options.armed)options.armed.then(arm,()=>{});else arm();
  Promise.resolve().then(body).then(value=>{if(settled)return;const waited=seconds();end();if(Number(waited)*1000>=every)say("wait.stage-done",{stage,seconds:waited});resolve(value);},error=>{if(settled)return;end();reject(error);});
 });
}
