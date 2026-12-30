/** 🚫️ Read only: refused cache requests of every machine by cause in a window, from the machines' own metrics rings. Usage: bun refused-by-machine.ts <HH:MM> <HH:MM> */
import {existsSync,readdirSync} from "node:fs";
import {readSeriesV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts";
const B="/Users/Shared/semio-store/v1/origins/",at=(text:string)=>{const d=new Date(),[h,m]=text.split(":").map(Number);d.setHours(h!,m!,0,0);return d.getTime();};
const [from,to]=[at(process.argv[2]!),at(process.argv[3]!)],ids=["cache.refused.timeout","cache.refused.unreachable","cache.refused.busy","cache.refused.healing","cache.remote.ac.hit","cache.remote.ac.miss","cache.remote.cas.hit","cache.remote.cas.miss"];
const total=ids.map(()=>0);
for(const origin of readdirSync(B).filter(name=>/^g1-(m\d+|server)$/u.test(name)&&existsSync(B+name+"/metrics"))){
 let got:Readonly<Record<string,readonly (readonly number[])[]>>;
 try{got=readSeriesV1({directory:B+origin+"/metrics",fromMs:from,toMs:to,ids}).metrics;}catch(error){console.log(origin,"NO SUCH COUNTERS",String(error).slice(0,60));continue;}
 const sums=ids.map((id,at)=>{const sum=(got[id]??[]).filter(row=>row[0]!>=from&&row[0]!<to).reduce((all,row)=>all+row[6]!,0);total[at]!+=sum;return sum;});
 if(sums.some(value=>value>0))console.log(origin,ids.map((id,at)=>id.replace("cache.","").replace("remote.","")+" "+sums[at]).join(" | "));
}
console.log("ALL",ids.map((id,at)=>id.replace("cache.","").replace("remote.","")+" "+total[at]).join(" | "));
