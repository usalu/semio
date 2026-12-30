/** 🧪 Projects the guarded R318 changes over the authenticated R317 virtual source. */
import assert from "node:assert/strict";
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {updates as base,plan as basePlan} from "./ifc-standalone-r317-portable.ts";
import {app,r318GeometryUpdates} from "./ifc-r318-geometry-updates.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const after=base.get(app);
assert.ok(after);
const extra=r318GeometryUpdates(after);
const files=new Map(basePlan.map(row=>[row.file,row]));
for(const row of extra.plan){
  const original=files.get(row.file);
  if(original)assert.equal(original.after,row.before);
  files.set(row.file,{...row,before:original?.before??row.before});
}
const updates=new Map([...base,...extra.updates]),plan=[...files.values()];
assert.equal(updates.size,plan.length);
await standaloneReleaseCommand({
  app,html:join(root,"🧪️prototype/index.html"),build:join(root,"🧪️prototype/build.ts"),
  updates,plan,scope:"ifc-r318-proof",planFile:"ifc-standalone-r318-plan.json",
});
