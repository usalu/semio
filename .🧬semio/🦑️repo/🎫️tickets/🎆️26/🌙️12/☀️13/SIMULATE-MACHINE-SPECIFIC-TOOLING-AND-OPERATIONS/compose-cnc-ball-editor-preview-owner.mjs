import assert from "node:assert/strict";
import {resolve} from "node:path";
const {plannedEdits:lower}=await import("./compose-workshop-test-owner-ball.mjs");
const prefix=new Map(lower.map(([path,,after])=>[path,after]));
const original=new Map(lower.map(([path,before])=>[path,before]));
globalThis.placementPreviewPrefix=prefix;
const {plannedEdits:preview}=await import("./stage-placement-preview-owner.mjs");
for(const [path,before,after] of preview) {
    assert(Buffer.byteLength(resolve(path))<=256,path);
    if(prefix.has(path)) assert.deepEqual(prefix.get(path),before,path);
    else original.set(path,before);
    prefix.set(path,after);
}
export const plannedEdits=[...prefix].map(([path,after])=>[path,original.get(path),after]);
console.log("Engraving with split workshop tests and preview ownership has "+plannedEdits.length+" guarded paths.");
