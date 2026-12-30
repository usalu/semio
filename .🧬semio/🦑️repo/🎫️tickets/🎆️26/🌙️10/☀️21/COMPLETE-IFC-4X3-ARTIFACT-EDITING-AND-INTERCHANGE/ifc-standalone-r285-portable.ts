/** 🎛️ Composes the isolated STEP preview with native IFC4 radian authoring. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname,join,relative,resolve} from "node:path";
import {app,html,build,hash,updates as split} from "./ifc-step-split-portable.ts";
import {editionSource,workerSource} from "./ifc-step-worker-transport-overlay.ts";
import {splitEditionSource} from "./ifc-step-split-version-overlay.ts";
import {angleRelease} from "./ifc4-angle-release.ts";

export {app,html,build,hash};
export const scope="ifc-standalone-step-preview-and-angle";
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc4-angle-release-plan.json"))),"3fea342c2d9d6d9dc62d8f065e9a530425b7f4f2ed4701dabd4d6b5e84b3efb2");
const angle=angleRelease();
assert.equal(angle.removals.size,0);
const edition=join(dirname(app),"edition.ts"),worker=join(dirname(app),"edition-worker.ts");
export const updates=new Map(split);
for(const [file,source] of angle.updates){
  const path=resolve(file);
  if(path===edition)updates.set(path,splitEditionSource(editionSource(source)));
  else if(path===worker)updates.set(path,workerSource(source));
  else{
    assert.ok(!updates.has(path),"Unexpected overlapping release file "+file);
    updates.set(path,source);
  }
}
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:hash(readFileSync(file)),after:hash(result),bytes:Buffer.byteLength(result)}));
