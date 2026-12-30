/** 🧪 Projects material keyboard return over the full R319 virtual source. */
import assert from "node:assert/strict";
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {app} from "./ifc-r319-domain-updates.ts";
import {updates as base,plan as basePlan} from "./ifc-r319-virtual-build.ts";
import {materialTreeFocusUpdate} from "./ifc-material-tree-focus-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const focus=materialTreeFocusUpdate();
assert.equal(base.has(focus.file),false);
const updates=new Map(base),plan=[...basePlan,focus.entry];
updates.set(focus.file,focus.after);
export {updates,plan};
if(import.meta.main)await standaloneReleaseCommand({
  app,html:join(root,"🧪️prototype/index.html"),build:join(root,"🧪️prototype/build.ts"),
  updates,plan,scope:"ifc-r320-proof",planFile:"ifc-standalone-r320-plan.json",
});
