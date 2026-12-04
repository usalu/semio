import type {CasPolicyV1} from "../🧬️schema/🟦️.ts";

/** 🔔️ What the watermark judges: the bytes the store holds (`undefined` when not known yet), the cap in force with its start share, and the free bytes of the partition against its hard reserve (both `undefined` when the partition cannot be measured). */
export type CasWatermarkFactsV1=Readonly<{storeBytes?:number;capBytes:number;highWatermark:number;freeBytes?:number;reserveBytes?:number}>;
/** 🔔️ What to do: nothing, measure the store (it is not known), or sweep what nobody references and what expired. */
export type CasWatermarkActionV1="idle"|"measure"|"sweep";
/** 🔔️ Why: it fits, the store size is unknown, the store crossed its start watermark or its cap, or the partition fell below its hard reserve. */
export type CasWatermarkReasonV1="fits"|"unknown-store"|"store-start"|"store-cap"|"volume-reserve";
/** 🔔️ The verdict with the bytes above the start watermark (below the reserve for `volume-reserve`). */
export type CasWatermarkVerdictV1=Readonly<{action:CasWatermarkActionV1;reason:CasWatermarkReasonV1;needBytes:number}>;

/** 🔔️ Decides, from facts alone, whether a collection starts: the partition below its reserve first (the store never grows into it), then an unknown store size (measured, never guessed), then the store above its cap, then above its start watermark `highWatermark x cap`. Pure and deterministic; the independent Python oracle in the tests judges the same rows. */
export function decideCasWatermarkV1(facts:CasWatermarkFactsV1):CasWatermarkVerdictV1{
 const verdict=(action:CasWatermarkActionV1,reason:CasWatermarkReasonV1,needBytes:number):CasWatermarkVerdictV1=>Object.freeze({action,reason,needBytes});
 if(facts.freeBytes!==undefined&&facts.reserveBytes!==undefined&&facts.freeBytes<facts.reserveBytes)return verdict("sweep","volume-reserve",facts.reserveBytes-facts.freeBytes);
 if(facts.storeBytes===undefined)return verdict("measure","unknown-store",0);
 const start=facts.capBytes*facts.highWatermark;
 if(facts.storeBytes>facts.capBytes)return verdict("sweep","store-cap",facts.storeBytes-start);
 if(facts.storeBytes>start)return verdict("sweep","store-start",facts.storeBytes-start);
 return verdict("idle","fits",0);
}

/** 🔌️ What the trigger needs from its host, replaceable by tests: the clock, the facts read at once from what the process knows (`peek`, no I/O beyond a free-space read) and measured fresh (`facts`), the sweep of unreferenced and expired objects (returns the bytes freed), the full collection, the measurement of the store, and the timers. */
export type CasWatermarkPortsV1=Readonly<{
 now():number;
 peek():CasWatermarkFactsV1|undefined;
 facts():Promise<CasWatermarkFactsV1>;
 sweep(signal:AbortSignal,needBytes:number):Promise<number>;
 collect(signal:AbortSignal):Promise<void>;
 measure():Promise<void>;
 after?(milliseconds:number,run:()=>void):()=>void;
 every?(milliseconds:number,run:()=>void):()=>void;
}>;
/** 🔔️ What one cycle did: the first verdict, the bytes the sweep freed, whether the full collection ran, the verdict after it and whether the cycle was abandoned for stalling or failed. */
export type CasWatermarkOutcomeV1=Readonly<{verdict:CasWatermarkVerdictV1;sweptBytes:number;collected:boolean;after:CasWatermarkVerdictV1;abandoned:boolean;failed:boolean}>;
/** 🔔️ The trigger of one store root: `note` is called for every write, `tick` by the periodic safety tick, `start`/`stop` own that tick. */
export type CasWatermarkV1=Readonly<{note(bytes:number):void;tick():Promise<CasWatermarkOutcomeV1>;start():void;stop():Promise<void>;settle():Promise<void>}>;

const real={
 after:(milliseconds:number,run:()=>void):(()=>void)=>{const timer=setTimeout(run,milliseconds);timer.unref?.();return()=>clearTimeout(timer);},
 every:(milliseconds:number,run:()=>void):(()=>void)=>{const timer=setInterval(run,milliseconds);timer.unref?.();return()=>clearInterval(timer);}
};
/** 🎟️ The single-flight state of one store root: the cycle in flight, the scheduled debounced cycle, the periodic tick, the measurement in flight and the time before which writes do not repeat a cycle. Every trigger of one root shares it, so the short-lived guards of synchronous writes and of every tick start one cycle per root instead of one each. */
export type CasWatermarkSlotV1={flight?:{beatAt:number;controller:AbortController;done:Promise<CasWatermarkOutcomeV1>};cancelScheduled?:()=>void;cancelTick?:()=>void;measuring?:Promise<void>;blockedUntil:number};
/** 🎟️ A fresh slot with nothing in flight. */
export const createCasWatermarkSlotV1=():CasWatermarkSlotV1=>({blockedUntil:-Infinity});

