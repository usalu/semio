/** 🧮️ Read only: how much memory the capacity gate leaves for one more unit on every machine, with the live rule on each machine's own last hour of samples: available - floor - charge for compressed and swapped memory - what grants have booked and not grown into. The lane for light requests is not counted, the last term is today's value of the published top grants, so it can be off in both directions; `bookedMegabytes` is what the gate counts (a booking nobody measured is already reduced there). Usage: bun room-for-units.ts [hours] */
import {readFileSync,readdirSync,existsSync} from "node:fs";
import {admissionHostV1,hostFloorMegabytesV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1 as P} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";
import {readSeriesV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts";
const B="/Users/Shared/semio-store/v1/origins/",now=Date.now(),hours=Number(process.argv[2]??1),M=2**20,ids=["host.memory.available","host.memory.compressed","host.swap.used"],q=(a:number[],p:number)=>[...a].sort((x,y)=>x-y)[Math.floor(p*(a.length-1))]!;
console.log("pressure charge",JSON.stringify((P as any).memory.pressureCharge));
for(const o of readdirSync(B).filter(n=>/^g1-m\d+$/u.test(n)&&existsSync(B+n+"/grants.json")).sort()){
 const g=JSON.parse(readFileSync(B+o+"/grants.json","utf8"));if(now-g.atMs>6e5)continue;
 const m:any=readSeriesV1({directory:B+o+"/metrics",fromMs:now-hours*36e5,toMs:now,ids}).metrics,last=(id:string)=>new Map(m[id].filter((r:any)=>r[3]>0).map((r:any)=>[Math.floor(r[0]/6e4),r[7]/M]));
 const [a,c,s]=ids.map(last) as Map<number,number>[],ungrown=g.top.reduce((n:number,r:any)=>n+Math.max(0,r.bookedMegabytes-(r.observedMegabytes??0)),0),room:number[]=[],charge:number[]=[];let floor=0;
 for(const [t,available] of a!){if(!c!.has(t)||!s!.has(t))continue;const host:any={version:1,platform:"darwin",pressure:"normal",cores:10,totalMegabytes:16384,availableMegabytes:Math.round(available),compressedMegabytes:c!.get(t)!,swapUsedMegabytes:s!.get(t)!,swapOutMegabytesPerSecond:0},judged=admissionHostV1(P,host);floor=hostFloorMegabytesV1(P,judged);charge.push(host.availableMegabytes-judged.availableMegabytes);room.push(judged.availableMegabytes-floor-ungrown);}
 console.log(o,"| available",Math.round(q([...a!.values()],.5)),"floor",floor,"charge",q(charge,.5),"booked not grown",ungrown,"| room median",Math.round(q(room,.5)),"best tenth",Math.round(q(room,.9)),"| minutes with 300 MB:",Math.round(100*room.filter(r=>r>=300).length/room.length)+" %","of",room.length);
}
