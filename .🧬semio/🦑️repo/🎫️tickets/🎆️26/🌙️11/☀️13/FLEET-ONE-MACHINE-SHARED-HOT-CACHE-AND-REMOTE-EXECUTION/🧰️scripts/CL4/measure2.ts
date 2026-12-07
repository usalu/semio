import {readFileSync} from "node:fs";
import {createRustSourceAnalysisV1,readRustSourceClosureV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root=process.argv[2]!;const entry=process.argv[3]!;const list=process.argv[4]==="list";
const base=["debug_assertions","panic=\"unwind\"","target_arch=\"aarch64\"","target_os=\"macos\"","target_family=\"unix\"","unix","target_pointer_width=\"64\"","target_endian=\"little\"","target_has_atomic=\"64\"","target_has_atomic=\"ptr\"","target_vendor=\"apple\"","target_env=\"\""];
for(const [label,cfg] of [["lib",base],["test",[...base,"test"]]] as const){
const inputs=await readRustSourceClosureV1([entry],root,cfg as string[],async p=>{const rel=p.startsWith(root+"/")?p.slice(root.length+1):p;for(const o of (process.env.OVERLAYS??"").split(":").filter(Boolean).reverse()){try{return new Uint8Array(readFileSync(o+"/tree/"+rel));}catch{}}try{return new Uint8Array(readFileSync(p));}catch{return null;}},{manifestDirectory:root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust",generated:()=>undefined,compilerGenerated:()=>undefined} as any,createRustSourceAnalysisV1());
console.log(label,"files",inputs.length,"bytes",inputs.reduce((s,i)=>s+i.bytes,0),"lines",inputs.reduce((s,i)=>s+i.activeLines,0));
if(list)for(const i of inputs)console.log(label,i.activeLines,i.bytes,i.path);}
