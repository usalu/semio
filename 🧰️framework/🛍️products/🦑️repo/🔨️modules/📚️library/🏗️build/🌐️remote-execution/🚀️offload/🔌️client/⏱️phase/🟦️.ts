/** ⏱️ Runs one phase of an offload under a time limit that really stops it: the work gets a signal that aborts when the time is spent or the build is cancelled, so the transport closes its requests; the phase ends at that moment even for work that ignores the signal. Answers the value, `timeout` or `cancelled`; a fault of the work itself is rethrown. A late value is passed to `discard` when supplied. */
export async function runBoundedOffloadPhaseV1<T>(run:(signal:AbortSignal)=>Promise<T>,input:Readonly<{cancelled:AbortSignal;milliseconds:number;discard?:(value:T)=>void}>):Promise<Readonly<{kind:"done";value:T}>|Readonly<{kind:"timeout"}>|Readonly<{kind:"cancelled"}>>{
 if(input.cancelled.aborted)return {kind:"cancelled"};
 const deadline=performance.now()+input.milliseconds;
 const controller=new AbortController(),stop=()=>controller.abort(),timer=setTimeout(stop,input.milliseconds);
 input.cancelled.addEventListener("abort",stop,{once:true});
 const ended=new Promise<"ended">(done=>{if(controller.signal.aborted)done("ended");else controller.signal.addEventListener("abort",()=>done("ended"),{once:true});});
 const work=(async()=>run(controller.signal))().then(value=>({value}),error=>({error}));
 try{
  const first=await Promise.race([work,ended]),over=():Readonly<{kind:"timeout"}>|Readonly<{kind:"cancelled"}>=>input.cancelled.aborted?{kind:"cancelled"}:{kind:"timeout"};
  if(first==="ended"||controller.signal.aborted||performance.now()>=deadline){
   stop();
   void work.then(result=>{if("value" in result)try{input.discard?.(result.value);}catch{}});
   return over();
  }
  if("error" in first)throw first.error;
  return {kind:"done",value:first.value};
 }finally{clearTimeout(timer);input.cancelled.removeEventListener("abort",stop);}
}
