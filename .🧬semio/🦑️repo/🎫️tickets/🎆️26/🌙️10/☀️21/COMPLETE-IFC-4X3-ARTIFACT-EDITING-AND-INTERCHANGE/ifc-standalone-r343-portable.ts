/** 📦 Composes the owned IFC4 wall quantities and bounded AdvancedBrep source wire. */
import {createHash} from "node:crypto";
import {existsSync, readFileSync} from "node:fs";
import {relative, resolve} from "node:path";
import {app, prototype} from "./ifc4-rail-depth-client-candidate.ts";
import {updates as wallAndWire} from "./ifc-standalone-r342-portable.ts";
import {quantitySetUpdates} from "./ifc4-quantity-set-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export const updates=quantitySetUpdates(wallAndWire);
const digest=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");
export const plan=[...updates].map(([file,text])=>({
  file:relative(process.cwd(),file),before:existsSync(file)?digest(readFileSync(file)):null,
  after:digest(text),bytes:Buffer.byteLength(text),
}));
if(import.meta.main)await standaloneReleaseCommand({
  app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
  scope:"ifc-standalone-wall-quantity-set-and-advanced-wire",updates,plan,planFile:"ifc-standalone-r343-plan.json",
});
