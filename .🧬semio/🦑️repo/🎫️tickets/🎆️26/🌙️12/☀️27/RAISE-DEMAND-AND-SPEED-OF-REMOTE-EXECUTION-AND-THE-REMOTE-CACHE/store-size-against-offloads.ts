import {readdirSync,existsSync} from "node:fs";
import {readSeriesV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts";
const B="/Users/Shared/semio-store/v1/origins/",now=Date.now(),ids=["cache.remote.ac.hit","cache.remote.ac.miss","build.units.restored.fleet","exec.offload.out","exec.decline.infrastructure"],t=new Map<number,number[]>();
for(const o of readdirSync(B).filter(n=>/^g1-(m\d+|server)$/u.test(n)&&existsSync(B+n+"/metrics"))){let m:any;try{m=readSeriesV1({directory:B+o+"/metrics",fromMs:now-16*36e5,toMs:now,ids}).metrics;}catch{continue;}
 ids.forEach((id,i)=>{for(const r of m[id]??[]){const h=Math.floor(r[0]/36e5);(t.get(h)??t.set(h,ids.map(()=>0)).get(h)!)[i]!+=r[6];}});}
for(const [h,v] of [...t].sort((a,b)=>a[0]-b[0]))console.log(new Date(h*36e5).toString().slice(8,18),v.map(x=>Math.round(x)).join("\t"));
