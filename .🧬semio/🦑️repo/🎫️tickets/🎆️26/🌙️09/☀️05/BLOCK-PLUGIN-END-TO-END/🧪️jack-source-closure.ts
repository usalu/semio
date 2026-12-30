import {readFile} from "node:fs/promises";import {resolve,dirname} from "node:path";
const root=process.cwd(),manifest=resolve(root,"✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml"),dir=dirname(manifest);
const api=await import(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const rows=await api.readRustSourceClosureV1([resolve(dir,"🦀️.rs")],root,["target_arch=\"wasm32\"","target_os=\"wasi\""],async(p:string)=>{try{return await readFile(p)}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e;}},{manifestDirectory:dir,generated:()=>undefined});console.log(JSON.stringify(api.rustSourceCountsV1(rows)));
