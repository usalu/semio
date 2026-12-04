/** 🔬️ Measures what per-turn abort listeners and AbortSignal.any composites on one long-lived signal leave alive after GC: functions, arrays, abort signals per turn, and the time per turn (a signal's listener list is scanned on every add). */
import {heapStats} from "bun:jsc";
const turns=Number(process.argv[3]??20_000),mode=process.argv[2]??"listener";
const live=new AbortController();
const count=():Record<string,number>=>{Bun.gc(true);const types=heapStats().objectTypeCounts as Record<string,number>;return {functions:types.Function??0,arrays:types.Array??0,signals:types.AbortSignal??0};};
const before=count(),started=performance.now();
for(let index=0;index<turns;index++){
 const payload=new Array(8).fill(index);
 if(mode==="listener")live.signal.addEventListener("abort",()=>{payload.length=0;},{once:true});
 else if(mode==="removed"){const stop=():void=>{payload.length=0;};live.signal.addEventListener("abort",stop,{once:true});live.signal.removeEventListener("abort",stop);}
 else if(mode==="any")AbortSignal.any([live.signal,AbortSignal.timeout(60_000)]);
 else if(mode==="any-listened"){const both=AbortSignal.any([live.signal,AbortSignal.timeout(60_000)]),stop=():void=>{payload.length=0;};both.addEventListener("abort",stop);both.removeEventListener("abort",stop);}
}
const elapsed=performance.now()-started;
await Bun.sleep(10);
const after=count();
console.log(JSON.stringify({mode,turns,microsecondsPerTurn:+((elapsed*1000)/turns).toFixed(1),retainedPerTurn:Object.fromEntries(Object.keys(after).map(key=>[key,+((after[key]!-before[key]!)/turns).toFixed(2)]))}));
