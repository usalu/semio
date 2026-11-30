import {readFileSync} from "node:fs";
import {createRustSourceAnalysisV1,readRustSourceClosureV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const entry=process.argv[2]!;const feats=process.argv.slice(3);
const cfg=["debug_assertions","panic=\"unwind\"","target_arch=\"aarch64\"","target_os=\"macos\"","target_family=\"unix\"","unix","target_pointer_width=\"64\"","target_endian=\"little\"","target_has_atomic=\"64\"","target_has_atomic=\"ptr\"","target_vendor=\"apple\"","target_env=\"\"",...feats.map(f=>`feature="${f}"`)];
const inputs=await readRustSourceClosureV1([entry],"/",cfg,async p=>{try{return new Uint8Array(readFileSync(p));}catch{return null;}},{manifestDirectory:entry.split("/").slice(0,-3).join("/"),generated:()=>undefined} as any,createRustSourceAnalysisV1());
let t=0;for(const i of inputs){console.log(i.activeLines,i.path.split("/").slice(-2).join("/"));t+=i.activeLines;}console.log("TOTAL",t);
