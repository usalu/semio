/** 📦 Composes the owned IFC4 inch and foot column workflow and its exact worker wire. */
import {createHash} from "node:crypto";
import {existsSync, readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
import {app,prototype} from "./ifc4-rail-depth-client-candidate.ts";
import {railOwnerPath} from "./ifc4-rail-depth-transport.ts";
import {columnImperialUpdates} from "./ifc4-column-imperial-overlay.ts";
import {inchColumnTransportUpdates} from "./ifc4-inch-column-transport-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const largeScanner=resolve(dirname(railOwnerPath),"wall-large-source.ts");
const base=existsSync(largeScanner)?new Map<string,string>():(await import("./ifc-standalone-r347-portable.ts")).updates;
export const updates=inchColumnTransportUpdates(columnImperialUpdates(base));
const digest=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");
export const plan=[...updates].map(([file,text])=>({
  file:relative(process.cwd(),file),before:existsSync(file)?digest(readFileSync(file)):null,
  after:digest(text),bytes:Buffer.byteLength(text),
}));
if(import.meta.main)await standaloneReleaseCommand({
  app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
  scope:"ifc-standalone-imperial-column-depth",updates,plan,planFile:"ifc-standalone-r348-plan.json",
});
