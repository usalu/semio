import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root=process.cwd();
const entry=resolve(root,"✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs");
const read=(path:string)=>readFile(path).catch((error:NodeJS.ErrnoException)=>{if(error.code==="ENOENT")return null;throw error});
for(const cfg of [["target_family=\"unix\"","target_os=\"macos\"","target_arch=\"aarch64\"","target_pointer_width=\"64\""],["test","target_family=\"unix\"","target_os=\"macos\"","target_arch=\"aarch64\"","target_pointer_width=\"64\""],["target_family=\"wasm\"","target_os=\"wasi\"","target_env=\"p2\"","target_arch=\"wasm32\"","target_pointer_width=\"32\"","target_endian=\"little\"","target_vendor=\"unknown\"","panic=\"abort\""]]){
 const files=await readRustSourceClosureV1([entry],root,cfg,read,undefined,undefined,false);
 console.log(JSON.stringify({cfg,counts:rustSourceCountsV1(files),files:files.filter(file=>file.kind==="source").sort((a,b)=>b.bytes-a.bytes).map(({path,bytes,activeBytes})=>({path,bytes,activeBytes}))}));
}
