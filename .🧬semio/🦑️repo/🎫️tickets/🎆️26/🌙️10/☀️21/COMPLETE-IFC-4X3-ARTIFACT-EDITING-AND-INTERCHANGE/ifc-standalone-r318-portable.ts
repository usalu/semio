/** 🧭 Builds AdvancedBrep explanations and restores clean IFC4.3 drafts through their source worker. */
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {app,r318GeometryUpdates} from "./ifc-r318-geometry-updates.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export const {updates,plan}=r318GeometryUpdates(readFileSync(app,"utf8"));
export const scope="ifc-standalone-advanced-boundary-and-clean-draft";
if(import.meta.main)await standaloneReleaseCommand({
  app,html:join(root,"🧪️prototype/index.html"),build:join(root,"🧪️prototype/build.ts"),updates,scope,plan,planFile:"ifc-standalone-r318-plan.json",
});
