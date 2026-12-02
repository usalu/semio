import {readFile} from "node:fs/promises";
import {resolve,dirname} from "node:path";
const root=process.cwd(),{readRustSourceClosureV1}=await import(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
for(const [name,path,cfg] of [["stage","🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🗄️stage",["feature=deflate"]],["wire","🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/📜️wire",[]]] as const){
 const entry=resolve(root,path,"🦀️.rs"),manifest=resolve(root,path,"📦️packages/🦀️rust/Cargo.toml"),inputs=await readRustSourceClosureV1([entry],root,[...cfg,"target_os=macos","target_arch=aarch64","target_family=unix","unix"],async(path:string)=>{try{return await readFile(path);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}},{manifestDirectory:dirname(manifest),generated:()=>undefined});
 const total={name,files:inputs.length,bytes:inputs.reduce((n:number,x:{bytes:number})=>n+x.bytes,0),lines:inputs.reduce((n:number,x:{activeLines:number})=>n+x.activeLines,0)};console.log(JSON.stringify(total));if(total.files>32||total.bytes>262144||total.lines>4000)process.exitCode=1;
}
