import {limitsReadCrateV1,limitsMeasureCrateV1,limitsExcessV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";
const root=process.cwd();
for(const m of process.argv.slice(2)){
 const c=limitsReadCrateV1(root,m);if(!c){console.log(m,"none");continue}
 const r=await limitsMeasureCrateV1(root,c);if(!r){console.log(m,"unmeasured");continue}
 console.log(c.name,JSON.stringify({...r.physical,lines:r.lines,excess:limitsExcessV1(c,r)}));
 console.log([...r.members].map(x=>x.replace(root+"/","")).join("\n"));
}
