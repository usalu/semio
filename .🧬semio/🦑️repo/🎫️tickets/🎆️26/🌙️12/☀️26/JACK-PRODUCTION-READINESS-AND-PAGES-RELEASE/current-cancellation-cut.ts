import assert from "node:assert/strict";
import {join,relative,sep} from "node:path";
import {verifyFrameworkLiveEvidence} from "./framework-live-evidence-nr3.mjs";
import {readCompletedRepoRunV1} from "./repo-recorded-child";

export const cancellationStage="nr5";
const nativeSourceCut={manifest:"05bd757a9a4bf5aea11728625a5291d53862125abbb092c6c843e85ebe3263e0",receipt:"55311f8e10e418c25e0fce82c929be9d0bfa3f38590360ce3549e6f9f06ccfc7"};
const tests=[
 "scoped_lease_cancellation_reaches_exact_worker_without_poisoning_sibling",
 "plugin_builder_contract_tests_5::mounted_cancellation_laws::mounted_cancelled_lease_delivers_its_physical_receipt_and_restores_caller",
];

/** 🧰 Returns the exact managed native cancellation invocation. */
export function currentCancellationArgsV1(root:string,ticket:string){
 const scoped=relative(root,ticket);
 assert(scoped&&!scoped.startsWith(".."));
 return ["tools","exec","--light","node","--","."+sep+join(scoped,"cancellation-"+cancellationStage+"-native-runner.mjs"),"--stage="+cancellationStage,"--current-lock-cut","--verified-live-lock","--run","--store=isolated"];
}

/** 🪪 Requires both cancellation laws and their independently verified current lock receipt. */
export async function requireCurrentCancellationCutV1(root:string,ticket:string,run:string,liveLockCut:Readonly<Record<string,string>>){
 const current=await readCompletedRepoRunV1(root,run,currentCancellationArgsV1(root,ticket));
 const liveEvidence=await verifyFrameworkLiveEvidence(root,ticket,liveLockCut);
 requireCancellationTranscriptV1(current.log,liveEvidence,liveLockCut);
 assert.deepEqual(await readCompletedRepoRunV1(root,run,currentCancellationArgsV1(root,ticket)),current);
}

/** 🧾 Binds one lock receipt and the ordered worker and mounted native test verdicts. */
export function requireCancellationTranscriptV1(log:string,liveEvidence:Readonly<{runId:string;receiptSha256:string}>,liveLockCut:Readonly<Record<string,string>>){
 const logLines=log.split(/\r?\n/u);
 const requireLine=(field:string,expected:Record<string,unknown>)=>{
  const lines=logLines.filter(line=>line.startsWith('{"stage":"'+cancellationStage+'","'+field+'":'));
  assert.equal(lines.length,1,field);
  assert.deepEqual(JSON.parse(lines[0]!),{stage:cancellationStage,...expected});
  return logLines.indexOf(lines[0]!);
 };
 assert(requireLine("liveEvidence",{liveEvidence})<requireLine("nativeSourceCut",{nativeSourceCut,liveLockCut,tests}));
}
