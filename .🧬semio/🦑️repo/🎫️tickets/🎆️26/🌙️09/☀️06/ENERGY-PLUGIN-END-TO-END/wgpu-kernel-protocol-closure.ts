import { readFile } from "node:fs/promises";
import { resolve, relative } from "node:path";
import { createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root=resolve(".");
const entry=resolve(root,"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📡️kernel-protocol/🦀️.rs");
const cfg=["target_arch=aarch64","target_os=macos","target_family=unix","target_vendor=apple","unix","target_pointer_width=64","target_endian=little","panic=abort",..."8 16 32 64 ptr".split(" ").map(x=>"target_has_atomic="+x)];
for(const test of [false,true]) {
 const inputs=await readRustSourceClosureV1([entry],root,test?[...cfg,"test","debug_assertions"]:cfg,async path=>{try{return await readFile(path)}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e}}, {manifestDirectory:resolve(entry,"../../📦️packages/🦀️rust"),generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);
 console.log(JSON.stringify({test,counts:rustSourceCountsV1(inputs), inputs:inputs.filter(x=>x.kind==="source").map(x=>({path:x.path,bytes:x.bytes,lines:x.activeLines}))},null,2));
}
