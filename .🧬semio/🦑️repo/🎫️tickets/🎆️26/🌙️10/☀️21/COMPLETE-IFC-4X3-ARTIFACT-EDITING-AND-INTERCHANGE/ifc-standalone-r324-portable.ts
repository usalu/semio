/** 📦 Builds the publishable standalone IFC shell with verified offline reopening. */
import {offlineBuild} from "./ifc-offline-shell-build.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";
export const {updates,plan}=offlineBuild;
if(import.meta.main)await standaloneReleaseCommand({...offlineBuild,scope:"ifc-standalone-offline-shell",planFile:"ifc-standalone-r324-plan.json"});
