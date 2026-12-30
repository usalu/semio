/** 📋️ Lists the source files the compiler admission counts for each given manifest, with active lines, bytes and modification time. */
import {statSync} from "node:fs";
import {dirname,join,relative,resolve} from "node:path";
import {limitsMeasureCrateV1,limitsReadCrateV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";

const root=resolve(import.meta.dir,"../../../../../../..");
for(const manifest of process.argv.slice(2)){
 const crate=limitsReadCrateV1(root,manifest)!,closure=await limitsMeasureCrateV1(root,crate,{kinds:["lib","bin","build"],deferCompilerGenerated:false}) as any,base=dirname(dirname(dirname(manifest)));
 console.log(`== ${crate.name} lines ${closure.lines} bytes ${closure.physical.bytes.value} ${base}`);
 for(const file of closure.files){const stat=statSync(join(root,file.path));console.log(`${file.lines} ${stat.size} ${stat.mtime.toISOString().slice(5,16)} ${relative(base,file.path)}`);}
}
