import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** ⏱️ The numbers of the slice, as authored in `./🧬️schema/🔣️.json`. */
export const CAS_SLICE_POLICY_V1:Readonly<{sliceMilliseconds:number}>=Object.freeze({...schema.definitions.Policy.const});

/** ⏱️ What a sliced run needs from the world: the clock in milliseconds, the turn of the event loop and a signal that stops it. */
export type CasSlicePortsV1=Readonly<{now():number;turn():Promise<void>;signal?:AbortSignal}>;

/** 🌐️ The real clock and the real turn of the event loop. */
export const CAS_SLICE_PORTS_V1:CasSlicePortsV1=Object.freeze({now:()=>performance.now(),turn:()=>new Promise<void>(resume=>setImmediate(resume))});

/** ⏱️ Runs `step` over `items` in slices: after every step whose slice reached `sliceMilliseconds` it gives the event loop a turn and starts the next slice; returns the turns it gave. A step is never cut, the signal is looked at before every step.
 * @see ./🧪️tests/🐍️.py */
export async function runCasSlicedV1<T>(items:Iterable<T>,step:(item:T)=>void,ports:CasSlicePortsV1=CAS_SLICE_PORTS_V1,policy:Readonly<{sliceMilliseconds:number}>=CAS_SLICE_POLICY_V1):Promise<number>{
 let turns=0,began=ports.now();
 for(const item of items){
  ports.signal?.throwIfAborted();
  step(item);
  if(ports.now()-began>=policy.sliceMilliseconds){await ports.turn();turns++;began=ports.now();}
 }
 return turns;
}
