import {readRustSourceClosureV1,rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {resolve,dirname} from "node:path";
const workspace=process.cwd();
const reader=async file=>{const f=Bun.file(file);return await f.exists()?new Uint8Array(await f.arrayBuffer()):null;};
const base="🧰️framework/🔨️modules/🧊️3d/📐️brep";
const cfg=["unix","target_os=macos","target_arch=aarch64","target_family=unix","target_pointer_width=64","target_env=","target_vendor=apple","debug_assertions","panic=unwind"];
for(const arg of Bun.argv.slice(2)){
  const from=resolve(workspace,base,arg), paths=await readRustSourceClosureV1([from],workspace,cfg,reader,{manifestDirectory:resolve(dirname(from),"📦️packages/🦀️rust"),generated:()=>undefined});
  console.log(arg+" "+JSON.stringify({...rustSourceCountsV1(paths),physicalBytes:paths.reduce((sum,row)=>sum+row.bytes,0)}));
  if(Bun.env.BREP_CENSUS_DETAIL==="1"||arg==="⚙️engine/🦀️.rs")for(const row of paths.sort((a,b)=>b.activeLines-a.activeLines).slice(0,22))console.log(row.activeLines,row.bytes,row.kind,row.path);
}
