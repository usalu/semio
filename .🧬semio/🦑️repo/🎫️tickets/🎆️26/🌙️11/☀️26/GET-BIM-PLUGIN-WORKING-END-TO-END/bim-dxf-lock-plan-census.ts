import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { readFileSync } from "node:fs";
import { runtimeParseTomlV1 } from "../../../../../../../🧰️framework/📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import { deriveBimDxfWorkspaceAliasReviewV1 } from "./bim-stage-dxf-workspace-alias.ts";
import { isAbsolute, join } from "node:path";
import { limitsAllRootsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🟦️.ts";
import { asynchronousLimitsInventoryV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/📁️inventory/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🔣️.json";
import { stageLockWorkspacesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock/🫧️owners/🟦️.ts";
import { stageLockPlanV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock/🟦️.ts";

const reviewPin="38d87b46035973542d38d176f89002d425bda2b65c4bc69f1dbeeca60bcde91c";
const [root,mode,...extra]=process.argv.slice(2);
assert.ok(root && isAbsolute(root) && (mode===undefined||mode==="--repair") && extra.length===0,"Provide the actual staged DXF workspace");
const signal=AbortSignal.timeout(45_000);
const sha=(body:Uint8Array)=>Bun.SHA256.hash(body,"hex");
const review=await readFile(join(import.meta.dirname,"bim-dxf-cargo-layer-review-1739.json"),{signal});
assert.equal(sha(review),reviewPin,"DXF review changed");
const changed=(JSON.parse(review.toString("utf8")).changes as Array<{path:string;after:string}>)
  .filter(row=>row.path.endsWith("/Cargo.toml"));
assert.equal(changed.length,2);
const check=async()=>{
  for(const row of changed)assert.equal(sha(await readFile(join(root,row.path),{signal})),row.after,"Unexpected reviewed manifest bytes");
};
await check();
const started=performance.now();
const {manifests}=await asynchronousLimitsInventoryV1(root,limitsAllRootsV1(root),policy,signal);
console.log(JSON.stringify({phase:"inventory",manifests:manifests.length,elapsedMs:Math.round(performance.now()-started)}));
signal.throwIfAborted();
const repaired=mode==="--repair"?await deriveBimDxfWorkspaceAliasReviewV1(import.meta.dirname,signal):undefined;
if(repaired)assert.equal(sha(await readFile(join(root,repaired.row.path),{signal})),repaired.row.before,"Staged owner already differs");
const paths=changed.map(row=>row.path);
if(repaired)paths.push(repaired.row.path);
const owners=stageLockWorkspacesV1(root,manifests,paths,repaired?path=>{
  try{return runtimeParseTomlV1(path===repaired.row.path?repaired.manifest:readFileSync(join(root,path),"utf8")) as any;}
  catch{return undefined;}
}:undefined);
const plan=stageLockPlanV1(owners,new Map(),paths,[],()=>true);
await check();
if(repaired)assert.equal(sha(await readFile(join(root,repaired.row.path),{signal})),repaired.row.before,"Staged owner changed during planning");
const witness={phase:"complete",review:repaired?"projected-repair":"original",workspaces:plan.total,
  affected:plan.regenerate.length,targets:plan.regenerate,elapsedMs:Math.round(performance.now()-started)};
const output=join(import.meta.dirname,"🗑️generated","bim-dxf-repaired-plan-"+Date.now()+".json");
await writeFile(output,JSON.stringify(witness,null,2)+"\n",{flag:"wx",signal});
console.log(JSON.stringify({...witness,targets:plan.regenerate.slice(0,6),output}));
