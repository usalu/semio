import {followAbort} from "../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

type WorkerMaintenanceOptionsV1=Readonly<{
 intervalMilliseconds:number;
 signal:AbortSignal;
 now?:()=>number;
 retire:(signal:AbortSignal)=>Promise<unknown>;
 prune:(signal:AbortSignal)=>Promise<unknown>;
}>;

/** 🧹️ Keeps one worker disk-maintenance pass at a time. Triggers during a pass share it, and the next pass is due an interval after it settles. Shutdown cancels and joins the active pass. */
export function createWorkerMaintenanceV1(options:WorkerMaintenanceOptionsV1):Readonly<{tick:()=>Promise<void>;stop:()=>Promise<void>}>{
 const controller=new AbortController(),unlink=followAbort(controller,options.signal),signal=controller.signal,now=options.now??Date.now;
 let active:Promise<void>|undefined,due=-Infinity;
 const run=async():Promise<void>=>{
  for(const step of [options.retire,options.prune]){
   if(signal.aborted)return;
   try{await step(signal);}catch{}
  }
 };
 return Object.freeze({
  tick:()=>{
   if(active!==undefined)return active;
   if(signal.aborted||now()<due)return Promise.resolve();
   active=Promise.resolve().then(run).finally(()=>{due=now()+options.intervalMilliseconds;active=undefined;});
   return active;
  },
  stop:()=>{controller.abort();unlink();return active??Promise.resolve();},
 });
}
