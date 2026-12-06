import{ownersOfAdmissionMemoV1,readAdmissionMemoV1}from"../../🟦️.ts";
import{readFileSync}from"node:fs";

const path=process.argv[2]!,scope="s".repeat(64),megabytes=(bytes:number)=>Math.round(bytes/1048576*10)/10;
const baseline=process.resourceUsage().maxRSS/1024;
let owners=0,rows=0,peak=baseline;const sample=setInterval(()=>{peak=Math.max(peak,process.memoryUsage().rss/1048576);},10);
const memo=await readAdmissionMemoV1(path,scope,()=>true);
const observations=memo?.observations.length??-1;
for await(const owner of ownersOfAdmissionMemoV1(memo!)){owners++;rows+=owner.rows.length;}
clearInterval(sample);Bun.gc(true);
const usage=process.memoryUsage();
process.stdout.write(JSON.stringify({observations,owners,rows,baselineMegabytes:Math.round(baseline),peakMegabytes:Math.round(Math.max(peak,process.resourceUsage().maxRSS/1024)),retainedMegabytes:megabytes(usage.heapUsed+usage.external),fileMegabytes:megabytes(readFileSync(path).length)}));
