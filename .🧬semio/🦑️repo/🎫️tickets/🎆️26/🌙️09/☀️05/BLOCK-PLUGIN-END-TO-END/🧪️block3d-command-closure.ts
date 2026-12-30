import { readFile } from "node:fs/promises";
import { resolve,dirname } from "node:path";
import { readRustSourceClosureV1,rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root=process.cwd(), manifest=resolve(root,"✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📦️packages/🦀️rust/Cargo.toml"), dir=dirname(manifest);
const closure=await readRustSourceClosureV1([resolve(dir,"../../🦀️.rs")],root,["target_arch=\"wasm32\"","target_os=\"wasi\""],async path=>{try{return await readFile(path)}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}},{manifestDirectory:dir,generated:()=>undefined});
const counts=rustSourceCountsV1(closure);console.log(JSON.stringify(counts));if(counts.files>30)throw new Error("command source closure exceeds 30");
