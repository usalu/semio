/** 📦 Composes the native IFC4 millimetre transaction and source-proof reuse. */
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {relative, resolve} from "node:path";
import {app, prototype} from "./ifc4-rail-depth-client-candidate.ts";
import {updates as millimetreUpdates} from "./ifc4-rail-mm-portable.ts";
import {railPassUpdates} from "./ifc4-rail-proof-passes.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const digest=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");
export const updates=railPassUpdates(millimetreUpdates);
export const plan=[...updates].map(([file,text])=>({
  file:relative(process.cwd(),file),before:digest(readFileSync(file)),after:digest(text),bytes:Buffer.byteLength(text),
}));
if(import.meta.main)await standaloneReleaseCommand({
  app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
  scope:"ifc-standalone-ifc4-wall-millimetres-proof-reuse",updates,plan,planFile:"ifc-standalone-r341-plan.json",
});
