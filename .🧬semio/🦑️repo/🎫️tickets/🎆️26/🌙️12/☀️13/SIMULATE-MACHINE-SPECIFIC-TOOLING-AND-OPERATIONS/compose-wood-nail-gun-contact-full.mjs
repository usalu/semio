import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
const prefix=new Map(), first=new Map();
if (Bun.argv.includes("--with-cnc")) {
 const cnc=await import("./compose-cnc-router-slot-full.mjs");
 for(const [path,before,after] of cnc.plannedEdits){first.set(path,before);prefix.set(path,after)}
}
globalThis.woodNailGunPrefix=prefix;
const layers=[
 "stage-wood-nail-gun-contact-records.mjs","stage-wood-nail-gun-contact-wire.mjs",
 "stage-wood-nail-gun-catalogue.mjs","stage-analytic-nail-boundary.mjs","stage-wood-nail-gun-native-owners.mjs",
 "stage-wood-nail-gun-replay.mjs","stage-wood-nail-gun-placement.mjs",
 "stage-wood-nail-gun-contact-flow.mjs","stage-wood-nail-gun-contact-semantic.mjs",
 "stage-wood-nail-gun-contact-presentation.mjs","stage-wood-nail-gun-contact-tests.mjs",
 "stage-wood-nail-gun-sqlite.mjs","stage-wood-nail-gun-sqlite-native-test.mjs","stage-wood-nail-gun-sqlite-public-test.mjs",
 "stage-wood-nail-gun-direct.mjs","stage-wood-nail-gun-world.mjs","stage-wood-nail-gun-preview.mjs",
];
for(const name of layers){
 const {plannedEdits}=await import("./"+name);assert(Array.isArray(plannedEdits),name);
 for(const [path,before,after] of plannedEdits){
  assert(Buffer.byteLength(resolve(path))<=256,path);assert.notDeepEqual(before,after,path);
  if(prefix.has(path))assert.deepEqual(prefix.get(path),before,name+": "+path);else first.set(path,before);
  prefix.set(path,after);
 }
}
export const plannedEdits=Array.from(prefix,([path,after])=>[path,first.get(path),after]);
for(const [path,before] of plannedEdits){
 const live=await readFile(path,Buffer.isBuffer(before)?undefined:"utf8").catch(e=>{if(e.code==="ENOENT")return null;throw e});
 assert.deepEqual(live,before,path+" changed while composing");
}
assert(!Bun.argv.includes("--apply"));console.log("Full Nail candidate guarded: "+plannedEdits.length+" paths.");
