/** 📦 Releases the IFC4 depth edit with guarded edition worker dispatch. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {guardedDepthUpdates} from "./ifc4-depth-portable.ts";
import depthPlan from "./ifc4-depth-plan.json";
import {applyEditionEnvelopeGuards} from "./ifc-edition-envelope-guard-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=join(root,"🧪️prototype");
const worker=join(directory,"edition-worker.ts");
const digest=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");
for(const [file,pin] of [
  ["ifc4-depth-plan.json","136cd8ad1422f9d908de4efd7165aa6998a327dff55beee29659a4c7f07ace24"],
  ["ifc4-depth-portable.ts","027ae7192f4f45f062345240dacc0438fb5e9a78395a55ed15d9413d2a101b8d"],
  ["ifc4-depth-integration-overlay.ts","c7632a748bde858d4bd7f1f37cbb5bc5705f8466da6192f9dc84cc4c0c805bd9"],
  ["ifc4-depth-owner.ts","4a75063342986a478ff64fb630818d069bfad910605abe2243e0604cc9755668"],
  ["ifc-edition-envelope-guard-portable.ts","f7de43f0ba8f94bbf2733660a8acf413daf794884d6621bc2c9ab00df0e47571"],
] as const)assert.equal(digest(readFileSync(new URL("./"+file,import.meta.url))),pin,file);

export const updates=guardedDepthUpdates();
const workerSource=updates.get(worker);
assert.ok(workerSource);
const guardedWorker=applyEditionEnvelopeGuards(workerSource);
updates.set(worker,guardedWorker);
export const plan=depthPlan.map(item=>resolve(item.file)===worker
  ?{...item,after:digest(guardedWorker),bytes:Buffer.byteLength(guardedWorker)}
  :item);
assert.equal(plan.length,updates.size);
if(import.meta.main)await standaloneReleaseCommand({
  app:join(directory,"app.ts"),html:join(directory,"index.html"),build:join(directory,"build.ts"),
  scope:"ifc-standalone-column-depth-and-worker-envelopes",updates,plan,planFile:"ifc-standalone-r334-plan.json",
});
