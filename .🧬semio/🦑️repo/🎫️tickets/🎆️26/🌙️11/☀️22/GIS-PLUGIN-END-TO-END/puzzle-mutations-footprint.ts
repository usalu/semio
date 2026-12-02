import {readFile} from "node:fs/promises";
import {resolve,dirname} from "node:path";
const root=process.cwd(),dir=resolve(root,"✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/📦️packages/🦀️rust"),manifest=resolve(dir,"Cargo.toml");
const {readRustSourceClosureV1}=await import(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const inputs=await readRustSourceClosureV1([resolve(dir,"🦀️.rs")],root,["target_arch=wasm32","target_os=unknown","target_env=","target_family=wasm","target_pointer_width=32","target_endian=little","target_vendor=unknown"],async(path:string)=>{try{return await readFile(path);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}},{manifestDirectory:dirname(manifest),generated:()=>undefined});
const out={files:inputs.length,bytes:inputs.reduce((n:number,x:{bytes:number})=>n+x.bytes,0),lines:inputs.reduce((n:number,x:{activeLines:number})=>n+x.activeLines,0)};console.log(JSON.stringify(out));if(out.files>32||out.bytes>262144||out.lines>4000)process.exitCode=1;
