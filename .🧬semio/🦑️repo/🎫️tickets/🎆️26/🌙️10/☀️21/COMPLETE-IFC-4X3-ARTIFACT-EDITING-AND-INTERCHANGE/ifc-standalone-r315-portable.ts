/** 🔍 Builds read-only inspection for IFC4 materials referenced by multiple owners. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {guardedSharedMaterialUpdates,plan} from "./ifc4-shared-type-material-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

function digest(file:string){return createHash("sha256").update(readFileSync(new URL(file,import.meta.url))).digest("hex");}

assert.equal(digest("./ifc4-shared-type-material-plan.json"),"b2c05d18a889f7c9e6f5363871c374c017843b0a54eb4169beef46796b7a0734");
assert.equal(digest("./ifc4-shared-type-material-portable.ts"),"533112e8c92c2d2f844629b3ca4928c90c1a6d1dccd6d27709bd48c6fac92abf");
export {plan};
export const updates=guardedSharedMaterialUpdates();
export const scope="ifc-standalone-ifc4-shared-type-material";
if(import.meta.main)await standaloneReleaseCommand({
  app:join(root,"🧪️prototype/app.ts"),
  html:join(root,"🧪️prototype/index.html"),
  build:join(root,"🧪️prototype/build.ts"),
  updates,scope,plan,planFile:"ifc-standalone-r315-plan.json",
});
