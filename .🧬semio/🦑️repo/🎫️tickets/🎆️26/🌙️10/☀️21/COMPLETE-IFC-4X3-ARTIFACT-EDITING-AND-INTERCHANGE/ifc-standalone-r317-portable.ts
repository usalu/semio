/** 🧰 Builds direct IFC4 occurrence materials and persisted local draft framing. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {guardedDirectOccurrenceMaterialUpdates,plan as materialPlan} from "./ifc4-direct-occurrence-material-portable.ts";
import {draftCameraUpdates} from "./ifc-draft-camera-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

function digest(file:string){return createHash("sha256").update(readFileSync(new URL(file,import.meta.url))).digest("hex");}

assert.equal(digest("./ifc4-direct-occurrence-material-portable.ts"),"6dcb6024c6651f822d90311c618fa9521beb4e9919cde1ef9672179c7fb242e0");
assert.equal(digest("./ifc4-direct-occurrence-material-plan.json"),"e515321b6a58dfbd7ee77145beb6a34449e3f35209d21e2e3cef05f771685d73");
assert.equal(digest("./ifc-draft-camera-overlay.ts"),"5a00636e1998e991943d27bf90a29dd3c4b8962e9dd9edde56ee0b4de9421410");

const app=join(root,"🧪️prototype/app.ts");
const material=guardedDirectOccurrenceMaterialUpdates();
const camera=draftCameraUpdates(material);
assert.deepEqual([...camera.updates.keys()].filter(file=>material.has(file)),[app]);
const files=new Map(materialPlan.map(row=>[row.file,row]));
for(const row of camera.plan){
  const overlapping=files.get(row.file);
  if(overlapping)assert.equal(row.before,overlapping.before);
  files.set(row.file,row);
}
export const plan=[...files.values()];
export const updates=new Map([...material,...camera.updates]);
assert.equal(plan.length,updates.size);
export const scope="ifc-standalone-direct-occurrence-and-draft-camera";
if(import.meta.main)await standaloneReleaseCommand({
  app,html:join(root,"🧪️prototype/index.html"),build:join(root,"🧪️prototype/build.ts"),updates,scope,plan,planFile:"ifc-standalone-r317-plan.json",
});
