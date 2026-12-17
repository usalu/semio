import assert from "node:assert/strict";
import {resolve} from "node:path";
const {plannedEdits:prefix}=await import("./compose-cnc-router-peck-bore-archive.mjs");
const staged=new Map(prefix.map(([p,,after])=>[p,after]));
const original=new Map(prefix.map(([p,before])=>[p,before]));
globalThis.finishingOilPrefix=staged;
for(const name of ["wire","records","catalogue","sqlite"]) {
    const {plannedEdits}=await import("./stage-finishing-booth-oil-wipe-"+name+".mjs");
    for(const [path,before,after] of plannedEdits) {
        assert(Buffer.byteLength(resolve(path))<=256,path);
        assert.notDeepEqual(before,after,path);
        if(staged.has(path)) assert.deepEqual(staged.get(path),before,name+" "+path);
        else original.set(path,before);
        staged.set(path,after);
    }
}
export const plannedEdits=[...staged].map(([path,after])=>[path,original.get(path),after]);
console.log("Finishing Booth Oil Finish archive candidate composed across "+plannedEdits.length+" guarded paths.");
