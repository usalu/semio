/** ⏱️ Runs one phase of an offload under a time limit that really stops it: the work gets a signal that aborts when the time is spent or the build is cancelled, so the transport closes its requests; the phase ends at that moment even for work that ignores the signal. Answers the value, `timeout` or `cancelled`; a fault of the work itself is rethrown. A late value is passed to `discard` when supplied. */
/** ⌛️ How a responsive budget is counted: every look at the clock credits the time since the last one, but never more than one step, so the time this process spends in its own synchronous work does not count against what it waits for. The budget is spent once the credit reaches `limitMilliseconds`, or once `wallMilliseconds` passed whatever the credit, so a phase never hangs. */
export function responsiveBudgetStepV1(state:Readonly<{creditMilliseconds:number;wallMilliseconds:number}>,elapsedMilliseconds:number,rules:Readonly<{limitMilliseconds:number;stepMilliseconds:number;wallMilliseconds:number}>):Readonly<{creditMilliseconds:number;wallMilliseconds:number;spent:boolean}>{
 const creditMilliseconds=state.creditMilliseconds+Math.min(elapsedMilliseconds,rules.stepMilliseconds),wallMilliseconds=state.wallMilliseconds+elapsedMilliseconds;
 return {creditMilliseconds,wallMilliseconds,spent:creditMilliseconds>=rules.limitMilliseconds||wallMilliseconds>=rules.wallMilliseconds};
}

/** ⏱️ Runs one phase within its own budget: `milliseconds` of wall time, or with `responsive` of responsive time (see `responsiveBudgetStepV1`). A budget that is no number is refused, never read as one millisecond. */
export async function runBoundedOffloadPhaseV1<T>(run:(signal:AbortSignal)=>Promise<T>,input:Readonly<{cancelled:AbortSignal;milliseconds:number;discard?:(value:T)=>void;responsive?:Readonly<{stepMilliseconds:number;wallMilliseconds:number}>}>):Promise<Readonly<{kind:"done";value:T}>|Readonly<{kind:"timeout"}>|Readonly<{kind:"cancelled"}>>{
 if(Number.isNaN(input.milliseconds))throw new RangeError("offload phase budget is not a number");
 if(input.cancelled.aborted)return {kind:"cancelled"};
 const deadline=input.responsive===undefined?performance.now()+input.milliseconds:Infinity;
 const controller=new AbortController(),stop=()=>controller.abort();
 let timer:ReturnType<typeof setTimeout>;
 if(input.responsive===undefined)timer=setTimeout(stop,input.milliseconds);
 else{
  const rules={limitMilliseconds:input.milliseconds,...input.responsive};
  let state={creditMilliseconds:0,wallMilliseconds:0},seen=performance.now();
  const look=():void=>{const at=performance.now(),next=responsiveBudgetStepV1(state,at-seen,rules);seen=at;state=next;if(next.spent)stop();else timer=setTimeout(look,rules.stepMilliseconds);};
  timer=setTimeout(look,Math.min(rules.stepMilliseconds,rules.limitMilliseconds));
 }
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
