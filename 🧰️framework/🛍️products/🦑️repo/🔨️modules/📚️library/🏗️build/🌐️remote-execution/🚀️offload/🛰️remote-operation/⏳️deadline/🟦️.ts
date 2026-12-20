import {setTimeout,clearTimeout} from "node:timers";
import {REMOTE_OPERATION_POLICY_V1 as policy} from "../📐️policy/🟦️.ts";

/** 🚦️ How a bounded run ended: it settled by itself, or the bound passed while it was in `phase` after `elapsedSeconds`. */
export type RemoteBoundedV1<T>=Readonly<{kind:"settled";value:T}>|Readonly<{kind:"deadline";phase:string;elapsedSeconds:number}>;

/** ⏱️ The milliseconds the whole lifecycle of a run may take: the declared budget plus the declared grace.
 * @see ../🧬️schema/🔣️.json */
export const remoteDeadlineMillisecondsV1=(budgetSeconds:number,graceSeconds:number=policy.deadline.graceSeconds):number=>(budgetSeconds+graceSeconds)*1000;

/** ⏳️ Bounds one whole run by `milliseconds`: `run` reports the phase it enters, and when the bound passes `abort` is called (the cancel path: the scheduler cancels the action, claims and children are released), the run is given `settleMilliseconds` to settle, and the answer names the phase it was stuck in even if it ignores the abort for ever. The timers are always cleared and a late failure of the abandoned run is swallowed. */
export async function boundRemoteRunV1<T>(input:Readonly<{milliseconds:number;settleMilliseconds?:number;abort:()=>void;now?:()=>number;run:(enter:(phase:string)=>void)=>Promise<T>}>):Promise<RemoteBoundedV1<T>>{
 const now=input.now??Date.now,began=now();
 let phase=policy.deadline.phases[0]!,expired=false,frozen:RemoteBoundedV1<T>|undefined,bound:ReturnType<typeof setTimeout>|undefined,settle:ReturnType<typeof setTimeout>|undefined;
 const running=input.run(next=>{if(!expired)phase=next;});
 const ended=new Promise<RemoteBoundedV1<T>>((resolve,reject)=>{
  const stuck=():RemoteBoundedV1<T>=>({kind:"deadline",phase,elapsedSeconds:Math.round((now()-began)/1000)});
  running.then(value=>resolve(frozen??{kind:"settled",value}),error=>frozen===undefined?reject(error):resolve(frozen));
  bound=setTimeout(()=>{
   expired=true;
   const answer=frozen=stuck();
   try{input.abort();}catch{}
   settle=setTimeout(()=>resolve(answer),input.settleMilliseconds??policy.cancel.graceMilliseconds);
  },input.milliseconds);
 });
 try{return await ended;}finally{if(bound!==undefined)clearTimeout(bound);if(settle!==undefined)clearTimeout(settle);}
}
