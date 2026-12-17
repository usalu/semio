import assert from "node:assert/strict";
import { mkdir,readFile,writeFile } from "node:fs/promises";
import { dirname,resolve } from "node:path";
import { plannedEdits } from "./compose-wood-nail-gun-contact-full.mjs";

const current=async (path,before)=>readFile(path,Buffer.isBuffer(before)?undefined:"utf8").catch(error=>{
    if(error.code!=="ENOENT") throw error;
    return null;
});
assert(plannedEdits.length>=50);
for(const [path,before] of plannedEdits){
    assert(Buffer.byteLength(resolve(path))<=256,path);
    assert.deepEqual(await current(path,before),before,path);
}
for(const [path,before,after] of plannedEdits){
    await mkdir(dirname(path),{recursive:true});
    assert.deepEqual(await current(path,before),before,path);
    await writeFile(path,after,{flag:before===null?"wx":"w"});
    assert.deepEqual(await current(path,after),after,path);
}
console.log("Mounted the complete Wood Nail Gun candidate across "+plannedEdits.length+" guarded paths.");
