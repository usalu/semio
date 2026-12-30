/** 🛤️ Freezes native type label authoring and the directly owned fixed-reference gradient preview. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {relative} from "node:path";
import {fixedReferenceUpdates} from "./ifc-fixed-reference-overlay.ts";
import {hash,updates as labels,plan as labelPlan} from "./ifc-standalone-r301-portable.ts";
export {app,html,build,hash} from "./ifc-standalone-r301-portable.ts";

const geometry=fixedReferenceUpdates();
assert.ok([...geometry.keys()].every(file=>!labels.has(file)));
export const scope="ifc-standalone-type-label-and-fixed-reference";
export const updates=new Map([...labels,...geometry]);
export const plan=[...labelPlan,...[...geometry].map(([file,result])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:hash(readFileSync(file)),after:hash(result),bytes:Buffer.byteLength(result)}))];
