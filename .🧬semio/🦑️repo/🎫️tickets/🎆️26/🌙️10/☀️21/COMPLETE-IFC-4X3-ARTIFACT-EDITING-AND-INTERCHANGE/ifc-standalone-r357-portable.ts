/** 📦 Composes the validated mixed IFC4 column text and quantity edits. */
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {app,prototype} from "./ifc4-rail-depth-client-candidate.ts";
import {updates as quantities} from "./ifc-standalone-r356-portable.ts";
import {columnQtoMixedTextUpdates} from "./ifc4-column-qto-mixed-text-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export const updates=columnQtoMixedTextUpdates(quantities);
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
export const plan=[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:existsSync(file)?sha(readFileSync(file,"utf8")):null,after:sha(text),bytes:Buffer.byteLength(text)}));
if(import.meta.main)await standaloneReleaseCommand({
  app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
  scope:"ifc-standalone-column-quantity-text-history",updates,plan,planFile:"ifc-standalone-r357-plan.json",
});
