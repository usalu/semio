import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {applyPatch,parsePatch} from "diff";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root=resolve("."), overlay=new Map<string,Uint8Array>();
for(const p of parsePatch(await Bun.file(new URL("./projection-shaded-full.patch",import.meta.url)).text())){const name=p.newFileName?.slice(2);if(!name)throw Error("path");const path=resolve(root,name),out=applyPatch(await readFile(path,"utf8"),p,{fuzzFactor:0});if(out===false)throw Error("preimage changed");overlay.set(path,new TextEncoder().encode(out));}
if(overlay.size!==16)throw Error("owner count");
const base=resolve("✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine");
for(const ownerName of ["🔋️model","🧠️precompute","🧪️sim"])for(const test of [false,true]){
 const owner=resolve(base,ownerName),manifestDirectory=resolve(owner,"📦️packages/🦀️rust");
 const cfg=["target_arch=aarch64","target_os=macos","target_family=unix","target_vendor=apple","unix","target_pointer_width=64","target_endian=little","panic=abort",...["8","16","32","64","ptr"].map(n=>"target_has_atomic="+n),...(test?["test","debug_assertions"]:[])];
 const inputs=await readRustSourceClosureV1([resolve(owner,"🦀️.rs")],root,cfg,async path=>{if(overlay.has(path))return overlay.get(path)!;try{return await readFile(path)}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e;}},{manifestDirectory,generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);
 const counts=rustSourceCountsV1(inputs);console.log(JSON.stringify({ownerName,test,counts}));if(counts.bytes>262144||counts.files>256||counts.lines>4000)throw Error("default source boundary exceeded");
}
