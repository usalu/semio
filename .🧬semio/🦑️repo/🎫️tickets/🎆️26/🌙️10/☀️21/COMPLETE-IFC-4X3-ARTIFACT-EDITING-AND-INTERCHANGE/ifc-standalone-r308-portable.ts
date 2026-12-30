/** 🌿 Freezes the exact shared-vertex terrain preview over the installed quantity release. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {join,relative} from "node:path";
import {terrainSeparationUpdates,preimage,file} from "./ifc-terrain-separation-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";

export const app=join(root,"🧪️prototype/app.ts"),html=join(root,"🧪️prototype/index.html"),build=join(root,"🧪️prototype/build.ts");
export const scope="ifc-standalone-terrain-separation";
export const updates=terrainSeparationUpdates();
const result=updates.get(file)!;
const after=createHash("sha256").update(result).digest("hex");
assert.equal(after,"7c8bcd0dbf779c09f5b98cbc96624c78a632593453e0f0a80b018fa0bf0d4056");
assert.equal(updates.size,1);
export const plan=[{file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:preimage,after,bytes:Buffer.byteLength(result)}];

if(import.meta.main)await standaloneReleaseCommand({app,html,build,updates,scope,plan,planFile:"ifc-standalone-r308-plan.json"});
