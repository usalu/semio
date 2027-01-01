/** 🧵 Composes source-owned texture previews and earlier-edition startup recovery. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { existsSync,readFileSync } from "node:fs";
import { dirname,relative,resolve } from "node:path";
import { plan as basePlan,updates as base } from "./ifc-standalone-r368-portable.ts";
import { texturePreviewUpdates } from "./ifc-texture-preview-ownership-overlay.ts";
import { sourceFile } from "./ifc-texture-identity-overlay.ts";
import { appPath } from "./ifc-keyboard-snapshot-overlay.ts";
import { standaloneReleaseCommand } from "./ifc-standalone-release-command.ts";

const digest=(text:string)=>createHash("sha256").update(text).digest("hex");
const prototype=dirname(appPath);
const texturePaths=[sourceFile,resolve(prototype,"render.ts"),resolve(prototype,"texture.ts")];
export const updates=texturePreviewUpdates(base);
assert.equal(base.size,17);
assert.equal(updates.size,20);
assert.deepEqual([...updates].filter(([file,text])=>base.has(file)&&text!==base.get(file)).map(([file])=>file),[appPath]);
assert.deepEqual([...updates.keys()].filter(file=>!base.has(file)).filter(file=>existsSync(file)).sort(),texturePaths.sort());
const retired=basePlan.filter(row=>row.after===null);
assert.equal(retired.length,2);
for(const entry of retired)assert.equal(entry.before,null,entry.file);
export const plan=[...[...updates].map(([file,text])=>({
 file:relative(process.cwd(),file),before:existsSync(file)?digest(readFileSync(file,"utf8")):null,after:digest(text),bytes:Buffer.byteLength(text),
}))];
if(import.meta.main)await standaloneReleaseCommand({
 app:appPath,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
 scope:"ifc-standalone-earlier-open-and-source-owned-texture",updates,plan,planFile:"ifc-standalone-r369-plan.json",
});
