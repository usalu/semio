import {startSamplingProfiler,samplingProfilerStackTraces,heapStats} from "bun:jsc";
startSamplingProfiler();
const busy=(ms:number)=>{const end=Date.now()+ms;let x=0;while(Date.now()<end){x+=Math.sqrt(x+1);}return x;};
const size=()=>{const t=(samplingProfilerStackTraces() as any).traces??[];return t.length;};
for(let round=0;round<6;round++){
 busy(2000);
 const first=size(),second=size();
 Bun.gc(true);
 console.log("round",round,"traces after busy 2s:",first,"immediately again:",second,"heap MB",(heapStats().heapSize/1048576).toFixed(0),"rss MB",(process.memoryUsage().rss/1048576).toFixed(0));
}
