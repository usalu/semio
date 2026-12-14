import {resolve,dirname} from "node:path";
import {readFile} from "node:fs/promises";
const root=process.cwd(),entry=resolve(root,"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/🦀️.rs"),manifest=resolve(dirname(entry),"📦️packages/🦀️rust/Cargo.toml");
const {admitCargoSourceBoundariesV1}=await import(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts"));
const control={signal:new AbortController().signal,remainingMilliseconds:()=>60000,publish:async()=>{},yieldContinuation:async()=>{}};
const policy=JSON.parse(await readFile(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json"),"utf8")).storage.sourceBoundary;
for(const [name,cfg] of Object.entries({native:["unix","target_os=macos","target_arch=aarch64","target_family=unix","target_pointer_width=64","target_endian=little"],wasm:["target_os=unknown","target_arch=wasm32","target_family=wasm","target_pointer_width=32","target_endian=little"]})){
 const unit={entry,manifest,packageName:"semio-renderer-wgpu-program-bridge",name:"semio_renderer_wgpu_program_bridge",provenance:{kind:"workspace"},boundary:{maxSourceBytes:262144,maxSourceFiles:32,maxActiveLines:4000},support:{kind:"unsupported"},compilerEnvironment:null,sourceInputs:[],compilerFlags:[],features:[],platform:null,kind:"library"};
 await admitCargoSourceBoundariesV1({units:[unit]} as never,root,policy,control as never,{async recheck(){},async cfg(){return cfg},async read(p,_c,r){try{const bytes=await readFile(p);if(r.remainingFiles<1||bytes.length>r.maximumBytes)throw Error("physical source budget exceeded");return bytes}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e;}}});
 console.log(JSON.stringify({name,files:unit.sourceInputs.length,bytes:unit.sourceInputs.reduce((n,r)=>n+r.bytes,0)}));
}
