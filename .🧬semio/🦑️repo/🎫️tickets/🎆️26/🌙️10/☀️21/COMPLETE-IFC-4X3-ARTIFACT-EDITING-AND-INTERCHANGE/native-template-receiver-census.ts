import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve,relative} from "node:path";
import {root,paths,updates,plan} from "./native-template-receiver-overlay.ts";
const {readRustSourceClosureV1,rustSourceCountsV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const cwd=process.cwd(),cfg=["target_arch=wasm32","target_endian=little","target_env=p2","target_family=wasm","target_os=wasi","target_pointer_width=32","target_vendor=unknown","test"],entries={main:resolve(root,"📦️packages/🦀️rust/🦀️.rs"),library:resolve(paths.root)};
async function scan(entry:string,overlay:boolean){return await readRustSourceClosureV1([entry],cwd,cfg,async(path:string)=>{const change=overlay?updates.get(resolve(path)):undefined;if(change!==undefined)return Buffer.from(change);try{return await readFile(path);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}});}
const rows=[];for(const [name,entry]of Object.entries(entries)){const before=await scan(entry,false),after=await scan(entry,true),a=new Set(before.map((x:any)=>resolve(x.path))),b=new Set(after.map((x:any)=>resolve(x.path))),removed=[...a].filter(x=>!b.has(x)).map(x=>relative(cwd,x)),added=[...b].filter(x=>!a.has(x)).map(x=>relative(cwd,x));if(name==="main"){assert.deepEqual(removed,[paths.receive]);assert.deepEqual(added,[]);}else{assert.deepEqual(removed,[]);assert.deepEqual(added,[paths.receive]);}rows.push({name,before:rustSourceCountsV1(before),after:rustSourceCountsV1(after),removed,added});}
for(const row of plan)assert.ok(row.before!==row.after);console.log(JSON.stringify({cfg:"wasm32-wasip2 + test",rows,plan}));
