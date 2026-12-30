import {createHash} from "node:crypto";
import type {SealedLiveExactV1} from "../../../../🏛️sealed/🪞️live-exact/🟦️.ts";
import {promotionCauseV1,promotionRetryAtV1,type PromotionCauseV1} from "../🩺️cause/🟦️.ts";
import {implementationBehindSinceV1,type ImplementationBehindMemoryV1} from "./🧠️memory/🟦️.ts";
import {checkoutTestCoversV1,type CheckoutTestCutV1} from "../📐️policy/🟦️.ts";
import type {CheckoutTestImplementationPortV1,CheckoutTestPromotionV1,CheckoutTestPromotionEndV1,CheckoutTestWaitingV1} from "../👷️worker/🟦️.ts";
import type {CheckoutServesMemoryV1,CheckoutServesWaitingV1} from "../🍽️serves/🟦️.ts";

/** 🔌️ What one flight runs: `prove` says whether the sealed implementation is exactly the live tree (and why not, `unavailable` when it cannot run), `promote` brings it there and tells `waiting` while it waits for memory, and `memory` keeps since when it is behind over a restart. */
export type ImplementationFlightPortsV1=Readonly<{prove(signal:AbortSignal):Promise<SealedLiveExactV1>;promote(signal:AbortSignal,waiting:CheckoutTestWaitingV1):Promise<CheckoutTestPromotionV1>;now():number;inputs?(also:readonly string[]):string|undefined;debounce?:ImplementationDebounceV1;memory?:ImplementationBehindMemoryV1}>;

/** 🫳️ How long a promotion nobody waits for is put off: until the implementation inputs stood still for `quietMilliseconds`, at the latest `maximumMilliseconds` after the worker fell behind, both later by the worker's own `offsetMilliseconds`. */
export type ImplementationDebounceV1=Readonly<{quietMilliseconds:number;maximumMilliseconds:number;offsetMilliseconds:number}>;

/** ⏲️ Whether a put-off promotion is due. A `sinceMs` remembered from an earlier process is due at once through the maximum rule, on purpose. Pure.
 * @see ../../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🍽️serving/🛟️last-good/🔣️.json */
export const implementationPromotionDueV1=(behind:Readonly<{sinceMs:number;changedMs:number}>,nowMs:number,debounce:ImplementationDebounceV1):boolean=>nowMs-behind.changedMs>=debounce.quietMilliseconds+debounce.offsetMilliseconds||nowMs-behind.sinceMs>=debounce.maximumMilliseconds+debounce.offsetMilliseconds;

/** 🎲️ The stable offset of one worker within `spreadMilliseconds`, so the workers of a fleet do not promote in the same minute. Pure. */
export const implementationPromotionOffsetV1=(origin:string,spreadMilliseconds:number):number=>parseInt(createHash("sha256").update(origin).digest("hex").slice(0,8),16)%spreadMilliseconds;

type Slot={cut:string;sinceMs:number;promoting:boolean;eager:boolean;held:number;answer?:CheckoutTestPromotionV1;waiting?:CheckoutServesWaitingV1;readonly control:AbortController;readonly done:Promise<CheckoutTestPromotionV1>;finish(answer:CheckoutTestPromotionV1):void};

const slotOf=(cut:string):Slot=>{let finish!:Slot["finish"];const done=new Promise<CheckoutTestPromotionV1>(accept=>{finish=accept;});return{cut,sinceMs:0,promoting:false,eager:false,held:0,control:new AbortController(),done,finish};};
const detailOf=(error:unknown):string=>String((error as Error)?.message??error).slice(-300);
const cursorsOf=(cut:string):CheckoutTestCutV1|undefined=>{try{const value=JSON.parse(cut);return value!==null&&typeof value==="object"&&!Array.isArray(value)?value as CheckoutTestCutV1:undefined;}catch{return undefined;}};
/** 🧭️ Whether the waiting cut already covers the one asked now, so that the waiting one stays. */
const holdsNewer=(waiting:string,asked:string):boolean=>{const have=cursorsOf(waiting),need=cursorsOf(asked);return have!==undefined&&need!==undefined&&checkoutTestCoversV1(need,have).covered;};

