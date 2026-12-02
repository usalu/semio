import {readdirSync} from "node:fs";
import {join} from "node:path";
import {heapStats} from "bun:jsc";
const pick=(base:string,suffix:string):string=>{const name=readdirSync(base).find(row=>row.endsWith(suffix));if(!name)throw Error(base+suffix);return join(base,name);};
let at=process.env.H441_BASE??"/Users/ueli/Documents/semio";for(const part of ["framework","products","repo","modules","library","build","cas","pins"])at=pick(at,part);
const m=await import(pick(at,".ts"));
const mem=(label:string)=>{Bun.gc(true);const h=heapStats(),u=process.memoryUsage();console.log(label.padEnd(10),"heap",(h.heapSize/1048576).toFixed(0),"MB extra",(h.extraMemorySize/1048576).toFixed(0),"rss",(u.rss/1048576).toFixed(0));};
mem("start");
for(let round=0;round<3;round++){const began=Date.now(),leases=await m.readCasTransientsV1(process.env.H441_CAS!);console.log("read",leases.size,"digests",Date.now()-began,"ms");mem("after"+round);}
