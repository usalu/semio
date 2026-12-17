import assert from "node:assert/strict";
import { readFile,writeFile,mkdir } from "node:fs/promises";
import { dirname } from "node:path";
import {plannedEdits} from "./compose-table-rip.mjs";
const shared="📌️panels/🛠️workshop/🧪️tests/🔬️unit/🧩️contributions/🦀️.rs";
const work=plannedEdits.filter(([path])=>!path.endsWith(shared));
for(const [path,before] of work){try{const current=await readFile(path);assert(before!==null&&current.equals(Buffer.isBuffer(before)?before:Buffer.from(before)),path+" changed");}catch(e){if(e.code==="ENOENT"){assert.equal(before,null,path)}else throw e;}}
for(const [path,before,after] of work){try{const current=await readFile(path);assert(before!==null&&current.equals(Buffer.isBuffer(before)?before:Buffer.from(before)),path+" changed");}catch(e){if(e.code==="ENOENT"){assert.equal(before,null,path)}else throw e;}await mkdir(dirname(path),{recursive:true});await writeFile(path,after,{flag:before===null?"wx":"w"});}
console.log("Mounted "+work.length+" guarded paths; shared workshop test deferred.");
