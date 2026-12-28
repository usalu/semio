import { readFile } from "node:fs/promises";
import { resolve, dirname } from "node:path";
import { readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root = resolve(process.env.HOME!, ".l/3f08/c/8b37a938c8da");
const roster=JSON.parse(await readFile(resolve(import.meta.dir, "🗑️generated/wasi-lock-roster.json"), "utf8"));
const entries: [string,string][] = Object.entries(roster.roots).flatMap(([name, paths]) => (paths as string[]).map(path => [name,path] as [string,string]));
const cfg=["target_family=\"wasm\"","target_arch=\"wasm32\"","target_os=\"wasi\"","target_env=\"p2\"","target_pointer_width=\"32\"","target_endian=\"little\"","feature=\"default\""];
const read=(path:string)=>readFile(path).catch((e:any)=>{if(e.code==="ENOENT")return null;throw e});
for(const [name,path] of entries)try{const files=await readRustSourceClosureV1([path],root,cfg,read,undefined,undefined,false);if (!files.length) console.log(JSON.stringify({name,empty:true}));}catch(e){console.log(JSON.stringify({name,error:String(e).split("\n")[0]}));}

console.log(JSON.stringify({checked:entries.length, wanted:roster.wanted}));
