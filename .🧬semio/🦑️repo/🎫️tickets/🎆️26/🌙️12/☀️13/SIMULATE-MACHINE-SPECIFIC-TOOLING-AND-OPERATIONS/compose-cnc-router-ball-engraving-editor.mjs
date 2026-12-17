import assert from "node:assert/strict";
import {resolve} from "node:path";
const {plannedEdits:lower}=await import("./compose-cnc-router-ball-engraving-replay.mjs");
const prefix=new Map(lower.map(([path,,after])=>[path,after]));
const original=new Map(lower.map(([path,before])=>[path,before]));
globalThis.cncBallPrefix=prefix;
for(const name of ["editor","actions","interaction","exhaustive","ghost","preview","presentation","editor-law"]) {
    const {plannedEdits}=await import("./stage-cnc-router-ball-engraving-"+name+".mjs");
    for(const [path,before,after] of plannedEdits) {
        assert(Buffer.byteLength(resolve(path))<=256,path);
        assert.notDeepEqual(before,after,path);
        if(prefix.has(path)) assert.deepEqual(prefix.get(path),before,name+" "+path);
        else original.set(path,before);
        prefix.set(path,after);
    }
}
export const plannedEdits=[...prefix].map(([path,after])=>[path,original.get(path),after]);
assert(!Bun.argv.includes("--apply"));
console.log("CNC Router ball-nose engraving editor candidate composed "+plannedEdits.length+" guarded paths.");
