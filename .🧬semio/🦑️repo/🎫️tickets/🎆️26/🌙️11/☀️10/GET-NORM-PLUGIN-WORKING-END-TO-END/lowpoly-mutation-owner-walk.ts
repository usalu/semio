import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {readRustSourceClosureV1,rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root=resolve("."), base="✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations";
for (const name of ["🖌️paint-content", "👥️groups"]) {
  const inputs=await readRustSourceClosureV1([resolve(root,base,name,"🦀️.rs")],root,["target_arch=wasm32","target_os=wasi"],async path=>readFile(path).catch((error:NodeJS.ErrnoException)=>{if(error.code==="ENOENT"||error.code==="ENOTDIR")return null;throw error;}));
  console.log(JSON.stringify({name,counts:rustSourceCountsV1(inputs)}));
}
