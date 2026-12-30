import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { createRustSourceAnalysisV1, readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root=process.cwd(), editor="✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor", views=process.argv[2] === "views", b=editor+(views ? "/🪟️views/📦️packages/🦀️rust" : "/📦️packages/🦀️rust"), entry=views ? editor+"/🪟️views/🦀️.rs" : b+"/🦀️.rs";
const flags=["target_arch=wasm32","target_os=wasi","target_env=p2","target_vendor=unknown","target_family=wasm","target_pointer_width=32","target_endian=little"];
const read=async(path:string)=>{try{return await readFile(path)}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e;}};
const records=await readRustSourceClosureV1([resolve(root,entry)],root,flags,read,{manifestDirectory:resolve(root,b),generated(){}},createRustSourceAnalysisV1(12*1024*1024));
const selected=records.filter(r=>r.kind==="source");for(const r of selected.sort((a,b)=>b.activeLines-a.activeLines))console.log(r.activeLines,r.activeBytes,r.path);console.log("TOTAL",selected.length,selected.reduce((n,r)=>n+r.bytes,0),selected.reduce((n,r)=>n+r.activeBytes,0),selected.reduce((n,r)=>n+r.activeLines,0));
