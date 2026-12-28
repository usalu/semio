import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const roots = ["🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/🦀️.rs", "🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/🦀️.rs"];
const cfg = ["target_arch=\"wasm32\"","target_os=\"wasi\"","target_family=\"wasm\"","target_pointer_width=\"32\"","target_endian=\"little\""];
for (const base of process.argv.slice(2)) for (const root of roots) { try { const files = await readRustSourceClosureV1([resolve(base,root)],base,cfg,p=>readFile(p).catch(()=>null),undefined,undefined,false); console.log(JSON.stringify({base,root,...rustSourceCountsV1(files)})); } catch(error) { console.log(JSON.stringify({base,root,error:String(error)})); } }
