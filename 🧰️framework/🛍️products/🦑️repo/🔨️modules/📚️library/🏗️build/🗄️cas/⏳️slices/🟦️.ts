/** 📏️ What a slicer measures: the longest stretch of work between two yields, how many yields there were. */
export type CasSlicerV1=Readonly<{turn():Promise<void>|undefined;longestMilliseconds():number;turns():number}>;

/** 🔌️ The clock and the yield of a slicer, injectable so a test runs on a counted clock and observes every slice. */
export type CasSlicerHooksV1=Readonly<{now?:()=>number;yieldTurn?:()=>Promise<void>;every?:number}>;

/** ⏳️ Cooperative slices for loops over every entry of a store (about 150 000): `turn()` costs next to nothing, looks at the clock every `every` (8) calls and, once `budgetMilliseconds` of work have passed since the last yield, answers a promise that settles on the next turn of the event loop, so requests, timers and the shutdown deadline are served between the slices. Use it as `await slicer.turn()` inside the loop; an `await` of an already settled promise never lets the loop run, which is what made a loop of 150 000 awaited lookups one stall of seconds.
 * @see ../../🌐️remote-cache/💾️store/🟦️.ts */
export function createCasSlicerV1(budgetMilliseconds:number,hooks:CasSlicerHooksV1={}):CasSlicerV1{
 const now=hooks.now??performance.now.bind(performance),every=Math.max(1,hooks.every??8),pause=hooks.yieldTurn??(()=>new Promise<void>(done=>{setImmediate(done);}));
 let calls=0,started=now(),longest=0,turns=0;
 return Object.freeze({
  turn():Promise<void>|undefined{
   if(++calls%every!==0)return undefined;
   const at=now(),spent=at-started;
   if(spent<budgetMilliseconds)return undefined;
   longest=Math.max(longest,spent);turns++;
   return pause().then(()=>{started=now();});
  },
  longestMilliseconds:()=>longest,
  turns:()=>turns
 });
}
