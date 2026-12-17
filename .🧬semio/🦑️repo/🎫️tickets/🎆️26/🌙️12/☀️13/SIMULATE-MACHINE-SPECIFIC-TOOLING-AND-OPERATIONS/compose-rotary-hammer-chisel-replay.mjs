import assert from "node:assert/strict";
const {plannedEdits:base}=await import("./compose-milling-machine-face-mill-replay.mjs");
const original=new Map(base.map(([path,before])=>[path,before]));
const prefix=new Map(base.map(([path,,after])=>[path,after]));
async function layer(file,key){
    globalThis[key]=prefix;
    const {plannedEdits}=await import("./"+file+".mjs");
    for(const [path,before,after] of plannedEdits){
        if(prefix.has(path))assert.deepEqual(prefix.get(path),before,path);
        else original.set(path,before);
        prefix.set(path,after);
    }
}
for(const name of ["wire","records","catalogue","flow","semantic","sqlite","sqlite-native-test"])await layer("stage-rotary-hammer-chisel-channel-"+name,"rotaryChiselPrefix");
for(const name of ["replay","replay-law"])await layer("stage-rotary-hammer-chisel-"+name,"rotaryChiselReplayPrefix");
assert(!Bun.argv.includes("--apply"));
export const plannedEdits=[...prefix].map(([path,after])=>[path,original.get(path),after]);
console.log("Rotary Hammer chisel channel replay after Face Mill: "+plannedEdits.length+" guarded paths.");
