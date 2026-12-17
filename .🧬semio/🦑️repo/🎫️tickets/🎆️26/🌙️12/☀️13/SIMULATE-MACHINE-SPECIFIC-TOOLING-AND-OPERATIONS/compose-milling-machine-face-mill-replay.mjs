import assert from "node:assert/strict";
const {plannedEdits:base}=await import("./compose-finishing-booth-spray-fan-editor.mjs");
const original=new Map(base.map(([path,before])=>[path,before]));
const prefix=new Map(base.map(([path,,after])=>[path,after]));
async function layer(name,key){
    globalThis[key]=prefix;
    const {plannedEdits}=await import("./stage-milling-machine-face-mill-"+name+".mjs");
    for(const [path,before,after] of plannedEdits){
        if(prefix.has(path))assert.deepEqual(prefix.get(path),before,path);
        else original.set(path,before);
        prefix.set(path,after);
    }
}
for(const name of ["wire","records","catalogue","flow","semantic","sqlite","sqlite-native-test"])await layer(name,"millingFacePrefix");
for(const name of ["replay","replay-law"])await layer(name,"millingFaceReplayPrefix");
assert(!Bun.argv.includes("--apply"));
export const plannedEdits=[...prefix].map(([path,after])=>[path,original.get(path),after]);
console.log("Milling Machine Face Mill replay after Spray Finish: "+plannedEdits.length+" guarded paths.");
