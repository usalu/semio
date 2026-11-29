const KEY=Symbol.for("semio.graph.inference-work-beat.v1"),cell=globalThis[KEY]??={count:0};

/** 🫀️ Counts one unit of work of the closure derivation of this process (called at every cooperative yield point of the inference); the count only grows, and the cell is shared by every copy of this module in the process. */
export function noteInferenceWorkV1(){cell.count++;}

/** 🧮️ The units of work this process finished so far. */
export function inferenceWorkV1(){return cell.count;}

/** 📡️ Samples the work counter into `emit({beats})` every `milliseconds` until the returned function stops it; the timer never keeps the process alive. A counter that stands still emits the same number, which the claim does not count as a beat. */
export function startWorkBeatV1({emit,milliseconds,read=inferenceWorkV1,timer=setInterval,stop=clearInterval}){
 const handle=timer(()=>{try{emit({beats:read()});}catch{}},milliseconds);
 handle?.unref?.();
 return()=>stop(handle);
}
