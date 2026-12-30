/** ⏯️ Long synchronous work as steps: one implementation, run to its end at once or with pauses in which the event loop can take a signal. */

/** 🚰️ Runs stepped work to its end without pausing. */
export function drainV1<Value>(steps:Generator<unknown,Value>):Value{
 for(;;){const step=steps.next();if(step.done)return step.value;}
}

/** 🫁️ Runs stepped work and, every `every` milliseconds of it, gives the event loop a turn, so a signal handler runs; a cancellation then ends the work with the signal's reason. */
export async function drainYieldingV1<Value>(steps:Generator<unknown,Value>,signal?:AbortSignal,every:number=50):Promise<Value>{
 let since=performance.now();
 for(;;){
  const step=steps.next();
  if(step.done)return step.value;
  if(performance.now()-since<every)continue;
  await new Promise<void>(done=>setTimeout(done,0));
  signal?.throwIfAborted();
  since=performance.now();
 }
}
