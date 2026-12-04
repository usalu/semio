/** 🌐️ Counts the AbortSignal objects alive after 2000 fetches per variant (own controller, withDeadline on one long-lived signal, composite AbortSignal.any per call), each variant twice. */
import {heapStats} from "bun:jsc";
import {withDeadline} from "../../../../../../../../🧰️framework/🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
const live=()=>{Bun.gc(true);return heapStats().objectTypeCounts.AbortSignal??0;};
using server=Bun.serve({port:0,fetch:()=>new Response("ok")});
const url=`http://127.0.0.1:${server.port}/`,outer=new AbortController();
for(const variant of ["own","deadline","any","own","deadline","any"]){
 const b=live();
 for(let i=0;i<2000;i++){
  if(variant==="own"){const c=new AbortController();await (await fetch(url,{signal:c.signal})).text();}
  else if(variant==="deadline")await withDeadline(10000,outer.signal,async s=>(await fetch(url,{signal:s})).text());
  else await (await fetch(url,{signal:AbortSignal.any([outer.signal,AbortSignal.timeout(10000)])})).text();
 }
 await Bun.sleep(50);
 console.log(variant,live()-b);
}
