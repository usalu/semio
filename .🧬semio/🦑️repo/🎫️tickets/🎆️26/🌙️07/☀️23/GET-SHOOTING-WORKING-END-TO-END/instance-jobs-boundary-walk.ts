import { readFile } from "node:fs/promises";
import { resolve, relative } from "node:path";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/🦀️.rs";
const cfg=["target_arch=\"wasm32\"","target_os=\"wasi\"","target_family=\"wasm\"","target_pointer_width=\"32\"","target_endian=\"little\""];
for (const base of process.argv.slice(2)){try{const files=await readRustSourceClosureV1([resolve(base,root)],base,cfg,p=>readFile(p).catch(()=>null),undefined,undefined,false);console.log(JSON.stringify({base,...rustSourceCountsV1(files),files:files.map(x=>({path:relative(base,x.path),bytes:x.bytes?.length??x.content?.length}))}));}catch(e){console.log(JSON.stringify({base,error:String(e)}))}}
