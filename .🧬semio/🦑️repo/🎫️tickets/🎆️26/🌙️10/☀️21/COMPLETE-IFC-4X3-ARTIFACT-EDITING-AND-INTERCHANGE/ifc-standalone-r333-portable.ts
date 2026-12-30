/** 📦 Releases exact-source IFC2X3 editing in composite previews. */
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {plan,updates} from "./ifc2x3-composite-material-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {plan,updates};
const directory=join(root,"🧪️prototype");
if(import.meta.main)await standaloneReleaseCommand({
  app:join(directory,"app.ts"),html:join(directory,"index.html"),build:join(directory,"build.ts"),
  scope:"ifc-standalone-composite-material-source",updates,plan,planFile:"ifc-standalone-r333-plan.json",
});
