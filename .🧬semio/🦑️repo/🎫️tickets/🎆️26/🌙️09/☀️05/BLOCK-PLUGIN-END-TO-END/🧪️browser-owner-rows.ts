import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const root=process.cwd(), owner=resolve(root,process.argv[2]);
const {readRustSourceClosureV1,rustSourceCountsV1}=await import(pathToFileURL(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts")).href);
const rows=await readRustSourceClosureV1([resolve(owner,"../../🦀️.rs")],root,["target_arch=wasm32","target_os=unknown"],async(p:string)=>{try{return await readFile(p)}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e;}},{manifestDirectory:owner,generated:()=>undefined});
console.log(JSON.stringify(rows.map(r=>({path:r.path,bytes:r.activeBytes,lines:r.activeLines}))));
