#!/usr/bin/env repo
import assert from "node:assert/strict";
import {join} from "node:path";
import {BundleScript,receiveScriptProcessInvocation,runScriptMain,ScriptRouter,type ScriptInvocation} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {isMainModuleV1} from "../../../../../../../🧰️framework/📦️packages/🟦️typescript/⚙️runtime/🏁️main/🟦️.ts";
import {configuredExactCargoLawPolicyV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🎯️exact/🟦️.ts";
import {withRetainedSourceCutV1,withRecipeFreeRetainedSourceOverlayV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts";
import {withRetainedRecipeFreeSelectionV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🦀️selection/🟦️.ts";
import {cargoPreparationControlV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts";
import {withRepositoryCargoPreparationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts";
import {withPreparedNativeCargoBatchV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🟦️.ts";
import {configuredRepositoryCargoPreparationPolicyV1,runRetainedRepositoryExactCargoLawsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🎯️exact/🟦️.ts";

const manifest="🧰️framework/🔨️modules/🔏️hash/📦️packages/🦀️rust/Cargo.toml",packageName="semio-framework-hash",law="component::tests::orders_merkle_children_deterministically";

/** 🧪️ Exercises one issued retained exact selection and expired or foreign batch refusal. */
export async function runRestrictedRetainedExactIssuerLawV1(root:string,invocation:ScriptInvocation,digest:string):Promise<void>{
  if(!/^[a-f0-9]{64}$/u.test(digest))throw Error("An existing authenticated retained cut digest is required");let expired:(()=>Promise<unknown>)|undefined;
  await withRetainedSourceCutV1(root,invocation,[],digest,async(cut,cutControl)=>withRepositoryCargoPreparationV1(root,root,invocation,cutControl,process.env,async(environment,phase,store)=>{
   const preparation=cargoPreparationControlV1(phase),selection=[{manifest,packages:[packageName]}];return withRetainedRecipeFreeSelectionV1(invocation,cut,preparation,selection,async witness=>withRecipeFreeRetainedSourceOverlayV1(invocation,cut,witness,preparation,selection,async overlay=>{
   const encoded=environment.SEMIO_CARGO_PREPARATION_STORAGE;if(!encoded)throw Error("Actual admitted preparation storage required");const storage=JSON.parse(encoded);
   await assert.rejects(()=>withPreparedNativeCargoBatchV1(root,[{manifest,packages:["other"]}],invocation,storage,phase,async()=>undefined,{cut,overlay}),/Exact retained recipe-free selection required/);
   return withPreparedNativeCargoBatchV1(root,[{manifest,packages:[packageName]}],invocation,storage,phase,async(held,batch)=>{
    const options={invocation,control:phase.leaseControl,policy:configuredExactCargoLawPolicyV1(),preparation:configuredRepositoryCargoPreparationPolicyV1(),cwd:overlay.root,sourceRoot:overlay.root,manifestPath:join(overlay.root,manifest),groups:[{package:packageName,target:{kind:"lib" as const},laws:[law]}],cargoArgs:["--locked","--offline"]};
    const real={cut,overlay,held,batch};await assert.rejects(()=>runRetainedRepositoryExactCargoLawsV1(options,{...store},real),/exact-live-compiler-store-reader-required/u);await assert.rejects(()=>runRetainedRepositoryExactCargoLawsV1(options,store,{...real,held:[]}),/Exact pending preparation batch required/u);await assert.rejects(()=>runRetainedRepositoryExactCargoLawsV1(options,store,{...real,cut:{...cut}}),/actual-held-playground-source-cut-required/u);await assert.rejects(()=>runRetainedRepositoryExactCargoLawsV1({...options,manifestPath:join(overlay.root,"Cargo.toml")},store,real),/Exact retained Cargo preparation selection required/u);
    expired=()=>runRetainedRepositoryExactCargoLawsV1(options,store,real);const receipts=await runRetainedRepositoryExactCargoLawsV1(options,store,real);assert.equal(receipts.reduce((sum,row)=>sum+row.assertions,0),1);console.log(JSON.stringify({law,receipts}));
   },{cut,overlay});
   }));
  }));
  if(!expired)throw Error("Original retained exact operation was not entered");await assert.rejects(expired);
}
class RestrictedRetainedExactIssuerLaw extends BundleScript{async run(segments:string[]):Promise<void>{if(segments.length)throw Error("No additional arguments accepted");const digest=process.env.SEMIO_HELD_CUT_DIGEST;if(!digest)throw Error("An existing authenticated retained cut digest is required");await runRestrictedRetainedExactIssuerLawV1(this.repoRoot,this.invocation,digest);}}
if(isMainModuleV1(import.meta.url))await receiveScriptProcessInvocation(process.env,invocation=>runScriptMain(new ScriptRouter(import.meta.dirname).register("test",RestrictedRetainedExactIssuerLaw),{invocation}));
