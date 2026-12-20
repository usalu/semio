import {limitsReadCrateV1,limitsMeasureCrateV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";
const root="/Users/ueli/Documents/semio";
for(const m of process.argv.slice(2)){const c=limitsReadCrateV1(root,m,{kinds:(process.env.KINDS??"lib,bin,build").split(",") as any});if(!c){console.log(m,"unreadable");continue;}
const k=await limitsMeasureCrateV1(root,c,{kinds:(process.env.KINDS??"lib,bin,build").split(",") as any});if(process.env.LIST)for(const f of k!.files)console.log("  ",f.path,require("fs").statSync(f.path).size);console.log(c.name,"files",k?.physical.files.value+"/"+c.boundary.maxSourceFiles,"bytes",k?.physical.bytes.value+"/"+c.boundary.maxSourceBytes,"lines",k?.lines);}
