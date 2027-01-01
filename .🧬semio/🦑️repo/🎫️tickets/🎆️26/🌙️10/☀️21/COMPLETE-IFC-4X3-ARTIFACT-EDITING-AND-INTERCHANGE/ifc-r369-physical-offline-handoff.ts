/** 🔁 Verifies the pinned staged R369 upgrade and native draft recovery after origin loss. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const publication="20261231T191123834Z-23945-cfl5bd";
const oldPin="9b6e2640b1c7fe54c64576928e11d4ead07e86f42af3a5303275331736694dfc";
const pin="8b3ae78d4953dd5db45c30b3dbb63dde03b94cb3a89ca131b907ed0b4b7890d8";
const old=resolve(import.meta.dirname,"🗑️generated/r366-owner-auth");
const checkout="/Users/ueli/Documents/ifc.semio-tech.com";
const log=resolve(".cache/f/runs",publication,"run.json");
const deadline=performance.now()+10_800_000;
for(;;){
 const outcome=await Bun.file(log).json();
 assert.equal(outcome.id,publication);
 if(outcome.state!=="running"){
  assert.equal(outcome.state,"finished");assert.equal(outcome.exitCode,0);break;
 }
 assert.ok(performance.now()<deadline,"R369 publication remains in progress");
 await Bun.sleep(15_000);
}
await Promise.all([readPinnedStandaloneIfcSite(old,oldPin),readPinnedStandaloneIfcSite(checkout,pin)]);
const run=Bun.spawn(["repo","tools","exec","bun","--",
 resolve(import.meta.dirname,"ifc-r359-column-release-handoff.ts"),old,oldPin,checkout,pin],
 {env:{...process.env,IFC_HANDOFF_WALL:"1"},stdin:"inherit",stdout:"inherit",stderr:"inherit"});
assert.equal(await run.exited,0);
await readPinnedStandaloneIfcSite(checkout,pin);
console.log(JSON.stringify({physical:checkout,from:oldPin,to:pin,nativeDraftHandoff:true}));
