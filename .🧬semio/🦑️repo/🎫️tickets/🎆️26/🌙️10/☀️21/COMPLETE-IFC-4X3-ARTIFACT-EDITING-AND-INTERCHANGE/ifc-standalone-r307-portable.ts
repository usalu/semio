/** 📐 Freezes IFC2X3 reported area and volume with the accessible quantity name. */
import assert from "node:assert/strict";
import {join} from "node:path";
import {guardedReportedQuantityUpdates,plan} from "./ifc2x3-reported-area-volume-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";

export const app=join(root,"🧪️prototype/app.ts"),html=join(root,"🧪️prototype/index.html"),build=join(root,"🧪️prototype/build.ts");
export const scope="ifc-standalone-reported-area-volume";
export const updates=guardedReportedQuantityUpdates();
export {plan};
assert.equal(updates.size,12);

if(import.meta.main)await standaloneReleaseCommand({app,html,build,updates,scope,plan,planFile:"ifc-standalone-r307-plan.json"});
