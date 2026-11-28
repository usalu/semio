import {readAdmissionMemoV1,ownersOfAdmissionMemoV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🧠️admission-memo/🟦️.ts";
import {observationsHoldWithinRoundV1,withObservationRoundV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🟨️.mjs";
const heap=()=>Math.round(process.memoryUsage().heapUsed/1048576);
const memo=await readAdmissionMemoV1(process.argv[2]!,process.argv[3]!,()=>true);if(!memo)throw Error("no memo");
const entries:any[]=[];for await(const e of ownersOfAdmissionMemoV1(memo))entries.push(e);
entries.sort((a,b)=>b.rows.length-a.rows.length);
const chunk=Number(process.argv[4]),count=Number(process.argv[5]??4),out:any[]=[];
Bun.gc(true);const base=heap();let peak=base;const timer=setInterval(()=>{peak=Math.max(peak,heap());},5);
await withObservationRoundV1(async()=>{
 for(const entry of entries.slice(0,count)){
  const started=performance.now();let reports=0;
  const ok=await observationsHoldWithinRoundV1(entry.rows,64,undefined,undefined,()=>{reports++;},()=>true,chunk);
  out.push({owner:entry.suffix.split("\0")[0],refs:entry.rows.length,ok,ms:Math.round(performance.now()-started),reports});
 }
});
clearInterval(timer);
console.log(JSON.stringify({chunk,baseHeapMB:base,peakHeapMB:peak,auxPeakMB:peak-base,out}));
process.exit(0);
