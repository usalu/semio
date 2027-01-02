import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustSourceCountsV1,rustEmbeddedCeilingV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root=process.cwd();
const entry=resolve(root,"🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🦀️.rs");
const base=resolve(root,"🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/📦️packages/🦀️rust");
const overlay=new Map<string,Uint8Array>(JSON.parse(await Bun.stdin.text()).map(([path,text]:[string,string])=>[resolve(path),Buffer.from(text)]));
for(const test of [false,true]){
 const cfg=["target_arch=aarch64","target_os=macos","target_family=unix","target_vendor=apple","unix","target_pointer_width=64","target_endian=little","panic=abort","debug_assertions",...(test?["test"]:[])];
 const paths=await readRustSourceClosureV1([entry],root,cfg,async path=>{const held=overlay.get(resolve(path));if(held)return held;try{return readFileSync(path)}catch{return null}},{manifestDirectory:base,generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);
 const counts=rustSourceCountsV1(paths),pass=counts.bytes<=262144&&counts.files<=32&&counts.lines<=4000&&counts.embedded.files<=rustEmbeddedCeilingV1.files&&counts.embedded.bytes<=rustEmbeddedCeilingV1.bytes;
 console.log(JSON.stringify({test,counts,pass}));if(!pass)process.exitCode=1;
}
