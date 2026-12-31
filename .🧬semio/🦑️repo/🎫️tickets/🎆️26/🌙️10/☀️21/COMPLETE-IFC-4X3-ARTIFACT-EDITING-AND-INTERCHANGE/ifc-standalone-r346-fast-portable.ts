/** 📦 Composes the larger wall proof with reusable STEP statement-tail scanning. */
import {createHash} from "node:crypto";
import {existsSync, readFileSync} from "node:fs";
import {relative, resolve} from "node:path";
import {app, prototype} from "./ifc4-rail-depth-client-candidate.ts";
import {updates as largeUpdates} from "./ifc-standalone-r344-portable.ts";
import {fastRailScanUpdates} from "./ifc4-rail-fast-scan-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const fast=fastRailScanUpdates(largeUpdates);
const reader=resolve(prototype,"../🚪️io/step-reader.ts");
const readerSource=fast.get(reader);
if(readerSource===undefined)throw Error("Missing shared STEP reader update");
export const updates=new Map([[reader,readerSource],...fast]);
const digest=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");
export const plan=[...updates].map(([file,text])=>({
  file:relative(process.cwd(),file),before:existsSync(file)?digest(readFileSync(file)):null,
  after:digest(text),bytes:Buffer.byteLength(text),
}));
if(import.meta.main)await standaloneReleaseCommand({
  app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
  scope:"ifc-standalone-fast-large-wall",updates,plan,planFile:"ifc-standalone-r9346-plan.json",
});
