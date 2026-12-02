import buildPolicy from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import {readHostCapacityPolicyV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {defaultHostWardenPortsV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
const hostPolicy=readHostCapacityPolicyV1((buildPolicy as any).hostCapacity),ports=defaultHostWardenPortsV1({hostPolicy,directory:"/tmp/h424-prof",observe:true});
for(let i=0;i<4;i++){
 let t=performance.now();const h=await ports.sample();const a=performance.now()-t;
 t=performance.now();const rows=await ports.table();const b=performance.now()-t;
 console.log(`sample ${a.toFixed(0)}ms table ${b.toFixed(0)}ms rows ${rows.length}`);
}
