/** 📦 Releases revision-aware body previews and bounded shell recovery together. */
import assert from "node:assert/strict";
import {join,resolve} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import * as recovery from "./ifc-standalone-r331-portable.ts";
import * as selected from "./ifc-selected-revision-preview-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=join(root,"🧪️prototype");
export const plan=[...recovery.plan,...selected.plan];
export const updates=new Map([...recovery.updates,...selected.updates]);
assert.equal(plan.length,updates.size);
for(const entry of plan)assert.ok(updates.has(resolve(entry.file)),entry.file);
if(import.meta.main)await standaloneReleaseCommand({
  app:join(directory,"app.ts"),html:join(directory,"index.html"),build:join(directory,"build.ts"),
  scope:"ifc-standalone-revision-preview-and-bounded-navigation",updates,plan,planFile:"ifc-standalone-r331-plan.json",
});
