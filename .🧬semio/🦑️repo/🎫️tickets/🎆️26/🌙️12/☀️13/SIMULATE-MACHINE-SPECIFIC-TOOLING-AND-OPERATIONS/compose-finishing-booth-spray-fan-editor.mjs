import assert from "node:assert/strict";
const {plannedEdits:base}=await import("./compose-concrete-surface-grinder-editor.mjs");
const original=new Map(base.map(([path,before])=>[path,before]));
const prefix=new Map(base.map(([path,,after])=>[path,after]));
async function layer(name,key) {
    globalThis[key]=prefix;
    const {plannedEdits}=await import("./stage-finishing-booth-spray-fan-"+name+".mjs");
    for(const [path,before,after] of plannedEdits){
        if(prefix.has(path))assert.deepEqual(prefix.get(path),before,path);
        else original.set(path,before);
        prefix.set(path,after);
    }
}
for(const name of ["wire","records","catalogue","flow","semantic","sqlite"])await layer(name,"finishingSprayPrefix");
for(const name of ["replay","replay-law"])await layer(name,"finishingSprayReplayPrefix");
for(const name of ["editor","actions","interaction","preview","presentation","editor-law"])await layer(name,"finishingSprayEditorPrefix");
globalThis.placementPreviewPrefix=prefix;
for(const [path,before,after] of (await import("./stage-glue-grinder-placement-preview-owner.mjs")).plannedEdits) {
    if(prefix.has(path))assert.deepEqual(prefix.get(path),before,path);
    else original.set(path,before);
    prefix.set(path,after);
}
assert(!Bun.argv.includes("--apply"));
export const plannedEdits=[...prefix].map(([path,after])=>[path,original.get(path),after]);
console.log("Finishing Booth spray fan editor after Surface Grinder: "+plannedEdits.length+" guarded paths.");
