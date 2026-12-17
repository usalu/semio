import assert from "node:assert/strict";
import {resolve} from "node:path";
const {plannedEdits:lower}=await import("./compose-finishing-booth-oil-wipe-archive.mjs");
const staged=new Map(lower.map(([p,,after])=>[p,after]));
const original=new Map(lower.map(([p,before])=>[p,before]));
globalThis.cncBallPrefix=staged;
for(const name of ["wire","records","catalogue","flow","semantic","sqlite"]) {
    const {plannedEdits}=await import("./stage-cnc-router-ball-engraving-"+name+".mjs");
    for(const [path,before,after] of plannedEdits) {
        assert(Buffer.byteLength(resolve(path))<=256,path);
        assert.notDeepEqual(before,after,path);
        if(staged.has(path)) assert.deepEqual(staged.get(path),before,name+" "+path);
        else original.set(path,before);
        staged.set(path,after);
    }
}
export const plannedEdits=[...staged].map(([path,after])=>[path,original.get(path),after]);
console.log("CNC Router ball-nose engraving archive composed across "+plannedEdits.length+" guarded paths.");
