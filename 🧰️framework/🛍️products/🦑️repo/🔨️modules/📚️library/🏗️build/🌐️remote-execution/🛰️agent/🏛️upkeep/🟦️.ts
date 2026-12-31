import {sleepUnlessAborted} from "../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import type {RemoteExecutionCheckoutTestsV1} from "../../🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts";

/** 🏛️ What the coordinator keeps of a worker although it takes no work: at once, every `refreshMilliseconds` and whenever a proof or a promotion ends, the checkout test capability refreshes its properties (which judges the sealed tools, promotes a drifted tree without anybody's command and publishes `serving.json` and `promoted.json`), and every `maintenanceMilliseconds` the action roots of dead workers are retired. One pass at a time; a failed pass is followed by the next one. Nothing registers, polls or heartbeats.
 * @see ./🧪️tests/🔣️.json */
export async function runCoordinatorUpkeepV1(options:Readonly<{checkoutTests?:Pick<RemoteExecutionCheckoutTestsV1,"refreshProperties"|"subscribe">;retire:()=>Promise<unknown>;refreshMilliseconds:number;maintenanceMilliseconds:number;signal:AbortSignal;now?:()=>number}>):Promise<void>{
 const {signal}=options,now=options.now??Date.now;
 let due=-Infinity,asked=false,wake:(()=>void)|undefined;
 const unsubscribe=options.checkoutTests?.subscribe?.(()=>{asked=true;wake?.();});
 try{
  while(!signal.aborted){
   asked=false;
   try{await options.checkoutTests?.refreshProperties?.(signal);}catch{}
   if(!signal.aborted&&now()>=due){due=now()+options.maintenanceMilliseconds;try{await options.retire();}catch{}}
   if(!asked)await sleepUnlessAborted(options.refreshMilliseconds,signal,woken=>{wake=woken;});
   wake=undefined;
  }
 }finally{unsubscribe?.();}
}
