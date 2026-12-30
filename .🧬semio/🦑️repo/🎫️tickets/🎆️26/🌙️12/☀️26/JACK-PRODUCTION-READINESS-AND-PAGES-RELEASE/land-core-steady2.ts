import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {join,relative} from "node:path";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {landBaseProblemsV1,landChangesetV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import {verifyCore2PriorEntriesV1} from "./core2-prior";
import {publicationRowsForCore2V1} from "./core2-publication-rows";
import {withCorePublicationSnapshotV1} from "./core-publication-snapshot";
import {readCompletedRepoRunV1,runRecordedRepoV1} from "./repo-recorded-child";
import {releaseRunId,requireSingleLandedBatchV1} from "./release-run-cut";
import {verifyCompactLandToolV1} from "./wait-for-compact-land-tool";
import pins from "./core2-steady-pins.json";

const [priorRun,...extra]=process.argv.slice(2);
assert(priorRun&&releaseRunId.test(priorRun)&&extra.length===0);
const root=process.cwd(),generated=join(import.meta.dirname,"🗑️generated"),stage=join(generated,"pw2");
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const batch=(id:"o12"|"pw2")=>["land","batch","--json","--no-rebase",relative(root,join(generated,id))];
const order=(pathA:string,pathB:string)=>pathA<pathB?-1:pathA>pathB?1:0;
const shape=(rows:readonly Readonly<{path:string;op:string;base:string|null;after:string|null}>[])=>rows.map(({path,op,base,after})=>({path,op,base,after})).sort((a,b)=>order(a.path,b.path));
const expected=shape(pins.candidate.map(row=>({...row,op:"write"})));
const stageSha256="35fadbba2c990d21c5ddc55dfffa04df771396b81d8f68c65195afa166d196b1";
const stop=new AbortController(),interrupt=()=>stop.abort();
const hold=preparePersistentPhysicalLockV1(join(generated,"core-steady-landing.l"));

async function verifyStage(){
 hold.verify();
 stop.signal.throwIfAborted();
 assert.equal(hash(await readFile(join(stage,"stage.json"))),stageSha256);
 const change=landChangesetV1(stage);
 assert.deepEqual(shape(change.entries),expected);
 return change;
}

try{
 assert(hold.tryLock("exclusive"),"The core successor already has a landing owner");
 process.once("SIGINT",interrupt);
 process.once("SIGTERM",interrupt);
 const prior=await readCompletedRepoRunV1(root,priorRun,batch("o12"));
 const priorExpected=await verifyCore2PriorEntriesV1(generated);assert.deepEqual(shape(requireSingleLandedBatchV1(prior.log,"o12").entries),shape(priorExpected));
 await verifyCompactLandToolV1(root);
 const before=await publicationRowsForCore2V1(generated,"before");
 const after=await publicationRowsForCore2V1(generated,"after");
 const receipt=await withCorePublicationSnapshotV1(root,before,stop.signal,async beforeSnapshotDigest=>{
  assert.deepEqual(await verifyCore2PriorEntriesV1(generated),priorExpected);
  assert.deepEqual(landBaseProblemsV1(root,await verifyStage()),[]);
  await verifyCompactLandToolV1(root);
  const landed=await runRecordedRepoV1(root,batch("pw2"),stop.signal);
  assert(landed.record.startedAtMs>=prior.record.finishedAtMs);
  const row=requireSingleLandedBatchV1(landed.log,"pw2");
  assert.deepEqual(shape(row.entries),expected);
  await verifyStage();
  return withCorePublicationSnapshotV1(root,after,stop.signal,async afterSnapshotDigest=>{
   assert.deepEqual(await readCompletedRepoRunV1(root,priorRun,batch("o12")),prior,"Prior native record changed");
   assert.deepEqual(await verifyCore2PriorEntriesV1(generated),priorExpected,"Prior native stage changed");
   assert.notEqual(beforeSnapshotDigest,afterSnapshotDigest);
   return {
    schema:"semio.jack.core-steady-landing/v2",
    priorRun,
    batchRun:landed.record.id,
    stageSha256,
    beforeSnapshotDigest,
    afterSnapshotDigest,
   };
  });
 });
 console.log("[jack-core-steady2-landing] "+JSON.stringify(receipt));
}finally{
 process.removeListener("SIGINT",interrupt);
 process.removeListener("SIGTERM",interrupt);
 hold.close();
}
