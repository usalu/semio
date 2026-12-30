/** 🏗️ Builds the source-owned Structural preview with startup reconnection on R310. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {plan as structuralPlan,updates as structuralUpdates} from "./ifc-structural-portable.ts";
import {plan as startupPlan,updates as startupUpdates} from "./ifc-standalone-startup-recovery-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

assert.equal(createHash("sha256").update(JSON.stringify(structuralPlan)).digest("hex"),"bccabf99b96f54252ef85abed8c115b81b5e9f3a5732426b47110c6518bc1c88");
export const plan=[...structuralPlan,...startupPlan];
export const updates=new Map([...structuralUpdates,...startupUpdates]);
export const scope="ifc-standalone-structural-startup-recovery";
assert.equal(updates.size,plan.length);
if(import.meta.main)await standaloneReleaseCommand({
  app:join(root,"🧪️prototype/app.ts"),
  html:join(root,"🧪️prototype/index.html"),
  build:join(root,"🧪️prototype/build.ts"),
  updates,scope,plan,planFile:"ifc-standalone-r311-plan.json",
});
