#!/usr/bin/env repo
import assert from "node:assert/strict";
import {join} from "node:path";
import {BundleScript,receiveScriptProcessInvocation,runScriptMain,ScriptRouter,type ScriptInvocation} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {isMainModuleV1} from "../../../../../../../🧰️framework/📦️packages/🟦️typescript/⚙️runtime/🏁️main/🟦️.ts";
import {configuredExactCargoLawPolicyV1,type ExactCargoLawGroup} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🎯️exact/🟦️.ts";
import {withRetainedSourceCutV1,withRecipeFreeRetainedSourceOverlayV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts";
import {withRetainedRecipeFreeSelectionV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🦀️selection/🟦️.ts";
import {cargoPreparationControlV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts";
import {withRepositoryCargoPreparationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts";
import {withPreparedNativeCargoBatchV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🟦️.ts";
import {configuredRepositoryCargoPreparationPolicyV1,runRetainedRepositoryExactCargoLawsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🎯️exact/🟦️.ts";

const manifest="✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.toml";
const groups: readonly ExactCargoLawGroup[] = [
  {
    package: "semio-s-artifact-norm-din4108-inferences",
    target: { kind: "lib" },
    laws: [
      "compliance_report_tests::native_json_receiver_ready_transition_requires_funded_action",
      "compliance_report_tests::native_json_arm_post_survives_interrupted_reply_and_denied_first_advance",
      "compliance_report_tests::empty_zone_admission_requires_current_snapshot_issuer",
    ],
  },
  {
    package: "semio-s-artifact-norm-din4108-editor",
    target: { kind: "lib" },
    laws: [
      "evaluation_work_tests::funded_selected_empty_zone_evaluation_replaces_the_committed_window_memo",
      "evaluation_work_tests::funded_selected_evaluation_replaces_the_committed_window_memo",
      "evaluation_work::observed_failure::tests::paid_observed_failure_retains_all_original_causes",
    ],
  },
];
const packages=groups.map(group=>group.package);

/** 🧪️ Exercises one issued retained exact selection and expired or foreign batch refusal. */
export async function runRestrictedRetainedDinExactLawsV1(root:string,invocation:ScriptInvocation,digest:string):Promise<void>{
  if(!/^[a-f0-9]{64}$/u.test(digest))throw Error("An existing authenticated retained cut digest is required");let expired:(()=>Promise<unknown>)|undefined;
  await withRetainedSourceCutV1(root,invocation,[],digest,async(cut,cutControl)=>withRepositoryCargoPreparationV1(root,root,invocation,cutControl,process.env,async(environment,phase,store)=>{
   const preparation=cargoPreparationControlV1(phase),selection=[{manifest,packages}];return withRetainedRecipeFreeSelectionV1(invocation,cut,preparation,selection,async witness=>withRecipeFreeRetainedSourceOverlayV1(invocation,cut,witness,preparation,selection,async overlay=>{
   const encoded=environment.SEMIO_CARGO_PREPARATION_STORAGE;if(!encoded)throw Error("Actual admitted preparation storage required");const storage=JSON.parse(encoded);
   await assert.rejects(()=>withPreparedNativeCargoBatchV1(root,[{manifest,packages:["other"]}],invocation,storage,phase,async()=>undefined,{cut,overlay}),/Exact retained recipe-free selection required/);
   return withPreparedNativeCargoBatchV1(root,selection,invocation,storage,phase,async(held,batch)=>{
    const options={invocation,control:phase.leaseControl,policy:configuredExactCargoLawPolicyV1(),preparation:configuredRepositoryCargoPreparationPolicyV1(),cwd:overlay.root,sourceRoot:overlay.root,manifestPath:join(overlay.root,manifest),groups,cargoArgs:["--locked","--offline"]};
    const real={cut,overlay,held,batch};await assert.rejects(()=>runRetainedRepositoryExactCargoLawsV1(options,{...store},real),/exact-live-compiler-store-reader-required/u);await assert.rejects(()=>runRetainedRepositoryExactCargoLawsV1(options,store,{...real,held:[]}),/Exact pending preparation batch required/u);await assert.rejects(()=>runRetainedRepositoryExactCargoLawsV1(options,store,{...real,cut:{...cut}}),/actual-held-playground-source-cut-required/u);await assert.rejects(()=>runRetainedRepositoryExactCargoLawsV1({...options,manifestPath:join(overlay.root,"Cargo.toml")},store,real),/Exact retained Cargo preparation selection required/u);
    expired=()=>runRetainedRepositoryExactCargoLawsV1(options,store,real);const receipts=await runRetainedRepositoryExactCargoLawsV1(options,store,real);assert.equal(receipts.reduce((sum,row)=>sum+row.assertions,0),groups.reduce((sum,group)=>sum+group.laws.length,0));console.log(JSON.stringify({receipts}));
   },{cut,overlay});
   }));
  }));
  if(!expired)throw Error("Original retained exact operation was not entered");await assert.rejects(expired);
}
class RestrictedRetainedDinExactLaws extends BundleScript{async run(segments:string[]):Promise<void>{if(segments.length)throw Error("No additional arguments accepted");const digest=process.env.SEMIO_HELD_CUT_DIGEST;if(!digest)throw Error("An existing authenticated retained cut digest is required");await runRestrictedRetainedDinExactLawsV1(this.repoRoot,this.invocation,digest);}}
if(isMainModuleV1(import.meta.url))await receiveScriptProcessInvocation(process.env,invocation=>runScriptMain(new ScriptRouter(import.meta.dirname).register("test",RestrictedRetainedDinExactLaws),{invocation}));
