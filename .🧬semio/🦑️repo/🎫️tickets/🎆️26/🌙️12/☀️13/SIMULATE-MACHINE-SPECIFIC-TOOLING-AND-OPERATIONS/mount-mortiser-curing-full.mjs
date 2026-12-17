import assert from "node:assert/strict";
import { mkdir,readFile,writeFile } from "node:fs/promises";
import { dirname,resolve } from "node:path";
import { plannedEdits } from "./compose-mortiser-curing-full.mjs";

async function verify(path,before){
    assert(resolve(path).length<=256,path);
    const current=await readFile(path).catch(error=>{
        if(error.code!=="ENOENT") throw error;
        return null;
    });
    if(before===null) assert.equal(current,null,path);
    else assert(current?.equals(Buffer.from(before)),path+" changed. Rebase before writing.");
}
for(const [path,before] of plannedEdits) await verify(path,before);
if(Bun.argv.includes("--mount")){
    for(const [path,before,after] of plannedEdits){
        await verify(path,before);
        if(before===null) await mkdir(dirname(path),{recursive:true});
        await writeFile(path,after,before===null?{flag:"wx"}:undefined);
    }
}
console.log((Bun.argv.includes("--mount")?"Mounted ":"Verified ")+plannedEdits.length+" Mortiser and Curing Compound paths.");
