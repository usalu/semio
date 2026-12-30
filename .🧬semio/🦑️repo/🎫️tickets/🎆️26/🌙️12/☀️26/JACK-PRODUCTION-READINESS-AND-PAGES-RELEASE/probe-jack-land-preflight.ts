import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import { performance } from "node:perf_hooks";
import { landCacheDirectoryV1, landChangesetV1, landMergeGitV1, readLandPolicyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import { landSettleBasesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧭️flow/🟦️.ts";
import { landClaimLinesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🛎️claims/🟦️.ts";
import { landTakenBackGateV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🕰️taken-back/🟦️.ts";
import { landLiveGapsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🩺️live-gaps/🟦️.ts";
import { waitForHealthyTreeV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🚒️edit-health/⏳️wait/🟦️.ts";

const [id, option, ...extra] = process.argv.slice(2);
assert(["mm","mp","r","nd"].includes(id!) && extra.length===0 && (option===undefined || option==="--include-live-gaps"));
const root=process.cwd();
const generated=join(import.meta.dirname,"🗑️generated");
const stage=join(generated,id!);
const language="en", environment=process.env, notice=console.log;
const limits=readLandPolicyV1();
const before=landChangesetV1(stage,limits);
const deadline = AbortSignal.timeout(90_000);
const clock = () => performance.now();

async function observe<T>(name:string, work:()=>T|Promise<T>):Promise<T> {
  const started=clock();
  notice(name+" started");
  deadline.throwIfAborted();
  const result=await work();
  notice(name+" ended after "+Math.round(clock()-started)+" ms");
  deadline.throwIfAborted();
  return result;
}

const settled=await observe("Base settlement",()=>landSettleBasesV1(root,stage,before,false,landMergeGitV1,notice,language));
assert.deepEqual(settled.problems,[]);
const changeset=settled.changeset, paths=changeset.entries.map(row=>row.path);
const claims=await observe("Claim warnings",()=>landClaimLinesV1(root,environment,changeset.stage.lane,paths,language,Date.now()));
for(const line of claims)notice(line);
await observe("Tree health",()=>waitForHealthyTreeV1({root,environment,operation:"land",paths,languages:[language],say:notice,signal:deadline}));
const history=await observe("Prior landing history",()=>landTakenBackGateV1({
  root,changeset,stages:dirname(stage),cacheDirectory:landCacheDirectoryV1(root,environment,limits),now:Date.now(),language,notice,limits,
}));
assert.deepEqual(history,[]);
if(option==="--include-live-gaps") {
  const gaps=await observe("Live checkout gaps",()=>landLiveGapsV1({
    root,changeset,environment,language,notice,signal:deadline,log:join(generated,id+"-pre-overlay-live-gaps-"+process.pid+".txt"),
  }));
  assert.deepEqual(gaps,[]);
}
notice("The diagnostic completed without requesting an overlay or applying bytes.");
