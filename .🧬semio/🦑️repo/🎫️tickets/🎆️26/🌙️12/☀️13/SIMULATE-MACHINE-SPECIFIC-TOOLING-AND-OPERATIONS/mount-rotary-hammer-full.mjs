import assert from "node:assert/strict";
import {mkdir,readFile,writeFile} from "node:fs/promises";
import {dirname,resolve} from "node:path";
const {plannedEdits}=await import("./compose-rotary-hammer-full.mjs");
assert.equal(plannedEdits.length,54);
const read=async(path,prototype)=>{
    try {return await readFile(path,Buffer.isBuffer(prototype)?undefined:"utf8");}
    catch(error){if(error.code==="ENOENT")return null;throw error;}
};
for(const [path,before,after] of plannedEdits){
    assert(Buffer.byteLength(resolve(path))<=256,path);
    assert.deepEqual(await read(path,before),before,path);
    assert.notDeepEqual(before,after,path);
}
for(const [path,before,after] of plannedEdits){
    assert.deepEqual(await read(path,before),before,path);
    if(before===null){
        await mkdir(dirname(path),{recursive:true});
        await writeFile(path,after,{flag:"wx"});
    }else{
        await writeFile(path,after);
    }
    assert.deepEqual(await read(path,after),after,path);
}
console.log("Mounted all "+plannedEdits.length+" guarded Rotary Hammer paths.");
