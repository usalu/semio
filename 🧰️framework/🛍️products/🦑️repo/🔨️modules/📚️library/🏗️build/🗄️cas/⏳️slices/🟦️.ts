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

/** 🔀️ Sorts `rows` into a new array without ever holding the event loop for longer than a slice: runs of `run` (2048) rows are sorted one after the other, then merged pairwise, and `turn()` is called inside every run and every merge. The order is the one of `Array.prototype.sort` (stable); `Array.prototype.sort` of 300 000 rows is one stall of seconds, which kept the cache server from answering its health probe.
 * @see ../../🌐️remote-cache/💾️store/🟦️.ts */
export async function sortSlicedV1<Row>(rows:readonly Row[],compare:(left:Row,right:Row)=>number,slicer:CasSlicerV1,run:number=2048):Promise<Row[]>{
 let runs:Row[][]=[];
 for(let at=0;at<rows.length;at+=run){runs.push(rows.slice(at,at+run).sort(compare));await slicer.turn();}
 while(runs.length>1){
  const next:Row[][]=[];
  for(let at=0;at<runs.length;at+=2){
   const left=runs[at]!,right=runs[at+1];
   if(right===undefined){next.push(left);continue;}
   const merged:Row[]=new Array<Row>(left.length+right.length);let first=0,second=0,written=0;
   while(first<left.length&&second<right.length){merged[written++]=compare(left[first]!,right[second]!)<=0?left[first++]!:right[second++]!;if((written&255)===0)await slicer.turn();}
   while(first<left.length){merged[written++]=left[first++]!;if((written&255)===0)await slicer.turn();}
   while(second<right.length){merged[written++]=right[second++]!;if((written&255)===0)await slicer.turn();}
   next.push(merged);await slicer.turn();
  }
  runs=next;
 }
 return runs[0]??[];
}
