import { readFile } from "node:fs/promises";import { resolve,dirname } from "node:path";import {pathToFileURL} from "node:url";
const root=process.cwd(),owner="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🪆️child";
const {readRustSourceClosureV1,rustSourceCountsV1}=await import(pathToFileURL(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts")).href);
const rows=await readRustSourceClosureV1([resolve(root,owner,"🦀️.rs")],root,["target_arch=\"wasm32\"","target_os=\"wasi\""],async(p:string)=>{try{return await readFile(p)}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e;}},{manifestDirectory:resolve(root,owner,"📦️packages/🦀️rust"),generated:()=>undefined});console.log(JSON.stringify({counts:rustSourceCountsV1(rows)},null,2));
