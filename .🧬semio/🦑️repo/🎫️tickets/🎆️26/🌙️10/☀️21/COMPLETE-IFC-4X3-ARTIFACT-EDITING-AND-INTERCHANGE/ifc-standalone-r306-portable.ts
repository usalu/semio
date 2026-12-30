/** 🏗️ Freezes IFC2X3 reported length editing and the authored HVAC crease preview. */
import assert from "node:assert/strict";
import {app,html,build,updates as hvac,plan as hvacPlan} from "./ifc-standalone-r305-portable.ts";
import {guardedQuantityUpdates,plan as quantityPlan} from "./ifc2x3-quantity-length-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export const scope="ifc-standalone-quantity-length-and-hvac";
const quantity=guardedQuantityUpdates();
assert.equal(quantity.size,12);
assert.ok([...quantity.keys()].every(file=>!hvac.has(file)));
export const updates=new Map([...hvac,...quantity]);
export const plan=[...hvacPlan,...quantityPlan];

if(import.meta.main)await standaloneReleaseCommand({app,html,build,updates,scope,plan,planFile:"ifc-standalone-r306-plan.json"});
