/** 🧰 Composes exact independent station and mass plans for pre-installation testing. */
import assert from "node:assert/strict";
import {updates as gradient,plan as gradientPlan} from "./ifc-standalone-r296-portable.ts";
import {updates as mass,plan as massPlan} from "./ifc-standalone-r297-portable.ts";
export {app,html,build,hash} from "./ifc-standalone-r297-portable.ts";

assert.ok([...mass.keys()].every(file=>!gradient.has(file)));
export const scope="ifc-standalone-gradient-and-mass-candidate";
export const updates=new Map([...gradient,...mass]);
export const plan=[...gradientPlan,...massPlan];
