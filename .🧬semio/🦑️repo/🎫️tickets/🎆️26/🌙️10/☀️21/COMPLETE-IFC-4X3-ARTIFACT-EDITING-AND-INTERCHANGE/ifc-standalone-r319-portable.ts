/** 📦 Builds IFC4 layer usage and the geometry reason for open space profiles. */
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {app,geometry,r319DomainUpdates} from "./ifc-r319-domain-updates.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export const {updates,plan}=r319DomainUpdates(readFileSync(app,"utf8"),readFileSync(geometry,"utf8"));
export const scope="ifc-standalone-layer-usage-and-open-space";
if(import.meta.main)await standaloneReleaseCommand({
  app,html:join(root,"🧪️prototype/index.html"),build:join(root,"🧪️prototype/build.ts"),
  updates,scope,plan,planFile:"ifc-standalone-r319-plan.json",
});
