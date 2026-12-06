import {appendFileSync,writeFileSync} from "node:fs";
import {asynchronousLimitsInventoryV1} from "/Users/ueli/semio-wave-sp/1205/TU2/ov/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/📁️inventory/🟦️.ts";
import {limitsMeasureCrateV1,limitsReadCrateV1,limitsWorstUnitV1} from "/Users/ueli/semio-wave-sp/1205/TU2/ov/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";
import policy from "/Users/ueli/semio-wave-sp/1205/TU2/ov/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🔣️.json" with {type:"json"};
const root=process.argv[2]!,out=process.argv[3]!;
writeFileSync(out,"");
const inventory=await asynchronousLimitsInventoryV1(root,policy.roots,policy);
console.error("manifests",inventory.manifests.length,"files",inventory.files.length);
let done=0;
for(const manifest of inventory.manifests){
 const crate=limitsReadCrateV1(root,manifest);
 if(crate===undefined)continue;
 let closure;try{closure=await limitsMeasureCrateV1(root,crate);}catch(error){appendFileSync(out,JSON.stringify({crate:crate.name,manifest,error:String((error as Error).message??error).slice(0,200)})+"\n");continue;}
 if(closure===undefined){appendFileSync(out,JSON.stringify({crate:crate.name,manifest,unmeasured:true})+"\n");continue;}
 const row:Record<string,unknown>={crate:crate.name,manifest};
 for(const axis of ["files","bytes","lines"] as const){
  const worst=limitsWorstUnitV1(closure,axis);
  if(worst!==undefined)row[axis]={value:worst.peak.value,limit:worst.limit,bp:Math.round(worst.peak.value*10000/worst.limit),over:worst.over,unit:worst.peak.entry,kind:worst.unit.kind,target:worst.unit.target,set:worst.peak.set};
 }
 appendFileSync(out,JSON.stringify(row)+"\n");
 if(++done%100===0)console.error("measured",done);
}
console.error("done",done);
