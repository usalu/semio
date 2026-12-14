import type { GrantGrowthPortV1 } from "../../🟦️.ts";

type GrowthAnswerV1 = Awaited<ReturnType<GrantGrowthPortV1["acquire"]>>;
type GrowthStopV1 = "cancelled" | "timeout";

/** 🧷️ Waits for a supplementary booking and returns any grant that arrives after its owner has stopped waiting. */
export async function awaitGrantGrowthV1(
 signal:AbortSignal,
 timeoutMilliseconds:number,
 acquire:(signal:AbortSignal)=>Promise<GrowthAnswerV1>,
):Promise<GrowthAnswerV1>{
 if(signal.aborted)return {granted:false,reason:"cancelled"};
 const inner=new AbortController();
 let stop!:(reason:GrowthStopV1)=>void;
 const stopped=new Promise<GrowthAnswerV1>(resolve=>{
  stop=reason=>{resolve({granted:false,reason});inner.abort();};
 });
 const cancel=()=>stop("cancelled");
 signal.addEventListener("abort",cancel,{once:true});
 const timer=setTimeout(()=>stop("timeout"),timeoutMilliseconds);
 timer.unref?.();
 let pending:Promise<GrowthAnswerV1>|undefined,transferred=false;
 try{
  pending=acquire(inner.signal);
  const answer=await Promise.race([pending,stopped]);
  if(signal.aborted)return {granted:false,reason:"cancelled"};
  transferred=answer.granted;
  return answer;
 }finally{
  clearTimeout(timer);
  signal.removeEventListener("abort",cancel);
  if(!transferred)void pending?.then(answer=>{if(answer.granted)answer.release();}).catch(()=>undefined);
 }
}
