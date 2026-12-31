/** 📦 Composes the owned IFC4 wall edits with bounded AdvancedBrep source wire preview. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync, readFileSync} from "node:fs";
import {relative, resolve} from "node:path";
import {app, prototype} from "./ifc4-rail-depth-client-candidate.ts";
import {updates as wallUpdates} from "./ifc-standalone-r341-portable.ts";
import {updates as wireUpdates} from "./ifc-wire-role-r339-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export const updates=new Map(wallUpdates);
for(const [file,text] of wireUpdates) {
  assert.ok(!updates.has(file),file);
  updates.set(file,text);
}
const digest=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");
export const plan=[...updates].map(([file,text])=>({
  file:relative(process.cwd(),file),before:existsSync(file)?digest(readFileSync(file)):null,
  after:digest(text),bytes:Buffer.byteLength(text),
}));
if(import.meta.main)await standaloneReleaseCommand({
  app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
  scope:"ifc-standalone-wall-millimetres-advanced-side-wire",updates,plan,planFile:"ifc-standalone-r342-plan.json",
});
