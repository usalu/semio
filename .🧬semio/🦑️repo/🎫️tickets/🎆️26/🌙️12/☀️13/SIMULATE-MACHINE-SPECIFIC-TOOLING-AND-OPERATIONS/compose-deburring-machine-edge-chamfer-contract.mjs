import assert from "node:assert/strict";
const {plannedEdits:base}=await import("./compose-rotary-hammer-chisel-channel-archive.mjs");
const original=new Map(base.map(([path,before])=>[path,before]));
const prefix=new Map(base.map(([path,,after])=>[path,after]));
globalThis.deburringEdgePrefix=prefix;
for(const name of ["wire","records","catalogue","flow","semantic","sqlite"]){
    const {plannedEdits}=await import("./stage-deburring-machine-edge-chamfer-"+name+".mjs");
    for(const [path,before,after] of plannedEdits){
        if(prefix.has(path))assert.deepEqual(prefix.get(path),before,path);
        else original.set(path,before);
        prefix.set(path,after);
    }
}
assert(!Bun.argv.includes("--apply"));
export const plannedEdits=[...prefix].map(([path,after])=>[path,original.get(path),after]);
console.log("Deburring Machine Edge Chamfer schema and catalogue after Rotary Chisel: "+plannedEdits.length+" guarded paths.");
