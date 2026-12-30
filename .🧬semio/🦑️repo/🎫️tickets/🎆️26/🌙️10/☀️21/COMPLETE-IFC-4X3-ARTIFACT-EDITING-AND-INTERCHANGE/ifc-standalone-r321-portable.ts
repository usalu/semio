/** 📦 Builds IFC2X3 read-only layer usage and accessible forward and backward paging. */
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {materialPanel} from "./ifc-material-pager-focus-overlay.ts";
import {app,edition,r321DomainUpdates} from "./ifc-r321-domain-updates.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export const {updates,plan}=r321DomainUpdates(readFileSync(app,"utf8"),readFileSync(edition,"utf8"),readFileSync(materialPanel,"utf8"));
export const scope="ifc-standalone-ifc2x3-layer-and-material-paging";
if(import.meta.main)await standaloneReleaseCommand({
  app,html:join(root,"🧪️prototype/index.html"),build:join(root,"🧪️prototype/build.ts"),updates,scope,plan,planFile:"ifc-standalone-r321-plan.json",
});
