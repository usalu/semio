import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {readRustSourceClosureV1,rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root=resolve(process.argv[2]??"."),entry=resolve(root,"🧰️framework/🔨️modules/🖱️ui/🧬️contract/🦀️.rs");
const inputs=await readRustSourceClosureV1([entry],root,["target_arch=wasm32","target_os=wasi"],async path=>readFile(path).catch((error:NodeJS.ErrnoException)=>{if(error.code==="ENOENT"||error.code==="ENOTDIR")return null;throw error;}));
const selected=inputs.filter(row=>row.path.includes("table-cell-pick"));
if(selected.length!==1)throw Error("Exactly one table-cell-pick owner required");
console.log(JSON.stringify({selected,counts:rustSourceCountsV1(inputs)}));
