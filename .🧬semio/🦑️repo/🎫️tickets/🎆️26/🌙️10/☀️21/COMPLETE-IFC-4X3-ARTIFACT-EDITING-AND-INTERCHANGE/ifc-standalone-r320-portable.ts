/** 📦 Builds material layer navigation and localized open space diagnostics. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {app,geometry,r319DomainUpdates} from "./ifc-r319-domain-updates.ts";
import {materialTreeFocusUpdate} from "./ifc-material-tree-focus-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export const {updates,plan}=r319DomainUpdates(readFileSync(app,"utf8"),readFileSync(geometry,"utf8"));
const focus=materialTreeFocusUpdate();
assert.equal(updates.has(focus.file),false);
updates.set(focus.file,focus.after);
plan.push(focus.entry);
export const scope="ifc-standalone-layer-usage-space-and-material-focus";
if(import.meta.main)await standaloneReleaseCommand({
  app,html:join(root,"🧪️prototype/index.html"),build:join(root,"🧪️prototype/build.ts"),
  updates,scope,plan,planFile:"ifc-standalone-r320-plan.json",
});
