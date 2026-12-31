/** 📦 Composes the faster bounded wall proof and accessible verified wire controls. */
import {createHash} from "node:crypto";
import {existsSync, readFileSync} from "node:fs";
import {relative, resolve} from "node:path";
import {app, prototype} from "./ifc4-rail-depth-client-candidate.ts";
import {updates as fastUpdates} from "./ifc-standalone-r346-fast-portable.ts";
import {wireAccessibilityUpdates} from "./ifc-wire-accessibility-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export const updates=wireAccessibilityUpdates(fastUpdates);
const digest=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");
export const plan=[...updates].map(([file,text])=>({
  file:relative(process.cwd(),file),before:existsSync(file)?digest(readFileSync(file)):null,
  after:digest(text),bytes:Buffer.byteLength(text),
}));
if(import.meta.main)await standaloneReleaseCommand({
  app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
  scope:"ifc-standalone-fast-large-wall-and-accessible-wire",updates,plan,planFile:"ifc-standalone-r346-plan.json",
});
