import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root=process.cwd(), dir="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance"+(process.argv[2] === "members" ? "/🪢️members" : ""), entry=resolve(root,dir,process.argv[2] === "archive-test" ? "🔌️plugin-app-impl/🧪️archive-member-byte-references.rs" : "🦀️.rs"), manifestDirectory=resolve(root,dir,"📦️packages/🦀️rust");
const read=async(path:string)=>{try{return await readFile(path)}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e;}};
for(const [name,cfg] of [["wasi",["target_arch=wasm32","target_os=wasi","target_env=p2","target_vendor=unknown","target_family=wasm","target_pointer_width=32","target_endian=little"]],["host-test",["test","target_arch=aarch64","target_os=macos","target_env=","target_vendor=apple","target_family=unix","target_pointer_width=64","target_endian=little"]]] as const){
 const generated=new Set<string>(); const rows=await readRustSourceClosureV1([entry],root,[...cfg],read,{manifestDirectory,generated(){},compilerGenerated(path,rust){if(rust)generated.add(path)}},createRustSourceAnalysisV1(12*1024*1024)); console.log(JSON.stringify({name,counts:rustSourceCountsV1(rows),generated:generated.size}));
}
