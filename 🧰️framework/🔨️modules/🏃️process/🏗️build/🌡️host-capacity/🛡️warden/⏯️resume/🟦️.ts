import {hostWardenHoldsProcessV1} from "../🔁️loop/🟦️.ts";

/** 🔒️ The holds that keep one process stopped, counted per reason. */
export type ProcessHoldsV1=Readonly<{
 hold:(reason:string)=>void;
 lift:(reason:string)=>ProcessLiftV1;
 liftAll:()=>ProcessLiftV1;
 reconcile:()=>ProcessLiftV1;
 held:()=>readonly string[];
}>;
/** 🔓️ What lifting did: `resumed` when it sent the continue signal, `own` when another own reason still holds, `warden` when the warden's record still holds the process, `none` when nothing was held. */
export type ProcessLiftV1="resumed"|"own"|"warden"|"none";

/** ⏯️ One owner per pause: a process stopped for several reasons (the pool parking it, a growth wait, a plan hold, the warden) continues only when the last hold is lifted. Own reasons are counted here; the warden's hold is not counted but read from the warden's own suspension record (`foreign`), so the warden's stop is never undone by someone else and a continue that the warden's hold deferred is sent by `reconcile` as soon as the warden has released and nothing else holds. Stopping is sent on the first own hold only. Every continue signal in the repo that is not the warden's own release goes through this.
 * @see ../🔁️loop/🟦️.ts `hostWardenHoldsProcessV1` */
export function createProcessHoldsV1(options:Readonly<{stop:()=>void;resume:()=>void;foreign?:()=>boolean}>):ProcessHoldsV1{
 const counts=new Map<string,number>(),foreign=options.foreign??(()=>false);
 let deferred=false;
 const settle=(had:boolean):ProcessLiftV1=>{if(counts.size>0)return "own";if(!had&&!deferred)return foreign()?"warden":"none";if(foreign()){deferred=true;return "warden";}deferred=false;options.resume();return "resumed";};
 return Object.freeze({
  hold:reason=>{const first=counts.size===0;counts.set(reason,(counts.get(reason)??0)+1);if(first)options.stop();},
  lift:reason=>{const count=counts.get(reason);if(count===undefined)return settle(false);if(count>1)counts.set(reason,count-1);else counts.delete(reason);return settle(true);},
  liftAll:()=>{const had=counts.size>0;counts.clear();return settle(had);},
  reconcile:()=>deferred&&counts.size===0?settle(true):"none",
  held:()=>[...counts.keys()],
 });
}
