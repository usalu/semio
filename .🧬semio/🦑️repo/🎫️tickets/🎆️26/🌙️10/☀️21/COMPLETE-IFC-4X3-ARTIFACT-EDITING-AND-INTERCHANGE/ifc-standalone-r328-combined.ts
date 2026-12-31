/** 📦 Composes the bounded ring verifier and tab language recovery and IFC4 occurrence material replacement. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import * as ring from "./ifc-ring-directed-bounds-portable.ts";
import * as tabLanguage from "./ifc-offline-tab-language-portable.ts";
import {guardedMaterialReplaceNonAppUpdates,materialReplaceApp,plan as materialPlan} from "./ifc4-material-replace-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=join(root,"🧪️prototype");
const worker=readFileSync(join(directory,"offline-shell-worker.ts"));
assert.equal(createHash("sha256").update(worker).digest("hex"),"07db1c46d055723ea8eff92fbab6ff488aa3add72e3a981a713532e8e9ac6945");
const materialInputs=[
  ["ifc4-material-replace-portable.ts","7037d3494538913e63cdbcc716d1b8d62883509c5663fe3ceb957ceaa400a9f2"],
  ["ifc4-material-replace-plan.json","bd8c51fd2c5b29d8d2693add7f2417537fd171ae9e3e21bfedd5624343dd7a39"],
] as const;
const digest=(body:string|Uint8Array)=>createHash("sha256").update(body).digest("hex");
for(const [path,pin] of materialInputs)assert.equal(digest(readFileSync(new URL("./"+path,import.meta.url))),pin,path);
const app=join(directory,"app.ts");
const before=readFileSync(app,"utf8");
const appRow=materialPlan.find(row=>row.file.endsWith("/app.ts"));
assert.ok(appRow);
assert.equal(digest(before),appRow.before);
const after=materialReplaceApp(before);
assert.equal(digest(after),appRow.after);
assert.equal(Buffer.byteLength(after),appRow.bytes);
const material={updates:new Map([...guardedMaterialReplaceNonAppUpdates(),[app,after]]),plan:materialPlan};
const parts=[ring,tabLanguage,material];
export const updates=new Map(parts.flatMap(part=>[...part.updates]));
export const plan=parts.flatMap(part=>part.plan);
assert.equal(updates.size,plan.length);
assert.equal(new Set(plan.map(row=>row.file)).size,plan.length);

if(import.meta.main)await standaloneReleaseCommand({
  app:join(directory,"app.ts"),html:join(directory,"index.html"),build:join(directory,"build.ts"),
  scope:"ifc-standalone-rings-language-and-occurrence-material",updates,plan,planFile:"ifc-standalone-r8280-plan.json",
});
