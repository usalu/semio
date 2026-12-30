/** 🧪 Projects the guarded I-profile details over the R321 virtual sources. */
import assert from "node:assert/strict";
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {updates as base,plan as basePlan} from "./ifc-standalone-r321-portable.ts";
import {materialPanel} from "./ifc-material-pager-focus-overlay.ts";
import {r322ProfileUpdates} from "./ifc-r322-profile-updates.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const panel=base.get(materialPanel);
assert.ok(panel);
const extra=r322ProfileUpdates(panel);
const files=new Map(basePlan.map(row=>[row.file,row]));
for(const row of extra.plan){
  const original=files.get(row.file);
  if(original)assert.equal(original.after,row.before);
  files.set(row.file,{...row,before:original?original.before:row.before});
}
const updates=new Map([...base,...extra.updates]),plan=[...files.values()];
assert.equal(updates.size,plan.length);
await standaloneReleaseCommand({
  app:join(root,"🧪️prototype/app.ts"),html:join(root,"🧪️prototype/index.html"),build:join(root,"🧪️prototype/build.ts"),
  updates,plan,scope:"ifc-r322-proof",planFile:"ifc-standalone-r322-plan.json",
});
