import { assertApprovedBimLockReviewV1,bimLockReportNameV1 } from "./bim-lock-review.ts";
import { readBimNativeLockCustodyV1 } from "./bim-lock-native-custody.ts";
import assert from "node:assert/strict";
import { readFileSync,readdirSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { landChangesetV1,readLandPolicyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import { withStageOverlayV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🟦️.ts";
import { stageClosedLockInputsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🧺️batch-input/🟦️.ts";
import { readCheckoutSnapshotTableV1,withCheckoutSnapshotV1,withExistingCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { bimCandidateLedgerV1,publishBimCandidateReceiptV1,restoreCandidateDependencyLinksV1 } from "./bim-candidate-ledger.ts";
import { verifyFrozenLockInputsV1 } from "./bim-frozen-lock.ts";

const generated=fileURLToPath(new URL("./🗑️generated/",import.meta.url));
const sha=(bytes:Uint8Array)=>Bun.SHA256.hash(bytes,"hex");
const digest=/^[a-f0-9]{64}$/u;
const [mode,receiptFile,receiptPin,reportPin,reviewPin,previewReceipt,exportReceipt,compilerReceipt,extra]=process.argv.slice(2);
assert.ok(!extra&&(mode==="--verify"||mode==="--capture")&&receiptFile&&[receiptPin,reportPin,reviewPin].every(pin=>digest.test(pin??"")),
  "Provide --verify or --capture, frozen receipt path, receipt hash, completed frozen lock report hash and exact lock review hash");
assert.ok([previewReceipt,exportReceipt,compilerReceipt].every(pin=>pin===undefined||digest.test(pin))&&
  (mode!=="--capture"||previewReceipt&&exportReceipt&&compilerReceipt),
  "Capture requires the matched preview, raw export, and compiler evidence native receipts");

const receipt=readFileSync(receiptFile);
assert.equal(sha(receipt),receiptPin,"Frozen candidate receipt differs from its pin");
const anchor=JSON.parse(receipt.toString("utf8"));
assert.ok(anchor?.schema==="semio.bim.frozen-lock-input/v1"&&anchor.stage==="am"&&anchor.output==="anw"&&
  [anchor.sourceCut,anchor.closure,anchor.planPin].every(pin=>digest.test(pin??"")),"Unexpected frozen BIM candidate anchor");
const planBytes=readFileSync(join(generated,"overlay-batch-plan.json"));
assert.equal(sha(planBytes),anchor.planPin,"Audited plan differs from the frozen candidate");
const plan=JSON.parse(planBytes.toString("utf8"));
const sourceRoot=join(generated,anchor.stage);
const sources=readdirSync(sourceRoot).sort().map((part,index)=>{
  assert.equal(part,String(index+1).padStart(2,"0"),"Unexpected source stage part");
  return join(sourceRoot,part);
});
const reportFile=join(generated,bimLockReportNameV1(anchor.output,"pre-landing",true,true));
let reportBytes;
try { reportBytes=readFileSync(reportFile); } catch (error) {
  if ((error as NodeJS.ErrnoException).code==="ENOENT") throw Error("Completed frozen native lock verification report is required",{cause:error});
  throw error;
}
assert.equal(sha(reportBytes),reportPin,"Frozen lock verification report differs from its pin");
const report=JSON.parse(reportBytes.toString("utf8"));
assert.ok(report.mode==="pre-landing"&&report.frozenSourceCut===anchor.sourceCut&&report.planPin===anchor.planPin&&
  report.closure===anchor.closure&&report.reviewPin===reviewPin&&Array.isArray(report.base)&&report.base.length===0,
  "Frozen lock verification does not bind this exact candidate and review");
assertApprovedBimLockReviewV1(report,reviewPin!);
const lockRoot=join(generated,anchor.output);
const first=landChangesetV1(lockRoot);
const locks=[lockRoot,...Array.from({length:(first.stage.lockGroup?.count??1)-1},(_,index)=>join(lockRoot,"parts",String(index+1)))];
assert.deepEqual(report.lockDirectories,locks,"Frozen native lock slices differ from the review");
const lockStages=[first,...locks.slice(1).map(directory=>landChangesetV1(directory))];
assert.deepEqual(report.lockStagePins,locks.map((directory,index)=>({
  id:lockStages[index]!.stage.id,sha256:sha(readFileSync(join(directory,"stage.json"))),
})),"Frozen native lock receipts changed");
assert.deepEqual(report.nativeCustody,readBimNativeLockCustodyV1(process.cwd(),generated,{
  input:anchor.stage,output:anchor.output,planPin:anchor.planPin,sourceCut:anchor.sourceCut,anchorPin:receiptPin!,
  paths:locks,entries:lockStages.flatMap(stage=>stage.entries),
}),"Native resolver custody differs from the accepted report");

const followups=[
  {directory:join(generated,"rff"),receipt:"98b588b81ea899bf8f5b2b37a97c02365475702375dfc5f8fabdaffed04ec05b"},
  {directory:join(generated,"ime"),receipt:"d553495f76dce2c8c44c590237d1d4f07ee74830bc657ce5dba720f511d8d277"},
];
if(previewReceipt)followups.push({directory:join(generated,"preview"),receipt:previewReceipt});
if(exportReceipt)followups.push({directory:join(generated,"export"),receipt:exportReceipt});
if(compilerReceipt)followups.push({directory:join(generated,"compiler"),receipt:compilerReceipt});
const selection={directories:[...sources,...locks],followups};
const controller=new AbortController(), signal=controller.signal;
const cancel=()=>controller.abort(new Error("Frozen candidate assembly cancelled"));
process.once("SIGINT",cancel);
process.once("SIGTERM",cancel);
const environment={...process.env,SEMIO_LANGUAGE:"en"};
try {
  const result=await withExistingCheckoutSnapshotV1(process.cwd(),anchor.snapshot,signal,async held=>{
    assert.equal(held.digest,anchor.sourceCut,"Held source digest differs from the frozen receipt");
    assert.equal(verifyFrozenLockInputsV1(held.root,sources,plan),anchor.closure);
    if(mode==="--verify") {
      const expected=await stageClosedLockInputsV1(held.root,selection,readLandPolicyV1(),signal);
      console.log(JSON.stringify({status:"verified",sourceCut:held.digest,entries:expected.entries.length,closure:anchor.closure,reportPin,reviewPin}));
      return;
    }
    return withStageOverlayV1({root:held.root,directory:sources[0]!,language:"en",environment,files:[],signal,resync:true,notice:console.log},
      {journal:null},async (overlay,changeset)=>{
        const baseline=await readCheckoutSnapshotTableV1(held.root);
        const expected=await bimCandidateLedgerV1(baseline,changeset,signal);
        await restoreCandidateDependencyLinksV1(overlay,baseline,signal);
        return withCheckoutSnapshotV1({workspace:overlay,environment,signal,entries:expected.entries,omitGeneratedOutputs:true,settle:false,
          expectedDigest:expected.digest,onProgress:event=>console.log(event.text)},async snapshot=>{
          assert.equal(snapshot.digest,expected.digest,"Assembled candidate differs from the exact selected ledger");
          return {schema:"semio.bim.candidate-source/v1",sourceCut:held.digest,closure:anchor.closure,reportPin,reviewPin,
            followups:followups.map(({receipt})=>receipt),origin:snapshot.origin,root:snapshot.root,digest:snapshot.digest,files:snapshot.files,links:snapshot.links};
        });
      },selection);
  });
  if(result){
    await publishBimCandidateReceiptV1(join(generated,"bim-candidate-source.json"),result,signal);
    console.log(JSON.stringify(result));
  }
} finally {
  process.off("SIGINT",cancel);
  process.off("SIGTERM",cancel);
}
