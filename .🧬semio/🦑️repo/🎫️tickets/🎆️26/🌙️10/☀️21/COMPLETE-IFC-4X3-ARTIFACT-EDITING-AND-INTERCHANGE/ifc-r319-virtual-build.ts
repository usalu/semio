/** 🧪 Projects the guarded R319 changes over authenticated R318 source postimages. */
import assert from "node:assert/strict";
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {updates as base,plan as basePlan} from "./ifc-standalone-r318-portable.ts";
import {app,geometry,r319DomainUpdates} from "./ifc-r319-domain-updates.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const appBody=base.get(app),geometryBody=base.get(geometry);
assert.ok(appBody&&geometryBody);
const extra=r319DomainUpdates(appBody,geometryBody);
const files=new Map(basePlan.map(row=>[row.file,row]));
for(const row of extra.plan){
  const original=files.get(row.file);
  if(original)assert.equal(original.after,row.before);
  files.set(row.file,{...row,before:original?.before??row.before});
}
const updates=new Map([...base,...extra.updates]),plan=[...files.values()];
assert.equal(updates.size,plan.length);
export {updates,plan};
if(import.meta.main)await standaloneReleaseCommand({
  app,html:join(root,"🧪️prototype/index.html"),build:join(root,"🧪️prototype/build.ts"),
  updates,plan,scope:"ifc-r319-proof",planFile:"ifc-standalone-r319-plan.json",
});
