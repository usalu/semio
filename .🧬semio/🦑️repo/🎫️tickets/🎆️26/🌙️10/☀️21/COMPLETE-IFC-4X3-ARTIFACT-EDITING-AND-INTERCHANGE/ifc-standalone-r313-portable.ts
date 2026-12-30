/** 🛁 Builds the IFC4 occurrence’s inherited material inspector over verified R312 source. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {guardedInheritedMaterialUpdates,plan} from "./ifc4-inherited-material-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

assert.equal(createHash("sha256").update(readFileSync(new URL("./ifc4-inherited-material-plan.json",import.meta.url))).digest("hex"),"5536fe0eb8df0353cb386b22f1e2334e318aa4e1706d0c5fd65c4b40fddf5a00");
export {plan};
export const updates=guardedInheritedMaterialUpdates();
export const scope="ifc-standalone-ifc4-inherited-material";
if(import.meta.main)await standaloneReleaseCommand({
  app:join(root,"🧪️prototype/app.ts"),
  html:join(root,"🧪️prototype/index.html"),
  build:join(root,"🧪️prototype/build.ts"),
  updates,scope,plan,planFile:"ifc-standalone-r313-plan.json",
});
