/** 🧪 Projects keyboard material-page traversal over authenticated R320 source. */
import assert from "node:assert/strict";
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {app} from "./ifc-r319-domain-updates.ts";
import {updates as base,plan as basePlan} from "./ifc-standalone-r320-portable.ts";
import {materialPanel,materialPagerFocusUpdate} from "./ifc-material-pager-focus-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const body=base.get(materialPanel);
assert.ok(body);
const next=materialPagerFocusUpdate(body);
const prior=basePlan.find(row=>row.file===next.entry.file);
assert.equal(prior?.after,next.entry.before);
const updates=new Map(base),plan=basePlan.map(row=>row===prior?{...next.entry,before:row.before}:row);
updates.set(next.file,next.after);
await standaloneReleaseCommand({
  app,html:join(root,"🧪️prototype/index.html"),build:join(root,"🧪️prototype/build.ts"),
  updates,plan,scope:"ifc-material-pager-proof",planFile:"ifc-standalone-r321-plan.json",
});
