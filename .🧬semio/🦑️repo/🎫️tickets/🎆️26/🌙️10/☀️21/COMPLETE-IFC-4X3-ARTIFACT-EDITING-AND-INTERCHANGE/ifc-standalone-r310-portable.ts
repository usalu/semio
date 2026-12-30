/** 🧱 Rebuilds the verified private IFC2X3 material editor over the ordinary renderer. */
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {guardedMaterialUpdates,plan} from "./ifc2x3-direct-material-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {plan};
export const updates=guardedMaterialUpdates();
export const scope="ifc-standalone-ifc2x3-direct-material";
if(import.meta.main)await standaloneReleaseCommand({
  app:join(root,"🧪️prototype/app.ts"),
  html:join(root,"🧪️prototype/index.html"),
  build:join(root,"🧪️prototype/build.ts"),
  updates,scope,plan,planFile:"ifc-standalone-r310-plan.json",
});
