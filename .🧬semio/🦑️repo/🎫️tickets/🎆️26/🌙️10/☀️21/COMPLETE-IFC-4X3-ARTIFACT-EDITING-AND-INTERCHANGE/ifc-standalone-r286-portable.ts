/** 🎞️ Native straight section previews and preserved IFC4 thermal source values. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {geometry,sectioned,updates as sectionUpdates} from "./ifc-straight-sectioned-solid-overlay.ts";
import {thermalRelease} from "./ifc4-thermal-release.ts";

const directory=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(directory,"app.ts"),html=join(directory,"index.html"),build=join(directory,"build.ts");
export const scope="ifc-standalone-sectioned-solid-and-thermal";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc4-thermal-release-plan.json"))),"381c8d874cf8e5e9c6358500ae78aa0788e0632862112064bcbe9f23a557831d");
const thermal=thermalRelease();
assert.equal(thermal.removals.size,0);
assert.ok(!existsSync(sectioned));
export const updates=sectionUpdates();
assert.equal(updates.get(geometry)?.includes("ifcStraightSectionedSolidSteps"),true);
for(const [file,source] of thermal.updates){
  const path=resolve(file);
  assert.ok(!updates.has(path),"Unexpected overlapping release file "+file);
  updates.set(path,source);
}
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:existsSync(file)?hash(readFileSync(file)):null,after:hash(result),bytes:Buffer.byteLength(result)}));
