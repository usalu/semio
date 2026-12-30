import {existsSync,readdirSync} from "node:fs";
import {readSeriesV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts";
const B="/Users/Shared/semio-store/v1/origins/",now=Date.now(),day=new Date();day.setHours(8,0,0,0);const from=day.getTime(),ids=["exec.offload.in","exec.offload.out","exec.offload.fellback","exec.decline.queue-timeout","exec.decline.no-idle-machine","build.units.compiled"],tot:Record<string,number>={},hour:Record<string,Record<string,number>>={};
for(const o of readdirSync(B).filter(n=>/^g1-(m\d+|server)$/u.test(n)&&existsSync(B+n+"/metrics")).sort()){let m:any;try{m=readSeriesV1({directory:B+o+"/metrics",fromMs:from,toMs:now,ids}).metrics;}catch{continue;}
 const s=ids.map(id=>Math.round((m[id]??[]).reduce((a:number,r:any)=>a+r[6],0)));for(const id of ids)for(const r of m[id]??[]){const h=new Date(r[0]).getHours();(hour[h]??={})[id]=((hour[h]??={})[id]??0)+r[6];}
 if(s.some(Boolean))console.log(o,ids.map((id,i)=>id.replace(/exec\.|build\.units\./u,"")+" "+s[i]).join(", "));ids.forEach((id,i)=>tot[id]=(tot[id]??0)+s[i]!);}
console.log(tot);for(const [h,v] of Object.entries(hour))console.log(h,ids.map(i=>Math.round(v[i]??0)).join(" "));
