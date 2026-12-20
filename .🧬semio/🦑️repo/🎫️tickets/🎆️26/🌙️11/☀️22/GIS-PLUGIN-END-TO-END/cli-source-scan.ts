import {readRustSourceClosureV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {readFile} from "node:fs/promises";import {resolve,dirname} from "node:path";
const root=process.cwd(),entry="🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🦀️.rs";
for(const os of ["macos","linux","windows"]){const cfg=[`target_os=${os}`,`target_family=${os==="windows"?"windows":"unix"}`,os==="windows"?"windows":"unix","target_arch=aarch64","target_pointer_width=64"];const rows=await readRustSourceClosureV1([entry],root,cfg,async p=>{try{return await readFile(p)}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e;}},{manifestDirectory:resolve(root,dirname(entry)),generated:()=>{}});console.log(os,rows.length);}
