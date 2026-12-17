import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
const original=(await import("./compose-wood-dovetail-router-socket-presentation.mjs")).plannedEdits;
const prefix=new Map(original.map(([p,,a])=>[p,a])), first=new Map(original.map(([p,b])=>[p,b]));
globalThis.dovetailKernelPrefix=prefix;
globalThis.dovetailRouterPrefix=prefix;
for(const name of ["stage-dovetail-capsule-kernel","stage-wood-dovetail-router-socket-replay"]){
    for(const [path,before,after] of (await import("./"+name+".mjs")).plannedEdits){
        if(prefix.has(path))assert.deepEqual(prefix.get(path),before,path);
        else first.set(path,before);
        prefix.set(path,after);
    }
}
export const plannedEdits=Array.from(prefix,([path,after])=>[path,first.get(path),after]);
for(const [path,before] of plannedEdits){
    const live=await readFile(path,Buffer.isBuffer(before)?undefined:"utf8").catch(error=>{
        if(error.code!=="ENOENT")throw error;
        return null;
    });
    assert.deepEqual(live,before,path);
}
assert(!Bun.argv.includes("--apply"));
console.log("Dovetail analytic boundary, replay, archives, and static presentation compose across "+plannedEdits.length+" guarded paths.");
