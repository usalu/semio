import {resolve,dirname,relative} from "node:path";
import {readFile} from "node:fs/promises";
const root=process.cwd();
const entry=resolve(root,process.argv[2]??"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/🦀️.rs");
const manifest=resolve(dirname(entry),"📦️packages/🦀️rust/Cargo.toml");
const {readRustSourceClosureV1,createRustSourceAnalysisV1}=await import(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
for(const [name,cfg] of Object.entries({native:["unix","target_os=macos","target_arch=aarch64","target_family=unix","target_pointer_width=64","target_endian=little"],nativeTest:["test","unix","target_os=macos","target_arch=aarch64","target_family=unix","target_pointer_width=64","target_endian=little"],wasm:["target_os=unknown","target_arch=wasm32","target_family=wasm","target_pointer_width=32","target_endian=little"]})) {
 const rows=await readRustSourceClosureV1([entry],root,cfg,async p=>{try{return await readFile(p)}catch(e){if(e.code==="ENOENT")return null;throw e;}},{manifestDirectory:dirname(manifest),generated:()=>undefined},createRustSourceAnalysisV1());
 console.log(JSON.stringify({name,files:rows.length,bytes:rows.reduce((n,r)=>n+r.bytes,0),lines:rows.reduce((n,r)=>n+r.activeLines,0),largest:rows.slice().sort((a,b)=>b.activeLines-a.activeLines).slice(0,50).map(r=>({path:relative(root,resolve(root,r.path)),lines:r.activeLines,bytes:r.bytes}))}));
}
