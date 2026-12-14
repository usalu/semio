import policy from "./🔣️.json" with {type:"json"};

/** ⏱️ How a bounded run orders and times its areas. */
export type CacheWithinStageV1=Readonly<{id:string}>;
export type CacheWithinOutcomeV1=Readonly<{id:string;outcome:"done"|"cut"|"skipped";milliseconds:number;freedBytes:number}>;
export type CacheWithinRequestV1=Readonly<{stages:readonly CacheWithinStageV1[];withinMilliseconds:number;targetBytes:number;rates?:Readonly<Record<string,number>>;marginMilliseconds?:number;now:()=>number;freed:()=>number;signal?:AbortSignal;run:(id:string,signal:AbortSignal)=>Promise<void>}>;

/** 📈️ The stages best first: the highest known freed bytes per second, an unknown rate after every known one, ties in the order given (stable, so every implementation orders the same).
 * @see ./🔣️.json */
export function orderCacheWithinStagesV1(stages:readonly CacheWithinStageV1[],rates:Readonly<Record<string,number>>=policy.rates):readonly CacheWithinStageV1[]{
 return stages.map((stage,index)=>({stage,index,rate:rates[stage.id]??0})).sort((left,right)=>right.rate-left.rate||left.index-right.index).map(row=>row.stage);
}

/** ⏳️ The share of the time that is left for the next stage: an equal part of what remains, so an area that finishes early hands its time to the later ones and a slow one is cut at its own share. */
export function cacheWithinShareV1(remainingMilliseconds:number,remainingStages:number):number{
 return remainingStages<=0?0:Math.max(0,Math.floor(remainingMilliseconds/remainingStages));
}

/** 🏃️ Runs the stages best first, each with its own time share and signal, removes as it goes (a stage frees what it frees before the next one starts), stops as soon as the target is met and leaves the remainder to the next run. A stage that outlives its share is cut (its signal aborts) and the run goes on; the abort of the caller's signal ends the run. */
export async function runCacheWithinV1(request:CacheWithinRequestV1):Promise<readonly CacheWithinOutcomeV1[]>{
 const ordered=orderCacheWithinStagesV1(request.stages,request.rates),margin=request.marginMilliseconds??policy.marginMilliseconds,start=request.now(),end=start+Math.max(0,request.withinMilliseconds-margin),base=request.freed(),outcomes:CacheWithinOutcomeV1[]=[];
 for(let at=0;at<ordered.length;at++){
  const stage=ordered[at]!;
  request.signal?.throwIfAborted();
  const began=request.now(),met=request.freed()-base>=request.targetBytes,share=cacheWithinShareV1(end-began,ordered.length-at);
  if(met||share<=0){outcomes.push({id:stage.id,outcome:"skipped",milliseconds:0,freedBytes:0});continue;}
  const before=request.freed(),controller=new AbortController(),timer=setTimeout(()=>{controller.abort();},share),relay=()=>{controller.abort();};
  request.signal?.addEventListener("abort",relay,{once:true});
  let cut=false;
  try{await request.run(stage.id,controller.signal);}
  catch(error){if(request.signal?.aborted)throw error;if(!controller.signal.aborted)throw error;cut=true;}
  finally{clearTimeout(timer);request.signal?.removeEventListener("abort",relay);}
  outcomes.push({id:stage.id,outcome:cut||controller.signal.aborted?"cut":"done",milliseconds:request.now()-began,freedBytes:request.freed()-before});
 }
 return outcomes;
}
