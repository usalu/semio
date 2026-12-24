import type {RustFleetOutcomeV1} from "../🟦️.ts";

/** ⏳️ How long a group waits for the fleet before it also runs here (`gate.hedge` of the policy): `queuedSeconds` while no worker has started it, `executingSeconds` from the start of its worker. Neither is the compile deadline: both runs keep their own. */
export type RustHedgeV1=Readonly<{queuedSeconds:number;executingSeconds:number}>;
/** ⏲️ Resolves after `milliseconds`, or at once when `signal` aborts. */
export type RustAfterV1=(milliseconds:number,signal:AbortSignal)=>Promise<void>;
/** 🏁️ Whose answer counts: the fleet's finished run or the run here. */
export type RustHedgeResultV1<Run>=Readonly<{kind:"fleet";answer:Extract<RustFleetOutcomeV1,{kind:"done"}>}>|Readonly<{kind:"local";run:Run}>;

/** ⏲️ The timer of the machine. */
export const rustAfterV1:RustAfterV1=(milliseconds,signal)=>new Promise<void>(resolve=>{
 if(signal.aborted){resolve();return;}
 const done=():void=>{clearTimeout(timer);signal.removeEventListener("abort",done);resolve();},timer=setTimeout(done,milliseconds);
 signal.addEventListener("abort",done,{once:true});
});

/** 🏇️ Asks the fleet for one group and runs it here as well when the fleet is late, first answer wins: a fleet that declines starts the local run at once (`declined`); a fleet that stays silent past its patience starts it beside the queued or running request (`late`), and the loser is cancelled. A local run that is killed or fails to run waits for the fleet, whose finished run then counts. Cancelling `signal` ends both and rejects with `cancelled`.
 * @see ../../🧪️tests/🏇️hedge/🔣️.json */
export async function rustHedgeV1<Run extends Readonly<{signal?:string}>>(input:Readonly<{hedge:RustHedgeV1;fleet:(signal:AbortSignal,executing:()=>void)=>Promise<RustFleetOutcomeV1>;local:(signal:AbortSignal)=>Promise<Run>;started?:()=>void;declined?:(answer:Extract<RustFleetOutcomeV1,{kind:"unavailable"}>)=>void;late?:(executing:boolean,seconds:number)=>void;after?:RustAfterV1;signal?:AbortSignal}>):Promise<RustHedgeResultV1<Run>>{
 const after=input.after??rustAfterV1,fleetStop=new AbortController(),localStop=new AbortController(),timers=new AbortController();
 const cancel=():void=>{fleetStop.abort();localStop.abort();timers.abort();};
 const cancelled=()=>Object.assign(Error("cancelled"),{code:"cancelled"});
 if(input.signal?.aborted)throw cancelled();
 input.signal?.addEventListener("abort",cancel,{once:true});
 let executing=false,take=():void=>{};
 const taken=new Promise<void>(resolve=>{take=resolve;});
 const answered=(async():Promise<HedgeFleetV1>=>({fleet:await input.fleet(fleetStop.signal,()=>{if(executing)return;executing=true;input.started?.();take();})}))();
 const patience=async():Promise<Readonly<{late:true}>>=>{
  const queued=new AbortController(),stop=():void=>queued.abort();
  timers.signal.addEventListener("abort",stop,{once:true});
  await Promise.race([after(input.hedge.queuedSeconds*1000,queued.signal),taken]);
  stop();
  if(executing&&!timers.signal.aborted)await after(input.hedge.executingSeconds*1000,timers.signal);
  return {late:true};
 };
 const ended=(outcome:RustHedgeResultV1<Run>):RustHedgeResultV1<Run>=>{if(input.signal?.aborted)throw cancelled();return outcome;};
 try{
  const first=await Promise.race([answered,patience()]);
  if("fleet" in first){
   if(first.fleet.kind==="done")return ended({kind:"fleet",answer:first.fleet});
   if(input.signal?.aborted)throw cancelled();
   input.declined?.(first.fleet);
   return ended({kind:"local",run:await input.local(localStop.signal)});
  }
  if(input.signal?.aborted)throw cancelled();
  input.late?.(executing,executing?input.hedge.executingSeconds:input.hedge.queuedSeconds);
  const here=(async()=>input.local(localStop.signal))().then(run=>({run}),(error:unknown)=>({error}));
  const second=await Promise.race([answered,here]);
  if("fleet" in second){
   if(second.fleet.kind==="done"){localStop.abort();return ended({kind:"fleet",answer:second.fleet});}
   if(input.signal?.aborted)throw cancelled();
   input.declined?.(second.fleet);
  }
  const local=await here;
  if("run" in local&&local.run.signal===undefined){fleetStop.abort();return ended({kind:"local",run:local.run});}
  const last=(await answered).fleet;
  if(last.kind==="done")return ended({kind:"fleet",answer:last});
  if("error" in local)throw input.signal?.aborted?cancelled():local.error;
  return ended({kind:"local",run:local.run});
 }finally{timers.abort();input.signal?.removeEventListener("abort",cancel);}
}

type HedgeFleetV1=Readonly<{fleet:RustFleetOutcomeV1}>;
