import{judgeDiskV1,diskTextV1,recoverDiskV1,type DiskFactsV1,type DiskLanguageV1,type DiskWriterV1,DISK_RECOVERY_POLICY_V1}from"../🟦️.ts";
import{formatDiskBytesV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";

/** 🌊️ What one tick of the watermark did: nothing to do (`idle`), too soon after the last run (`waiting`), a run still going (`running`), the volume is back above its reserve (`recovered`), the registry freed what it could and the volume is still short (`short`), or the recovery failed (`failed`). */
export type DiskWatermarkOutcomeV1="idle"|"waiting"|"running"|"recovered"|"short"|"failed";

/** 🌊️ Frees space before it runs out: a tick measures the volume and, when it holds less than the reserve of the single disk budget (`judgeDiskV1` with no need, the same reserve the host store and the build admission use), runs the recovery of the registry in its priority order (derivable artefacts, run records and closed-ticket output first, the least recently used cache objects of the host store later, so the cap and reserve of the store are the only budget). Every writer decides by itself what it may touch: an open ticket, a live run, a held folder or a writer that cannot be read is never removed. At most one recovery runs; a run that outlives twice its deadline is abandoned and the next tick starts afresh; after a run that stayed short the next one waits for the cooldown, so a volume nothing can relieve is not scanned again and again.
 * @see ./🧪️tests/🟦️.ts */
export function createDiskWatermarkV1(input:Readonly<{facts():DiskFactsV1|undefined;writers():readonly DiskWriterV1[]|Promise<readonly DiskWriterV1[]>;now?:()=>number;report?(line:string):void;signal?:AbortSignal;language?:DiskLanguageV1;recover?:typeof recoverDiskV1}>):Readonly<{tick():Promise<DiskWatermarkOutcomeV1>}>{
 const now=input.now??Date.now,policy=DISK_RECOVERY_POLICY_V1.watermark,language=input.language??"both",recover=input.recover??recoverDiskV1,say=(key:string,values:Record<string,string|number>)=>input.report?.(diskTextV1(key,language,values));
 let running:Readonly<{since:number;abort:AbortController}>|undefined,last:Readonly<{at:number;outcome:DiskWatermarkOutcomeV1}>|undefined;
 return Object.freeze({async tick():Promise<DiskWatermarkOutcomeV1>{
  const at=now();
  if(running!==undefined){
   if(at-running.since<policy.deadlineMilliseconds*2)return"running";
   running.abort.abort(new Error("abandoned"));
   say("watermark.abandoned",{seconds:Math.round((at-running.since)/1000)});
   running=undefined;
  }
  const facts=input.facts(),judged=judgeDiskV1(facts,0);
  if(facts===undefined||judged.action==="allow"||judged.action==="fixed-shares")return"idle";
  if(last!==undefined&&at-last.at<(last.outcome==="short"||last.outcome==="failed"?policy.cooldownMilliseconds:policy.intervalMilliseconds))return"waiting";
  const abort=new AbortController(),mine={since:at,abort},link=()=>abort.abort(input.signal?.reason);
  input.signal?.addEventListener("abort",link,{once:true});
  running=mine;
  const values={partition:facts.partition,free:formatDiskBytesV1(facts.freeBytes),target:formatDiskBytesV1(judged.targetFreeBytes)};
  let outcome:DiskWatermarkOutcomeV1;
  try{
   say("watermark.start",values);
   const result=await recover({facts:input.facts,needBytes:0,writers:await input.writers(),language,...input.report===undefined?{}:{report:input.report},signal:abort.signal,budgetMilliseconds:policy.deadlineMilliseconds});
   const after=result.facts;
   outcome=result.verdict==="admit"&&(after?.freeBytes??facts.freeBytes)>=judged.targetFreeBytes?"recovered":"short";
   const shown={...values,free:formatDiskBytesV1(after?.freeBytes??facts.freeBytes)};if(outcome==="recovered")say("watermark.done",shown);else say("watermark.short",{...shown,minutes:Math.round(policy.cooldownMilliseconds/60000)});
  }catch(error){
   if(input.signal?.aborted===true)throw error;
   outcome="failed";
   say("watermark.failed",{message:String((error as Error)?.message??error).slice(0,200)});
  }finally{input.signal?.removeEventListener("abort",link);if(running===mine)running=undefined;}
  if(running===undefined||running===mine)last={at:now(),outcome};
  return outcome;
 }});
}
