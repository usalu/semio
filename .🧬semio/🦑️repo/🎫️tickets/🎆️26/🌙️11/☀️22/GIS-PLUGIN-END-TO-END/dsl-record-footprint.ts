import {readFile} from "node:fs/promises";
import {resolve,dirname} from "node:path";
const root=process.cwd(),entry=resolve(root,"🧰️framework/🔨️modules/🗣️dsl/🧬️schema/📐️model/🦀️.rs"),manifest=resolve(root,"🧰️framework/🔨️modules/🗣️dsl/🧬️schema/📐️model/📦️packages/🦀️rust/Cargo.toml");
const {readRustSourceClosureV1}=await import(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const inputs=await readRustSourceClosureV1([entry],root,["target_os=macos","target_arch=aarch64","target_family=unix","unix"],async(path:string)=>{try{return await readFile(path);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}},{manifestDirectory:dirname(manifest),generated:()=>undefined});
console.log(JSON.stringify({files:inputs.length,bytes:inputs.reduce((n:number,x:{bytes:number})=>n+x.bytes,0),lines:inputs.reduce((n:number,x:{activeLines:number})=>n+x.activeLines,0)}));

if(inputs.length>32||inputs.reduce((n:number,x:{bytes:number})=>n+x.bytes,0)>262144||inputs.reduce((n:number,x:{activeLines:number})=>n+x.activeLines,0)>4000)process.exitCode=1;
