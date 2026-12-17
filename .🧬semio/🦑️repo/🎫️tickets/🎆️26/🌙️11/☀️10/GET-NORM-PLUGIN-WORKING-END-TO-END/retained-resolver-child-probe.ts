#!/usr/bin/env repo
import assert from "node:assert/strict";
import {join} from "node:path";
import {BundleScript,receiveScriptProcessInvocation,runScriptMain,ScriptRouter} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {nativeCallerPhaseV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {cargoPreparationControlV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts";
import {cargoPreparationProgramSourcesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🟦️.ts";

/** 🔎️ Observes the real preparation capture child's resolution without running Cargo. */
class RetainedResolverChildProbe extends BundleScript{
 async run(segments:string[]):Promise<void>{
  assert.equal(segments.length,0);const control=scriptCompilerAdmissionControlV1(this.invocation,"held:resolver-child",60000),phase=nativeCallerPhaseV1(this.invocation,this.repoRoot,control),entry=join(this.repoRoot,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts");
  const result=await cargoPreparationProgramSourcesV1(this.repoRoot,entry,cargoPreparationControlV1(phase));assert.ok(result.sources.length>0);console.log(JSON.stringify({version:1,sourceCount:result.sources.length,resolutionCount:result.resolutions.length}));
 }
}
await receiveScriptProcessInvocation(process.env,invocation=>runScriptMain(new ScriptRouter(import.meta.dirname).register("probe",RetainedResolverChildProbe),{invocation}));
