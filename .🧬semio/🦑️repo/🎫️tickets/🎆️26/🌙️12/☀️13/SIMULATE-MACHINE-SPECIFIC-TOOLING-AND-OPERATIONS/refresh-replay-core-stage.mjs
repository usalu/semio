import assert from "node:assert/strict";
import {mkdir,readFile} from "node:fs/promises";
import {dirname,resolve} from "node:path";
const {plannedEdits}=await import("./stage-process3d-replay-core-owner.mjs"),dir=resolve(".cache/t/replay-core-2");
for(const [p,b] of plannedEdits){const live=await readFile(p,"utf8").catch(e=>{if(e.code==="ENOENT")return null;throw e;});assert.equal(live,b,p+" changed");}
for(const [p,,after] of plannedEdits){const dest=resolve(dir,"tree",p);await mkdir(dirname(dest),{recursive:true});await Bun.write(dest,after);}
console.log("Refreshed managed replay-core stage.");
