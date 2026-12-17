import {test} from "bun:test";
import {join,resolve} from "node:path";
import {readFileSync,existsSync} from "node:fs";
import {readFile} from "node:fs/promises";

/** 🔬️ Prints the admitted closure files (bytes, active lines, kind) of every crate named in `🗑️generated/boundary-audit/probe.txt` (one crate name per line), largest first, under the production cfg of the repo's limits sets. */
const root=process.env.SEMIO_ROOT??"/Users/ueli/Documents/semio",out=join(root,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated/boundary-audit");
test("closure files",async()=>{
 const crates=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts"));
 const closure=await import(join(root,"🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
 const rows:any[]=JSON.parse(readFileSync(join(out,"results.json"),"utf8")),names=readFileSync(join(out,"probe.txt"),"utf8").split("\n").map(s=>s.trim()).filter(Boolean);
 const read=async(path:string)=>{try{return new Uint8Array(await readFile(path));}catch{return null;}};
 for(const name of names){
  const row=rows.find(r=>r.name===name);if(!row){console.log("unknown",name);continue;}
  const crate=crates.limitsReadCrateV1(root,row.manifest),sets=crates.limitsCfgSetsV1(crate.features);let best:any[]=[];
  for(const entry of crate.entries.filter((e:any)=>["lib","bin"].includes(e.kind)))for(const set of sets){
   try{const inputs=await closure.readRustSourceClosureV1([entry.path],root,set.cfg,read,{manifestDirectory:resolve(root,row.manifest,".."),generated:()=>undefined});if(inputs.length>=best.length)best=inputs;}catch{}
  }
  console.log("==",name,row.manifest.replace("/📦️packages/🦀️rust/Cargo.toml",""),"files",best.length,"bytes",best.reduce((s,i)=>s+i.bytes,0),"lines",best.reduce((s,i)=>s+i.activeLines,0));
  for(const i of best.sort((a,b)=>b.bytes-a.bytes))console.log(" ",i.bytes,i.activeLines,i.kind,i.path);
 }
});
