/** 🌬️ Freezes the authored HVAC hard-crease seam preview. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {join,relative} from "node:path";
import {candidate,file,preimage} from "./ifc-seam-normal-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";

export const app=join(root,"🧪️prototype/app.ts"),html=join(root,"🧪️prototype/index.html"),build=join(root,"🧪️prototype/build.ts");
export const scope="ifc-standalone-hvac-seam-normals";
const after=createHash("sha256").update(candidate).digest("hex");
assert.equal(after,"31802893d1fe516ae9c5625bf71e1579901b893e4b5df66747148bc0875deb94");
export const updates=new Map([[file,candidate]]);
export const plan=[{file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:preimage,after,bytes:Buffer.byteLength(candidate)}];

if(import.meta.main)await standaloneReleaseCommand({app,html,build,updates,scope,plan,planFile:"ifc-standalone-r305-plan.json"});
