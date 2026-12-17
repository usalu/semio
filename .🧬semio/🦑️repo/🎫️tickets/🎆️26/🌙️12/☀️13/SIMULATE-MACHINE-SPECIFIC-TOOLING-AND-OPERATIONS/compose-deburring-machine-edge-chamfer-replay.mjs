import assert from "node:assert/strict";
const {plannedEdits:base}=await import("./compose-rotary-hammer-chisel-replay.mjs");
const original=new Map(base.map(([path,before])=>[path,before]));
const prefix=new Map(base.map(([path,,after])=>[path,after]));
async function layer(name,key){
    globalThis[key]=prefix;
    const {plannedEdits}=await import("./stage-deburring-machine-edge-chamfer-"+name+".mjs");
    for(const [path,before,after] of plannedEdits){
        if(prefix.has(path))assert.deepEqual(prefix.get(path),before,path);
        else original.set(path,before);
        prefix.set(path,after);
    }
}
for(const name of ["wire","records","catalogue","flow","semantic","sqlite"])await layer(name,"deburringEdgePrefix");
for(const name of ["replay","replay-law"])await layer(name,"deburringEdgeReplayPrefix");
assert(!Bun.argv.includes("--apply"));
export const plannedEdits=[...prefix].map(([path,after])=>[path,original.get(path),after]);
console.log("Deburring Machine Edge Chamfer replay after Rotary Chisel: "+plannedEdits.length+" guarded paths.");
