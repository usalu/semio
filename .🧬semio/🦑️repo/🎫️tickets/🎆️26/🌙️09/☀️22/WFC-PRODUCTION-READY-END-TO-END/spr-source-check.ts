import { readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
const entries=["🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🦀️.rs", "🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/🦀️.rs", "🌎️hub/🏗️bootstrap/🧠️state/🦀️.rs"];
for (const entry of entries) for(const [target,cfg] of [["wasip2",["target_arch=wasm32", "target_os=wasi", "target_env=p2"]],["native",["target_arch=aarch64", "target_os=macos"]]] as const) {
 try { const inputs=await readRustSourceClosureV1([entry],process.cwd(),cfg,async path=>{try{return new Uint8Array(await readFile(path));}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e;}},{manifestDirectory:dirname(resolve(entry)),generated:()=>undefined});console.log(JSON.stringify({entry,target,files:inputs.length}));}
 catch(e){console.error(JSON.stringify({entry,target,error:String(e),...((e as {values?:unknown}).values?{values:(e as {values:unknown}).values}:{})}));process.exitCode=1;}
}
