import { readFile } from "node:fs/promises";
import { resolve, dirname } from "node:path";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root = resolve(process.env.HOME!, ".l/3f08/c/b56183ef74d7");
const roster=JSON.parse(await readFile(resolve(import.meta.dir, "🗑️generated/seven-boundary-roster.json"), "utf8"));
const entries: [string, {path:string;boundary:Record<string,number>}][] = Object.entries(roster.roots).flatMap(([name, paths]) => (paths as any[]).map(row => [name,row]));
const cfg=["target_family=\"wasm\"","target_arch=\"wasm32\"","target_os=\"wasi\"","target_env=\"p2\"","target_pointer_width=\"32\"","target_endian=\"little\"","feature=\"default\""];
const read=(path:string)=>readFile(path).catch((e:any)=>{if(e.code==="ENOENT")return null;throw e});
let measured=0,failed=0;
for(const [name,row] of entries){if(!Object.keys(row.boundary).length)continue;try{const files=await readRustSourceClosureV1([row.path],root,cfg,read,undefined,undefined,false),counts=rustSourceCountsV1(files),limits=row.boundary,ratios=[counts.bytes/limits.maxSourceBytes,counts.files/limits.maxSourceFiles,counts.lines/limits.maxActiveLines];measured++;if(ratios.some(n=>n>=0.9))console.log(JSON.stringify({name,counts,limits,ratios}));}catch(e){failed++;console.log(JSON.stringify({name,error:String(e).split("\n")[0]}));}}
console.log(JSON.stringify({roots:entries.length,measured,failed}));
