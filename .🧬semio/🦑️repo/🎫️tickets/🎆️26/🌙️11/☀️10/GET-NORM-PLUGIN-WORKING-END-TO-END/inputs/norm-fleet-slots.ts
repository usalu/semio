import {fleetIdleSlotsV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts";
const capacities=[1792,2330,4096];
const slots=await Promise.all(capacities.map(peakMegabytes=>fleetIdleSlotsV1(process.env,{peakMegabytes})));
console.log(capacities.map((memory,index)=>({memory,slots:slots[index]})));
