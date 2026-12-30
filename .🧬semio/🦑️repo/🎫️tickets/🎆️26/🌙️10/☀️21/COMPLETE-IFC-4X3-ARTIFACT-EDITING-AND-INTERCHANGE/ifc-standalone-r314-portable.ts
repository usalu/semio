/** 🧭 Builds inherited IFC material inspection with visible station and radius keyboard focus. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {guardedInheritedMaterialUpdates,plan as materialPlan} from "./ifc4-inherited-material-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const app=join(root,"🧪️prototype/app.ts");
const html=join(root,"🧪️prototype/index.html");
const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const before=readFileSync(html,"utf8");
const anchor="      :is(button, input, select, textarea, summary, canvas):focus-visible";
const margin="      #station-start, #disk-radius { scroll-margin-block: .5rem; }\n";
assert.equal(hash(before),"ea434e0c639bc9d2b2d177831402b50ca6028f0c4d49ade9613507a0836b38eb");
assert.equal(before.split(anchor).length,2);
assert.equal(hash(readFileSync(new URL("./ifc4-inherited-material-plan.json",import.meta.url))),"5536fe0eb8df0353cb386b22f1e2334e318aa4e1706d0c5fd65c4b40fddf5a00");
const after=before.replace(anchor,margin+anchor);
export const plan=[...materialPlan,{file:relative(process.cwd(),html).replaceAll(String.fromCharCode(92),"/"),before:hash(before),after:hash(after),bytes:Buffer.byteLength(after)}];
export const updates=guardedInheritedMaterialUpdates();
assert.equal(updates.has(html),false);
updates.set(html,after);
export const scope="ifc-standalone-inherited-material-and-focus";
if(import.meta.main)await standaloneReleaseCommand({
  app,html,build:join(root,"🧪️prototype/build.ts"),updates,scope,plan,planFile:"ifc-standalone-r314-plan.json",
});
