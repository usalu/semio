import {OFFLOAD_POLICY_V1,offloadTextsV1,type OffloadReasonV1} from "../📐️policy/🟦️.ts";
import {sleepUnlessAborted} from "../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

/** 🚛️ How the scheduler's queue stands for a waiting unit: the actions waiting, the origins that run actions now and the typical wait in seconds (the median of the last placements), each `undefined` when the scheduler does not say. */
export type BeyondHostQueueV1=Readonly<{queued?:number;holders?:readonly string[];typicalSeconds?:number}>;

/** 🚛️ The answer of one offload attempt as the wait reads it: the compiler's result (`done`) or a reason the unit did not run elsewhere. */
export type BeyondHostAttemptV1=Readonly<{kind:"done"}>|Readonly<{kind:"local";reason:OffloadReasonV1;detail:string}>;

/** 🔌️ Everything the wait touches, so a test drives it with a fake clock and a fake scheduler. */
export type BeyondHostPortsV1<T extends BeyondHostAttemptV1>=Readonly<{crate:string;attempt:(remainingMilliseconds:number)=>Promise<T>;queue:()=>Promise<BeyondHostQueueV1|undefined>;report:(text:string)=>void;signal?:AbortSignal;now?:()=>number;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;claimMilliseconds?:number;claimMaximumMilliseconds?:number;localWaitMilliseconds?:()=>number|undefined|Promise<number|undefined>;budget?:boolean;progressMilliseconds?:number;retryMilliseconds?:number}>;

/** ⏳️ How long a unit would wait on this machine for the memory it needs, as the claim window reads it: `drainMilliseconds` when the broker says admission would wait, or physical free memory less the margin falls short; otherwise nothing (the time the running work needs to give its memory back). The claim window follows it, so a worker that may take the unit is not abandoned for a local wait that is longer than the fleet's.
 * @see ../🧬️schema/🔣️.json (`Policy.beyondHost.localDrainMilliseconds`) */
export function expectedLocalWaitMillisecondsV1(input:Readonly<{peakMegabytes:number|undefined;availableBytes:number|undefined;totalBytes:number;marginBasisPoints:number;drainMilliseconds:number;brokerWait?:boolean}>):number{
 if(input.brokerWait===true)return input.drainMilliseconds;
 if(input.peakMegabytes===undefined||input.availableBytes===undefined)return 0;
 return input.peakMegabytes*1048576<=input.availableBytes-Math.floor(input.totalBytes*input.marginBasisPoints/10000)?0:input.drainMilliseconds;
}

const RETRYABLE:ReadonlySet<OffloadReasonV1>=new Set(["infrastructure","no-idle-machine"]);

/** 🚛️ Offers a unit that is beyond the host of its requester to a larger machine for the claim window and then lets it fall back to a local attempt. The window is `beyondHost.claimMilliseconds` (seconds) while nothing is known of a worker, and once a worker is known to exist but is busy (`no-idle-machine`, an unclaimed action) it is the expected local wait (`localWaitMilliseconds`, what the unit would wait here for its memory) up to `beyondHost.claimMaximumMilliseconds`, so a machine that may take the unit is never abandoned for a local wait that is longer than the fleet's; `budget` says the unit fits this machine and is only above its per-unit budget (its texts never claim the machine lacks the memory). The attempt: it runs `attempt` with the time that is left, repeats it after a short pause while the fleet is only busy or unreachable (`infrastructure`, `no-idle-machine`), reports in English and German every `progressMilliseconds` how many actions wait, who is running, the typical wait and the seconds left, honours the abort signal at once, and answers `beyond-host-local` (with a bilingual line) when no machine claimed the action in time or none can take it, so the caller compiles it alone on this host under the memory warden. Never waits passively and never throws.
 * @see ../🧬️schema/🔣️.json (`Policy.beyondHost`)
 * @see ./🧪️tests/🟦️.ts */
export async function awaitBeyondHostV1<T extends BeyondHostAttemptV1>(ports:BeyondHostPortsV1<T>):Promise<T|Readonly<{kind:"local";reason:OffloadReasonV1;detail:string}>>{
 const rules=OFFLOAD_POLICY_V1.beyondHost,now=ports.now??Date.now,claim=ports.claimMilliseconds??rules.claimMilliseconds,maximum=Math.max(claim,ports.claimMaximumMilliseconds??rules.claimMaximumMilliseconds),suffix=ports.budget===true?"Budget":"",progress=ports.progressMilliseconds??rules.progressMilliseconds,retry=ports.retryMilliseconds??rules.retryMilliseconds,sleep=ports.sleep??sleepUnlessAborted;
 const started=now();let known=false,localWait=0;
 const window=():number=>known?Math.min(maximum,Math.max(claim,localWait)):claim,extended=():boolean=>window()>claim,remaining=():number=>Math.max(0,started+window()-now());
 const refresh=async():Promise<void>=>{
  if(!ports.localWaitMilliseconds||ports.signal?.aborted)return;
  let abort:(()=>void)|undefined;
  try{const value=await Promise.race([Promise.resolve().then(()=>ports.localWaitMilliseconds!()),new Promise<undefined>(resolve=>{abort=()=>resolve(undefined);ports.signal?.addEventListener("abort",abort,{once:true});})]);localWait=typeof value==="number"&&Number.isFinite(value)&&value>0?value:0;}catch{localWait=0;}finally{if(abort)ports.signal?.removeEventListener("abort",abort);}
 };
 const aborted=():boolean=>ports.signal?.aborted===true;
 const fallBack=(reason:string)=>{ports.report(offloadTextsV1(`beyondHost.fallback${suffix}`,{crate:ports.crate,reason,seconds:Math.ceil((now()-started)/1000)}));return{kind:"local" as const,reason:"beyond-host-local" as const,detail:reason};};
 const say=async():Promise<void>=>{
  const queue=await ports.queue().catch(()=>undefined);
  ports.report(offloadTextsV1(`beyondHost.waiting${suffix}`,{crate:ports.crate,queued:queue?.queued??"?",holders:queue?.holders===undefined||queue.holders.length===0?"?":queue.holders.join(", "),typical:queue?.typicalSeconds??"?",remaining:Math.ceil(remaining()/1000)}));
 };
 for(;;){
  if(aborted())return{kind:"local",reason:"cancelled",detail:""};
  if(remaining()<=0)return fallBack("queue-timeout");
  const timer=setInterval(()=>{void say();},progress);
  let outcome:T;
  try{outcome=await ports.attempt(remaining());}finally{clearInterval(timer);}
  if(outcome.kind==="done")return outcome;
  if(outcome.reason==="cancelled"||aborted())return{kind:"local",reason:"cancelled",detail:""};
  if(outcome.reason==="no-idle-machine"||outcome.reason==="queue-timeout")known=true;
  if(known)await refresh();
  if(aborted())return{kind:"local",reason:"cancelled",detail:""};
  if(!RETRYABLE.has(outcome.reason)&&!(outcome.reason==="queue-timeout"&&extended()))return fallBack(`${outcome.reason}${outcome.detail===""?"":` ${outcome.detail}`}`);
  if(remaining()<=retry)return fallBack(`${outcome.reason}${outcome.detail===""?"":` ${outcome.detail}`}`);
  await say();
  await sleep(retry,ports.signal);
 }
}
