import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {join,relative} from "node:path";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {landBaseProblemsV1,landChangesetV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import {publicationRowsForCoreV1} from "./core-publication-rows";
import {withCorePublicationSnapshotV1} from "./core-publication-snapshot";
import {readCompletedRepoRunV1,runRecordedRepoV1} from "./repo-recorded-child";
import {releaseRunId,requireSingleLandedBatchV1} from "./release-run-cut";
import {verifyCompactLandToolV1} from "./wait-for-compact-land-tool";
import pins from "./core-steady-pins.json";

const [priorRun,...extra]=process.argv.slice(2);
assert(priorRun&&releaseRunId.test(priorRun)&&extra.length===0);
const root=process.cwd(),generated=join(import.meta.dirname,"🗑️generated"),stage=join(generated,"pw");
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const batch=(id:"o1"|"pw")=>["land","batch","--json",...(id==="pw"?["--no-rebase"]:[]),relative(root,join(generated,id))];
const order=(pathA:string,pathB:string)=>pathA<pathB?-1:pathA>pathB?1:0;
const shape=(rows:readonly Readonly<{path:string;op:string;base:string|null;after:string|null}>[])=>rows.map(({path,op,base,after})=>({path,op,base,after})).sort((a,b)=>order(a.path,b.path));
const expected=shape(pins.candidate.map(row=>({...row,op:"write"})));
const stageSha256="f9b517e43106908f19290ef06239f2eeb82bfeb54ff97e92fb27f3e6ee465556";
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
 const prior=await readCompletedRepoRunV1(root,priorRun,batch("o1"));
 requireSingleLandedBatchV1(prior.log,"o1");
 await verifyCompactLandToolV1(root);
 const before=await publicationRowsForCoreV1(generated,"before");
 const after=await publicationRowsForCoreV1(generated,"after");
 const receipt=await withCorePublicationSnapshotV1(root,before,stop.signal,async beforeSnapshotDigest=>{
  assert.deepEqual(landBaseProblemsV1(root,await verifyStage()),[]);
  await verifyCompactLandToolV1(root);
  const landed=await runRecordedRepoV1(root,batch("pw"),stop.signal);
  assert(landed.record.startedAtMs>=prior.record.finishedAtMs);
  const row=requireSingleLandedBatchV1(landed.log,"pw");
  assert.deepEqual(shape(row.entries),expected);
  await verifyStage();
  return withCorePublicationSnapshotV1(root,after,stop.signal,async afterSnapshotDigest=>{
   assert.notEqual(beforeSnapshotDigest,afterSnapshotDigest);
   return {
    schema:"semio.jack.core-steady-landing/v1",
    priorRun,
    batchRun:landed.record.id,
    stageSha256,
    beforeSnapshotDigest,
    afterSnapshotDigest,
   };
  });
 });
 console.log("[jack-core-steady-landing] "+JSON.stringify(receipt));
}finally{
 process.removeListener("SIGINT",interrupt);
 process.removeListener("SIGTERM",interrupt);
 hold.close();
}
