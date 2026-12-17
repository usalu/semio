#!/usr/bin/env repo
import assert from "node:assert/strict";
import {BundleScript,receiveScriptProcessInvocation,runScriptMain,ScriptRouter,createIssuedResourceControlV1,requireIssuedResourceControlInvocationV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

/** 🔎️ Confirms the real parent invocation survives the ticket-only resolver route. */
class RetainedResolverProbe extends BundleScript{
 async run(segments:string[]):Promise<void>{
  assert.equal(segments.length,0);requireIssuedResourceControlInvocationV1(createIssuedResourceControlV1(this.invocation,"held:resolver-probe",0),this.invocation);
  const [cut,routing]=await Promise.all([import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts"),import("@semio-tech/process/routing")]);
  assert.equal(routing.requireIssuedResourceControlInvocationV1,requireIssuedResourceControlInvocationV1);assert.equal(typeof cut.withRetainedSourceCutPreparationOverlayV1,"function");console.log("retained-resolver-issued-parent-ok");
 }
}
await receiveScriptProcessInvocation(process.env,invocation=>runScriptMain(new ScriptRouter(import.meta.dirname).register("probe",RetainedResolverProbe),{invocation}));
