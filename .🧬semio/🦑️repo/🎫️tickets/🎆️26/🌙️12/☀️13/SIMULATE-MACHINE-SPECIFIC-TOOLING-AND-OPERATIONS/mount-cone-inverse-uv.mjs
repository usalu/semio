import assert from "node:assert/strict";
import { mkdir,readFile,writeFile } from "node:fs/promises";
import { dirname,resolve } from "node:path";
import { plannedEdits } from "./stage-cone-inverse-uv.mjs";

const current=async path=>readFile(path,"utf8").catch(error=>{
    if(error.code!=="ENOENT") throw error;
    return null;
});
assert(plannedEdits.every(([path])=>Buffer.byteLength(resolve(path))<=256));
for(const [path,before] of plannedEdits) assert.equal(await current(path),before,path);
for(const [path,before,after] of plannedEdits){
    await mkdir(dirname(path),{recursive:true});
    assert.equal(await current(path),before,path);
    await writeFile(path,after,{flag:before===null?"wx":"w"});
    assert.equal(await current(path),after,path);
}
console.log("Mounted the inverse cone correction and focused native regression across "+plannedEdits.length+" guarded paths.");
