/** 📅️ The cache, compile and sending counts of every machine for 24 hours, from the metric rings of the fleet store. Read only. Usage: bun fleet-day.ts <output.json> [<end, ISO time>] */
import {readdirSync} from "node:fs";
const {readSeriesV1}=await import("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts");
const {pointShareV1}=await import("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🪟️windows/🟦️.ts");
const ids=["cache.remote.ac.hit","cache.remote.ac.miss","cache.remote.ac.miss.new","cache.remote.ac.miss.evicted","cache.remote.ac.miss.stale","cache.remote.ac.put","cache.remote.cas.hit","cache.remote.cas.miss","cache.refused.timeout","cache.refused.full","cache.refused.unauthorized","cache.refused.busy","cache.refused.unreachable","cache.remote.refused","build.units.compiled","build.units.restored.fleet","build.units.restored.local","build.units.stored","exec.offload.out","exec.offload.fellback"];
const now=process.argv[3]?Date.parse(process.argv[3]):Math.floor(Date.now()/3600000)*3600000,from=now-24*3600000,base="/Users/Shared/semio-store/v1/origins";
const out:any={from,to:now,origins:{}};
for(const o of readdirSync(base).sort()){
 try{const s=readSeriesV1({directory:`${base}/${o}/metrics`,fromMs:from,toMs:now,ids});const r:any={},cov=new Set<number>();
 for(const id of ids){const h=new Array(24).fill(0);for(const p of s.metrics[id]??[])for(let i=0;i<24;i++){h[i]+=pointShareV1(p,from+i*3600000,from+(i+1)*3600000);}r[id]=h.map(Math.round);}
 r.points=(s.metrics["cache.remote.ac.miss"]??[]).length;out.origins[o]=r;}catch(e){out.origins[o]={error:String(e).slice(0,100)}}
}
await Bun.write(process.argv[2],JSON.stringify(out));
