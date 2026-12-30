import { readFile } from "node:fs/promises";
import { resolve, dirname } from "node:path";
const root=resolve(process.argv[2]!);
const api=await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const entry=resolve(root,process.argv[3]??"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/🧱️owner/🦀️.rs");
const read=async(path:string)=>{try{return await readFile(path)}catch(e:any){if(e.code==="ENOENT"||e.code==="ENOTDIR")return null;throw e}};
for(const cfg of [[],["test"],["target_arch=wasm32","target_os=wasi","target_env=p2","target_family=wasm"]]){
 const files=await api.readRustSourceClosureV1([entry],root,cfg,read,{manifestDirectory:resolve(dirname(entry),"📦️packages/🦀️rust"),generated:()=>{}},undefined,false);
 const counts=api.rustSourceCountsV1(files);console.log(JSON.stringify({cfg,counts}));
}
