/** 🛁 Builds the native direct IFC4 type material editor over verified R311 source. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {guardedTypeMaterialUpdates,plan} from "./ifc4-type-material-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

assert.equal(createHash("sha256").update(readFileSync(new URL("./ifc4-type-material-plan.json",import.meta.url))).digest("hex"),"015ee96686b138d647ae3c708b223494e74aba0fcf5e8852b0d873f66cae7a22");
export {plan};
export const updates=guardedTypeMaterialUpdates();
export const scope="ifc-standalone-ifc4-type-material";
if(import.meta.main)await standaloneReleaseCommand({
  app:join(root,"🧪️prototype/app.ts"),
  html:join(root,"🧪️prototype/index.html"),
  build:join(root,"🧪️prototype/build.ts"),
  updates,scope,plan,planFile:"ifc-standalone-r312-plan.json",
});
