import assert from "node:assert/strict";
import {join,relative} from "node:path";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {landBaseProblemsV1,landChangesetV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import {withCorePublicationSnapshotV1} from "./core-publication-snapshot";
import {verifyCoreSteadyBaselineV1} from "./core-steady-baseline";
import {openingRetirementEntriesV1,openingRetirementRowsV1} from "./opening-retirement-rows";
import pins from "./opening-retirement-pins.json";
import {runRecordedRepoV1} from "./repo-recorded-child";
import {releaseRunId,requireSingleLandedBatchV1} from "./release-run-cut";
import {verifyCompactLandToolV1} from "./wait-for-compact-land-tool";

const [coreRun,o1Run,...extra]=process.argv.slice(2);
assert(coreRun&&o1Run&&coreRun!==o1Run&&[coreRun,o1Run].every(id=>releaseRunId.test(id))&&extra.length===0);
const root=process.cwd(),generated=join(import.meta.dirname,"🗑️generated"),stage=join(generated,pins.stage);
const stop=new AbortController(),interrupt=()=>stop.abort();
const hold=preparePersistentPhysicalLockV1(join(generated,"opening-retirement-landing.l"));
type Entry=Readonly<{path:string;op:string;base:string|null;after:string|null}>;
const shape=(rows:readonly Entry[])=>rows.map(({path,op,base,after})=>({path,op,base,after})).sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0);

async function verifyStage(){
 hold.verify();
 stop.signal.throwIfAborted();
 const expected=shape((await openingRetirementEntriesV1(generated)).map(row=>({...row,op:"write"})));
 const change=landChangesetV1(stage);
 assert.deepEqual(shape(change.entries),expected);
 return {change,expected};
}

try{
 assert(hold.tryLock("exclusive"),"Actor opening retirement already has a landing owner");
 process.once("SIGINT",interrupt);
 process.once("SIGTERM",interrupt);
 const core=await verifyCoreSteadyBaselineV1({workspace:root,producerRun:coreRun,o1Run,signal:stop.signal});
 await verifyCompactLandToolV1(root);
 const before=await openingRetirementRowsV1(generated,"before");
 const after=await openingRetirementRowsV1(generated,"after");
 const receipt=await withCorePublicationSnapshotV1(root,before,stop.signal,async beforeSnapshotDigest=>{
  const {change,expected}=await verifyStage();
  assert.deepEqual(landBaseProblemsV1(root,change),[]);
  await verifyCompactLandToolV1(root);
  const landed=await runRecordedRepoV1(root,["land","batch","--json","--no-rebase",relative(root,stage)],stop.signal);
  assert(landed.record.startedAtMs>=core.record.finishedAtMs);
  const committed=requireSingleLandedBatchV1(landed.log,pins.stage);
  assert.deepEqual(shape(committed.entries),expected);
  assert.deepEqual((await verifyStage()).expected,expected);
  return withCorePublicationSnapshotV1(root,after,stop.signal,async afterSnapshotDigest=>{
   assert.notEqual(beforeSnapshotDigest,afterSnapshotDigest);
   return {
    schema:"semio.jack.opening-retirement-landing/v1",
    coreRun,o1Run,batchRun:landed.record.id,stageSha256:pins.stageSha256,beforeSnapshotDigest,afterSnapshotDigest,
   };
  });
 });
 console.log("[jack-opening-retirement-landing] "+JSON.stringify(receipt));
}finally{
 process.removeListener("SIGINT",interrupt);
 process.removeListener("SIGTERM",interrupt);
 hold.close();
}
