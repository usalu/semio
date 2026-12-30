import { readFile } from "node:fs/promises";
import { resolve, dirname } from "node:path";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root=process.cwd(),base="🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel";
const cfg=["target_arch=\"wasm32\"","target_os=\"unknown\"","target_family=\"wasm\"","target_pointer_width=\"32\"","target_endian=\"little\""];
for(const relative of ["🦀️.rs","👥️presence-roster/🦀️.rs"]) {
 const entry=resolve(root,base,relative), manifestDirectory=resolve(root,base,relative==="🦀️.rs"?"📦️packages/🦀️rust":"👥️presence-roster/📦️packages/🦀️rust");
 const inputs=await readRustSourceClosureV1([entry],root,cfg,async path=>{try{return await readFile(path)}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error}}, {manifestDirectory,generated:()=>{}},undefined,false);
 const count=rustSourceCountsV1(inputs);console.log(JSON.stringify({entry:relative,...count}));if(count.lines>4000)throw Error("source limit exceeded");
}
