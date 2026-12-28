/** 🧠️ Loads the lease table of a store the way the cache server does when it reclaims orphans (read-only) and counts what the process holds during and after.
 * Usage: bun lease-table-memory.ts <checkout root> <store root> */
import {join} from "node:path";
import {heapStats} from "bun:jsc";
const [root,store]=[process.argv[2]!,process.argv[3]!],pins=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/📌️pins/🟦️.ts"));
const say=(what:string)=>{const s=heapStats(),t=s.objectTypeCounts as Record<string,number>;console.log(what.padEnd(26),"heap MB",s.heapSize>>20,"rss MB",process.memoryUsage.rss()>>20,"objects",s.objectCount,"strings",t.string,"Map",t.Map,"Object",t.Object,JSON.stringify(pins.casTransientsWorkV1(store)));};
Bun.gc(true);say("start");
let peak=0;const watch=setInterval(()=>{peak=Math.max(peak,process.memoryUsage.rss());},50),began=performance.now(),leases=await pins.readCasTransientsV1(store);
clearInterval(watch);say(`loaded ${Math.round(performance.now()-began)} ms`);console.log("peak rss MB",peak>>20,"digests",leases.size);
Bun.gc(true);say("after a full collection");
pins.dropCasTransientsCacheV1(store);Bun.gc(true);say("dropped");
