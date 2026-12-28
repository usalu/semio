import {heapStats} from "bun:jsc";
const say=(k:string)=>{const h=heapStats(),m=process.memoryUsage();process.stderr.write(`PROBE ${k} ${JSON.stringify({rss:m.rss>>20,heapUsed:h.heapSize>>20,heapCapacity:h.heapCapacity>>20,extra:h.extraMemorySize>>20,objects:h.objectCount,top:Object.entries(h.objectTypeCounts).sort((a,b)=>b[1]-a[1]).slice(0,6)})}\n`);};
process.on("SIGUSR2",()=>{say("before");Bun.gc(true);say("after-gc");setTimeout(()=>{Bun.gc(true);say("after-gc-2");},1500);});
