import {readdirSync} from "node:fs";
import {join} from "node:path";
import {heapStats} from "bun:jsc";
const pick=(base:string,suffix:string):string=>{const name=readdirSync(base).find(row=>row.endsWith(suffix));if(!name)throw Error(base+suffix);return join(base,name);};
let at=process.env.H441_BASE??"/Users/ueli/Documents/semio";for(const part of ["framework","products","repo","modules","library","build","remote-cache","store"])at=pick(at,part);
const {RemoteCacheStoreV1}=await import(pick(at,".ts"));
const label=process.env.H441_LABEL??"scan",gc=()=>{Bun.gc(true);return heapStats().heapSize;};
let peak=0;const watch=setInterval(()=>{peak=Math.max(peak,heapStats().heapSize);},200);
const foot=()=>Bun.spawnSync(["footprint","-p",String(process.pid)]).stdout.toString().match(/phys_footprint: (.*)/)?.[1]??"?";
const began=Date.now();
const store=await RemoteCacheStoreV1.open({directory:process.env.H441_INDEX!,maximumBytes:2**44,maximumEntryBytes:2**30,maximumAgeMilliseconds:36500*86400000,startupScan:"await",sliceMilliseconds:10});
console.log(label,"opened",Math.round((Date.now()-began)/1000),"s entries",store.usage().entries,"slotted",store.usage().slotted);
console.log(label,"after open+gc heap",(gc()/1048576).toFixed(0),"MB peak during",(peak/1048576).toFixed(0),"MB footprint",foot());
for(let round=1;round<=3;round++){peak=0;const t=Date.now();await store.refresh(32);console.log(label,"refresh",round,Math.round((Date.now()-t)/1000),"s peak heap",(peak/1048576).toFixed(0),"MB after gc",(gc()/1048576).toFixed(0),"MB footprint",foot());}
clearInterval(watch);await store.close();process.exit(0);
