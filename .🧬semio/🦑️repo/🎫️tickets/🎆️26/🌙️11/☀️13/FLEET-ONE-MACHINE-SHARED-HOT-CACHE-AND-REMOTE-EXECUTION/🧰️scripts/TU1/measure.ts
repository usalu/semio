import {limitsReadCrateV1,limitsCfgSetsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";
import {readRustSourceClosureV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
const root="/Users/ueli/Documents/semio";
for(const manifest of process.argv.slice(2)){
 const crate=limitsReadCrateV1(root,manifest);if(!crate){console.log(manifest,"unreadable");continue;}
 const set=limitsCfgSetsV1(crate.features)[0]!;
 for(const entry of crate.entries.filter(e=>e.kind==="lib"||e.kind==="lib-test")){
  const cfg=entry.kind==="lib"?set.cfg:[...set.cfg,"test"];
  const inputs=await readRustSourceClosureV1([entry.path],root,cfg,async p=>{try{return new Uint8Array(readFileSync(p));}catch{return null;}},{manifestDirectory:resolve(root,dirname(manifest)),generated:()=>undefined,compilerGenerated:()=>undefined} as any);
  console.log(crate.name,entry.kind,"files",inputs.length,"bytes",inputs.reduce((s,i)=>s+i.bytes,0),"lines",inputs.reduce((s,i)=>s+i.activeLines,0),"boundary",JSON.stringify(crate.boundary));
 }
}
