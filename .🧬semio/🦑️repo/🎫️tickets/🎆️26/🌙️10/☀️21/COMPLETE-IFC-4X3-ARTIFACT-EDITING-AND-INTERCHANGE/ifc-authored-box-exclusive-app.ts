/** 📦 Composes exclusive face ownership over the exact mapped candidate. */
import {dirname,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {updates as mappedUpdates} from "./ifc-authored-box-mapped-app.ts";
import {worldPath} from "./ifc-authored-planar-world-overlay.ts";
import {exclusivePlanarWorldSource} from "./ifc-authored-box-exclusive-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";
export const updates=new Map(mappedUpdates);updates.set(worldPath,exclusivePlanarWorldSource());
const root=dirname(appPath);
if(import.meta.main)await standaloneReleaseCommand({app:appPath,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),scope:"ifc-authored-box-exclusive-virtual",updates,plan:[],planFile:"ifc-standalone-r997-plan.json"});
