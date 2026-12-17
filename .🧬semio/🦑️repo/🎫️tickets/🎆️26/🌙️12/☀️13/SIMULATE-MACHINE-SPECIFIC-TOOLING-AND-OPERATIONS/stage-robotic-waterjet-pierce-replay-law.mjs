import assert from "node:assert/strict";
import {makePhysicalReplayLaw} from "./make-physical-replay-law.mjs";
const dir=import.meta.dir;
const corpus=await Bun.file(dir+"/robotic-waterjet-pierce.json").json();
const pairs=Object.keys(corpus.nozzle).map(k=>k.replace(/[A-Z]/g,c=>"_"+c.toLowerCase())+':number("'+k+'")');
const template=await Bun.file(dir+"/robotic-waterjet-pierce-replay-law.rs").text();
assert.equal(template.split("/* calibrated nozzle */").length,2);
const edited=await makePhysicalReplayLaw(globalThis.waterjetPierceReplayPrefix,{
    folder:"💧️waterjet-pierce",module:"waterjet_pierce_replay",fixture:"robotic-waterjet-pierce.json",law:"robotic-waterjet-pierce-replay-law.rs",
});
export const plannedEdits=edited.map(([path,before,after])=>[path,before,path.endsWith("/💧️waterjet-pierce/🦀️.rs")?after.replace("/* calibrated nozzle */",pairs.join(",")+","):after]);
