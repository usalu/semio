import {limitsReadCrateV1,limitsMeasureCrateV1,limitsExcessV1} from "/home/deck/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";
const root="/home/deck/semio";
const base="✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
for(const m of ["📦️packages/🦀️rust/Cargo.toml","🔺️diff/📦️packages/🦀️rust/Cargo.toml"]){
 const crate=limitsReadCrateV1(root,base+m);
 if(!crate){console.log("no crate",m);continue;}
 const c=await limitsMeasureCrateV1(root,crate);
 if(c)for(const f of c.files)console.log(f.path.slice(-90),f.lines);console.log(crate.name,c?{files:c.physical.files.value,bytes:c.physical.bytes.value,excess:limitsExcessV1(crate,c),boundary:crate.boundary}:"unmeasured");
}
