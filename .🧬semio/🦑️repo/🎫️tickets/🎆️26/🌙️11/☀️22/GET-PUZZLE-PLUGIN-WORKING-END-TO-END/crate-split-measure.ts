import {limitsReadCrateV1,limitsMeasureCrateV1,limitsCfgSetsV1} from "/home/deck/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";
import {readRustSourceClosureV1} from "/home/deck/semio/🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {readFileSync} from "node:fs";
import {resolve,dirname} from "node:path";
const root="/home/deck/semio";
const manifests=readFileSync(process.argv[2],"utf8").split("\n").filter(Boolean);
const rows:string[]=[];
for(const m of manifests){
 const crate=limitsReadCrateV1(root,m);if(!crate)continue;
 const lib=crate.entries.find(e=>e.kind==="lib");
 let wasm="-";
 if(lib){
  const set=limitsCfgSetsV1(crate.features,"linux","x64").find(s=>s.name==="wasm32")!;
  try{const inputs=await readRustSourceClosureV1([lib.path],root,set.cfg,async p=>{try{return new Uint8Array(readFileSync(p))}catch{return null}},{manifestDirectory:resolve(root,dirname(m)),generated:()=>undefined});
   wasm=`${inputs.reduce((s,i)=>s+i.bytes,0)}\t${inputs.length}\t${inputs.reduce((s,i)=>s+i.activeLines,0)}`;}catch(e){wasm="ERR "+String((e as Error).message).slice(0,60)}
 }
 const all=await limitsMeasureCrateV1(root,crate);
 rows.push([crate.name,wasm,all?`${all.physical.bytes.value}\t${all.physical.files.value}\t${all.lines}`:"-",m.replace(/.*🧩️puzzle\/🗿️artifacts\//,"")].join("\t"));
}
console.log("crate\twasm-lib-bytes\twasm-files\twasm-lines\tmax-bytes\tmax-files\tmax-lines\tmanifest");
console.log(rows.join("\n"));
