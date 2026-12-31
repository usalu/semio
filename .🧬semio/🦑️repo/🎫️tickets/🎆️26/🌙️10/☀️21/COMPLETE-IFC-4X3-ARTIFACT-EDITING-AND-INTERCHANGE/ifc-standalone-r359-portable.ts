/** 📦 Advertises viewport shortcuts only while their measurement controls are available. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
const prototype=dirname(app),source=readFileSync(app,"utf8");
const anchor=`  if (measuring !== canvas.hasAttribute("aria-keyshortcuts")) {
    if (measuring) canvas.setAttribute("aria-keyshortcuts", "Enter Escape V Shift+V");
    else canvas.removeAttribute("aria-keyshortcuts");
    canvas.setAttribute("aria-describedby", measuring ? "note measure-status measure-keyboard" : "note measure-status");
  }`;
assert.equal(source.split(anchor).length,2);
const revised=source.replace(anchor,`  const shortcuts = measuring ? (measureVertexNext.disabled ? "Enter Escape" : "Enter Escape V Shift+V") : null;
  if (canvas.getAttribute("aria-keyshortcuts") !== shortcuts) {
    if (shortcuts === null) canvas.removeAttribute("aria-keyshortcuts");
    else canvas.setAttribute("aria-keyshortcuts", shortcuts);
  }
  const measurementDescription = measuring ? "note measure-status measure-keyboard" : "note measure-status";
  if (canvas.getAttribute("aria-describedby") !== measurementDescription) canvas.setAttribute("aria-describedby", measurementDescription);`);
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
export const updates=new Map([[app,revised]]);
export const plan=[{file:relative(process.cwd(),app),before:sha(source),after:sha(revised),bytes:Buffer.byteLength(revised)}];
if(import.meta.main)await standaloneReleaseCommand({
  app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
  scope:"ifc-standalone-measurement-shortcut-availability",updates,plan,planFile:"ifc-standalone-r359-plan.json",
});
