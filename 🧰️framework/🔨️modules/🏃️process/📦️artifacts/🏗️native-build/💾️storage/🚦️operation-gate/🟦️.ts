import {AsyncLocalStorage} from "node:async_hooks";
import {STAGE_WAIT_POLICY_V1,type StageSayV1} from "../../../../⏳️stage-wait/🟦️.ts";
import {PROCESS_TEXTS_V1,refuseProcessV1} from "../../../../📖️texts/🟦️.ts";
import {sayV1} from "../../../../🏗️build/🗣️language/📣️progress/🟦️.ts";

export type OperationGateOptionsV1=Readonly<{stage:string;maximum:number;deadlineMilliseconds?:number;progressMilliseconds?:number;say?:StageSayV1}>;
export type OperationGateV1=Readonly<{run<T>(label:string,signal:AbortSignal|undefined,task:()=>Promise<T>):Promise<T>;holders():readonly string[]}>;
type Holder={label:string;at:number};
type Waiter={start:()=>void;stop:()=>void;fail:(error:unknown)=>void};
const defaultSay:StageSayV1=(key,values)=>sayV1(PROCESS_TEXTS_V1,key,values);

/** 🚦️ Admits at most `maximum` top-level operations at once. An operation issued from inside an admitted operation (its own continuation, however deeply nested) runs under its parent's slot and never queues, so a parent that awaits its child can never starve it. A queued operation says every progress interval who holds the slots, is cancelled by its signal, and refuses with a typed bilingual stall naming the holders when no slot frees within the deadline.
 * @see ../🧬️schema/🔣️.json */
export function createOperationGateV1(options:OperationGateOptionsV1):OperationGateV1{
 const maximum=options.maximum,deadline=options.deadlineMilliseconds??STAGE_WAIT_POLICY_V1.queueDeadlineMilliseconds,every=options.progressMilliseconds??STAGE_WAIT_POLICY_V1.progressMilliseconds,say=options.say??defaultSay;
 if(!Number.isSafeInteger(maximum)||maximum<1)throw Error("Finite operation limit required");
 const inside=new AsyncLocalStorage<true>(),held=new Set<Holder>(),waiting:Waiter[]=[];
 const names=()=>[...held].slice(0,8).map(row=>row.label+" ("+Math.round((performance.now()-row.at)/1000)+" s)");
 const holders=()=>names().join(", ")||"-";
 const pump=()=>{while(waiting.length&&held.size<maximum)waiting.shift()!.start();};
 const admit=<T>(label:string,task:()=>Promise<T>):Promise<T>=>{const holder:Holder={label,at:performance.now()};held.add(holder);const release=()=>{held.delete(holder);pump();};let work:Promise<T>;try{work=inside.run(true,task);}catch(error){release();return Promise.reject(error);}return work.finally(release);};
 return Object.freeze({
  holders:names,
  run<T>(label:string,signal:AbortSignal|undefined,task:()=>Promise<T>):Promise<T>{
   if(inside.getStore())return task();
   if(held.size<maximum&&!waiting.length)return admit(label,task);
   if(signal?.aborted)return Promise.reject(signal.reason);
   return new Promise<T>((resolve,reject)=>{
    const queued=performance.now(),seconds=()=>String(Math.round((performance.now()-queued)/1000));
    let progress:ReturnType<typeof setInterval>|undefined,limit:ReturnType<typeof setTimeout>|undefined;
    const stop=()=>{if(progress)clearInterval(progress);if(limit)clearTimeout(limit);signal?.removeEventListener("abort",abort);};
    const waiter:Waiter={start:()=>{stop();admit(label,task).then(resolve,reject);},stop,fail:error=>{stop();reject(error);}};
    const remove=()=>{const at=waiting.indexOf(waiter);if(at>=0)waiting.splice(at,1);};
    const abort=()=>{remove();waiter.fail(signal!.reason);};
    signal?.addEventListener("abort",abort,{once:true});
    progress=setInterval(()=>say("wait.operation-queue-waiting",{stage:options.stage,holders:holders(),limit:String(maximum),seconds:seconds()}),every);
    limit=setTimeout(()=>{remove();waiter.fail(refuseProcessV1("failed","wait.operation-queue-stalled",{stage:options.stage,holders:holders(),limit:String(maximum),seconds:seconds()}));},deadline);
    waiting.push(waiter);
   });
  },
 });
}