/** 🛫️ The single flight of a sealed implementation: at most one run in flight and one waiting, the waiting one for the newest cut asked (an older waiting cut is dropped and its callers get the answer of the newest one). A run proves first and promotes only what it cannot prove. A run is cancelled when every caller that holds it cancelled. What a run ended with is remembered per cut only to be observed (never for a cut the replica did not publish): every `promote` proves again, and with `fresh` it takes only a run that starts after the call.
 * @see ./🧪️vectors.json
 * @see ./🐍️.py */
export function createImplementationFlightV1(ports:ImplementationFlightPortsV1):CheckoutTestImplementationPortV1{
 let settled:string|undefined,failed:Readonly<{cut:string;atMs:number;detail:string;cause?:PromotionCauseV1;memory?:CheckoutServesMemoryV1}>|undefined,last:Readonly<{atMs:number;inputs:string|undefined;detail:string;cause:PromotionCauseV1}>|undefined,running:Slot|undefined,queued:Slot|undefined;
 let behind:{sinceMs:number;changedMs:number;inputs:string|undefined}|undefined,putOff:string|undefined;
 const due=():boolean=>ports.debounce===undefined||behind===undefined||implementationPromotionDueV1(behind,ports.now(),ports.debounce);
 const listeners=new Set<(end:CheckoutTestPromotionEndV1)=>void>(),waiting=new Set<()=>void>();
 const turn=():void=>{const woken=[...waiting];waiting.clear();for(const wake of woken)wake();};
 const run=async(slot:Slot):Promise<void>=>{
  running=slot;slot.sinceMs=ports.now();
  const signal=slot.control.signal;
  let answer:CheckoutTestPromotionV1;
  try{
   const proven=await ports.prove(signal).then(proof=>proof.exact,()=>false);
   if(proven&&!signal.aborted)answer={ready:true,detail:""};
   else{
    signal.throwIfAborted();
    const inputsNow=ports.debounce===undefined?undefined:ports.inputs?.([]),at=ports.now();
    if(behind===undefined){behind={sinceMs:implementationBehindSinceV1(ports.memory?.read(),at),changedMs:at,inputs:inputsNow};ports.memory?.write(behind.sinceMs);}else if(inputsNow!==behind.inputs)behind={sinceMs:behind.sinceMs,changedMs:at,inputs:inputsNow};
    const watched=(cause:PromotionCauseV1|undefined):readonly string[]=>cause?.file==null?[]:[cause.file],inputs=ports.inputs?.(watched(last?.cause));
    if(!slot.eager&&!due())answer={ready:false,detail:"",deferred:true};
    else if(last!==undefined&&inputs!==undefined&&inputs===last.inputs&&ports.now()<promotionRetryAtV1(last.cause,last.atMs))answer={ready:false,detail:last.detail,cause:last.cause};
    else{
     slot.promoting=true;turn();answer=await ports.promote(signal,waiting=>{slot.waiting=waiting;});
     if(!answer.ready&&!signal.aborted&&answer.fault!==undefined){
      const cause=promotionCauseV1(answer.fault,last?.cause,ports.now());
      answer={ready:false,detail:answer.detail,cause};
      last={atMs:ports.now(),inputs:ports.inputs?.(watched(cause)),detail:answer.detail,cause};
     }
    }
   }
  }catch(error){answer={ready:false,detail:detailOf(error)};}
  putOff=answer.deferred===true?slot.cut:undefined;
  if(answer.ready){settled=slot.cut==="none"?undefined:slot.cut;failed=undefined;last=undefined;behind=undefined;ports.memory?.write(undefined);}else if(!signal.aborted&&answer.deferred!==true){failed={cut:slot.cut,atMs:ports.now(),detail:answer.detail,...answer.cause===undefined?{}:{cause:answer.cause},...answer.memory===undefined?{}:{memory:answer.memory}};if(settled===slot.cut)settled=undefined;}
  slot.answer=answer;running=undefined;
  const next=queued;queued=undefined;
  if(next!==undefined)void run(next);
  else if(!signal.aborted&&answer.deferred!==true)for(const listener of listeners)try{listener({cut:slot.cut,...answer});}catch{}
  slot.finish(answer);turn();
 };
 const hold=(slot:Slot,signal:AbortSignal):Promise<CheckoutTestPromotionV1>=>{
  slot.held++;
  return new Promise((accept,reject)=>{
   const drop=():void=>{
    if(--slot.held===0){slot.control.abort(signal.reason);if(queued===slot){queued=undefined;slot.answer={ready:false,detail:detailOf(signal.reason)};slot.finish(slot.answer);turn();}}
    reject(signal.reason);
   };
   if(signal.aborted){drop();return;}
   signal.addEventListener("abort",drop,{once:true});
   void slot.done.then(answer=>{signal.removeEventListener("abort",drop);accept(answer);});
  });
 };
 const live=():Slot|undefined=>running?.control.signal.aborted?undefined:running;
 const slotFor=(cut:string):Slot|undefined=>live()?.cut===cut?running:queued?.cut===cut?queued:undefined;
 return Object.freeze({
  behind:()=>behind===undefined?undefined:{sinceMs:behind.sinceMs,...failed===undefined?{}:{failure:{detail:failed.detail,...failed.cause===undefined?{}:{cause:failed.cause}}}},
  promote(cut:string,signal:AbortSignal,fresh=false,patient=false):Promise<CheckoutTestPromotionV1>{
   if(!fresh&&live()?.cut===cut&&(patient||running!.eager||running!.promoting)){return hold(running!,signal);}
   if(running===undefined){const slot=slotOf(cut),held=hold(slot,signal);slot.eager=!patient;void run(slot);return held;}
   if(queued===undefined)queued=slotOf(cut);else if(!holdsNewer(queued.cut,cut))queued.cut=cut;
   queued.eager||=!patient;
   return hold(queued,signal);
  },
  prove:(signal:AbortSignal):Promise<SealedLiveExactV1>=>ports.prove(signal),
  observe(cut:string){
   if(settled===cut)return{state:"sealed"} as const;
   if(slotFor(cut)!==undefined)return{state:"promoting",sinceMs:running!.sinceMs,...running!.waiting===undefined?{}:{memory:running!.waiting}} as const;
   if(putOff===cut)return due()?undefined:{state:"promoting",sinceMs:behind!.sinceMs} as const;
   return failed?.cut===cut?{state:"failed",atMs:failed.atMs,detail:failed.detail,...failed.cause===undefined?{}:{cause:failed.cause},...failed.memory===undefined?{}:{memory:failed.memory}} as const:undefined;
  },
  checked(cut:string,signal:AbortSignal):Promise<CheckoutTestPromotionV1|undefined>{
   const slot=slotFor(cut);
   if(slot===undefined)return Promise.resolve(settled===cut?{ready:true,detail:""}:undefined);
   return new Promise(accept=>{
    const finish=(answer:CheckoutTestPromotionV1|undefined):void=>{waiting.delete(look);signal.removeEventListener("abort",stop);accept(answer);};
    const stop=():void=>finish(undefined),look=():void=>{if(slot.answer!==undefined)finish(slot.answer);else if(running?.promoting===true)finish(undefined);else waiting.add(look);};
    if(signal.aborted){accept(undefined);return;}
    signal.addEventListener("abort",stop,{once:true});look();
   });
  },
  subscribe(listener:(end:CheckoutTestPromotionEndV1)=>void):()=>void{listeners.add(listener);return()=>{listeners.delete(listener);};},
 });
}