const idle=Object.freeze({action:"idle",reason:"fits",needBytes:0}) as CasWatermarkVerdictV1;

/** 🔔️ Keeps a store under its start watermark without waiting for a reader to ask: a write that leaves the store above the start watermark (or the partition below its reserve) schedules one cycle after `watermarkDebounceMs`, so a burst of writes costs one cycle; a periodic tick (`watermarkTickMs`) judges the freshly measured facts whether or not anything wrote; a cycle sweeps what nobody references and what expired first and collects fully only when the store is still above the watermark; one cycle at a time per trigger, and a cycle that makes no progress for `watermarkStallMs` is cancelled and replaced, so a hung walk or collection never blocks the next one; a cycle that ends above the watermark (everything left is held) is not repeated by writes before the next tick. Never throws. @see ../🌡️partition/🟦️.ts */
export function createCasWatermarkV1(config:Readonly<{policy:Pick<CasPolicyV1,"watermarkTickMs"|"watermarkDebounceMs"|"watermarkStallMs">;ports:CasWatermarkPortsV1;slot?:CasWatermarkSlotV1}>):CasWatermarkV1{
 const {policy,ports}=config,after=ports.after??real.after,every=ports.every??real.every,slot=config.slot??createCasWatermarkSlotV1();
 type Flight={beatAt:number;controller:AbortController;done:Promise<CasWatermarkOutcomeV1>};
 const cycle=async(current:Flight):Promise<CasWatermarkOutcomeV1>=>{
  const beat=():void=>{current.beatAt=ports.now();current.controller.signal.throwIfAborted();};
  const until=<T>(task:Promise<T>):Promise<T>=>new Promise<T>((accept,reject)=>{const {signal}=current.controller;if(signal.aborted){reject(signal.reason);return;}signal.addEventListener("abort",()=>reject(signal.reason),{once:true});task.then(accept,reject);});
  let verdict=idle,swept=0,collected=false,failed=false,again=idle;
  try{
   verdict=decideCasWatermarkV1(await until(ports.facts()));beat();again=verdict;
   if(verdict.action==="measure"){slot.measuring??=ports.measure().catch(()=>undefined).finally(()=>{slot.measuring=undefined;});return Object.freeze({verdict,sweptBytes:0,collected:false,after:verdict,abandoned:false,failed:false});}
   if(verdict.action==="sweep"){
    swept=await until(ports.sweep(current.controller.signal,verdict.needBytes));beat();
    again=decideCasWatermarkV1(await until(ports.facts()));beat();
    if(again.action==="sweep"){await until(ports.collect(current.controller.signal));beat();collected=true;again=decideCasWatermarkV1(await until(ports.facts()));}
   }
  }catch{failed=!current.controller.signal.aborted;}
  slot.blockedUntil=again.action==="sweep"?ports.now()+policy.watermarkTickMs:-Infinity;
  return Object.freeze({verdict,sweptBytes:swept,collected,after:again,abandoned:current.controller.signal.aborted,failed});
 };
 const run=():Promise<CasWatermarkOutcomeV1>=>{
  const at=ports.now();
  if(slot.flight!==undefined){
   if(at-slot.flight.beatAt<policy.watermarkStallMs)return slot.flight.done;
   slot.flight.controller.abort(new Error("stalled"));slot.flight=undefined;
  }
  const controller=new AbortController(),current:Flight={beatAt:at,controller,done:undefined as unknown as Promise<CasWatermarkOutcomeV1>};
  current.done=cycle(current).finally(()=>{if(slot.flight===current)slot.flight=undefined;});
  slot.flight=current;return current.done;
 };
 return Object.freeze({
  note(){
   if(slot.cancelScheduled!==undefined||ports.now()<slot.blockedUntil)return;
   const facts=ports.peek();
   if(facts===undefined||decideCasWatermarkV1(facts).action!=="sweep")return;
   slot.cancelScheduled=after(policy.watermarkDebounceMs,()=>{slot.cancelScheduled=undefined;void run();});
  },
  tick:run,
  start(){slot.cancelTick??=every(policy.watermarkTickMs,()=>{void run();});},
  async stop(){slot.cancelTick?.();slot.cancelTick=undefined;slot.cancelScheduled?.();slot.cancelScheduled=undefined;slot.flight?.controller.abort(new Error("stopped"));await slot.flight?.done;await slot.measuring;},
  async settle(){await slot.flight?.done;await slot.measuring;}
 });
}
