import {appendFileSync} from "node:fs";
import {heapStats} from "bun:jsc";
const out=process.env.SEMIO_MEMPROF_DIR;
if(out&&process.argv.some(argument=>argument.includes("playground"))){
 const file=`${out}/${process.pid}.jsonl`,started=Date.now();let tick=0;
 const timer=setInterval(()=>{
  tick++;const usage=process.memoryUsage(),row:Record<string,unknown>={t:Math.round((Date.now()-started)/1000),rssMb:Math.round(usage.rss/1048576),heapUsedMb:Math.round(usage.heapUsed/1048576),externalMb:Math.round(usage.external/1048576),arrayBuffersMb:Math.round(usage.arrayBuffers/1048576)};
  if(tick%6===0){const stats=heapStats();row.objectCount=stats.objectCount;row.extraMemoryMb=Math.round(stats.extraMemorySize/1048576);row.top=Object.entries(stats.objectTypeCounts).sort((a,b)=>b[1]-a[1]).slice(0,12);}
  appendFileSync(file,JSON.stringify(row)+"\n");
 },5000);
 timer.unref();
}
