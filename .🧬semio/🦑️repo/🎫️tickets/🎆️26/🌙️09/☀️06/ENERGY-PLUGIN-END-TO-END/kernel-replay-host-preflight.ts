import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {build} from "./kernel-replay-host-stage";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root=resolve("."), base="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/";
const map=new Map([...build()].map(([p,v])=>[resolve(root,p),Buffer.from(v.after)]));
const cfg=["target_arch=aarch64","target_os=macos","target_family=unix","target_vendor=apple","unix","target_pointer_width=64","target_endian=little","panic=abort",..."8 16 32 64 ptr".split(" ").map(x=>"target_has_atomic="+x)];
let failed=false;
for(const pkg of ["📡️kernel-protocol","🔧️host-plumbing"])for(const test of [false,true]){
 const dir=resolve(root,base+pkg), entry=resolve(dir,"🦀️.rs"), manifestDirectory=resolve(dir,"📦️packages/🦀️rust");
 const inputs=await readRustSourceClosureV1([entry],root,test?[...cfg,"test","debug_assertions"]:cfg,async path=>{if(map.has(path))return map.get(path)!;try{return await readFile(path)}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e}}, {manifestDirectory,generated(){},compilerGenerated(){}},createRustSourceAnalysisV1(),false);
 const counts=rustSourceCountsV1(inputs); const ok=counts.files<=32&&counts.bytes<=262144&&counts.lines<=4000;failed ||= !ok; console.log(JSON.stringify({pkg,test,counts,ok}));
}
if(failed)process.exitCode=1;
