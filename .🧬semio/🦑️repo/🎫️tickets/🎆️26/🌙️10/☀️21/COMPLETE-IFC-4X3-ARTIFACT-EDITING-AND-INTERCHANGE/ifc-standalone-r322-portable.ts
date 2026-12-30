/** 📦 Builds source-owned I-profile material dimensions and localized field names. */
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {materialPanel} from "./ifc-material-pager-focus-overlay.ts";
import {r322ProfileUpdates} from "./ifc-r322-profile-updates.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export const {updates,plan}=r322ProfileUpdates(readFileSync(materialPanel,"utf8"));
export const scope="ifc-standalone-i-profile-material-dimensions";
if(import.meta.main)await standaloneReleaseCommand({
  app:join(root,"🧪️prototype/app.ts"),html:join(root,"🧪️prototype/index.html"),build:join(root,"🧪️prototype/build.ts"),
  updates,scope,plan,planFile:"ifc-standalone-r322-plan.json",
});
