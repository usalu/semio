import {resolve,dirname,relative} from "node:path";
import {readFile} from "node:fs/promises";
import {readRustSourceClosureV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root=resolve("."),manifest=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/📦️packages/🦀️rust/Cargo.toml"),entry=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🦀️.rs");
const cfg=["target_arch=\"aarch64\"","target_os=\"macos\"","target_family=\"unix\"","unix"];
const rows=await readRustSourceClosureV1([entry],root,cfg,async path=>{try{return await readFile(path)}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e}},{manifestDirectory:dirname(manifest),generated:()=>undefined});
console.log(JSON.stringify({cfg,files:rows.length,bytes:rows.reduce((n,r)=>n+r.bytes,0),lines:rows.reduce((n,r)=>n+r.activeLines,0),largest:rows.toSorted((a,b)=>b.bytes-a.bytes).slice(0,20).map(r=>({path:relative(root,r.path),bytes:r.bytes,lines:r.activeLines}))},null,2));
