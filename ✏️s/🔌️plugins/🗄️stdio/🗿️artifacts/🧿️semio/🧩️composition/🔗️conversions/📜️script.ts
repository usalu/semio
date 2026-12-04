#!/usr/bin/env repo
import {resolve} from "node:path";
import {BundleScript,receiveScriptProcessInvocation,runScriptMain,ScriptRouter} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {completeCargoPreparationObservationV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {prepareSemioConversionDefinitionV1} from "./🟦️.ts";

/** 🏭️ Prepares the conversion definition under the original Cargo owner. */
export function runSemioPreparationV1(args:readonly string[],workspace:string,artifactRoot:string):void{
 if(args.length!==1||args[0]!=="prepare")throw Error("Unknown Semio conversion preparation command");
 console.log(`semio conversion composition: targets=${prepareSemioConversionDefinitionV1(workspace,artifactRoot)}`);
 completeCargoPreparationObservationV1();
}

class PrepareScript extends BundleScript{
 run(args:string[]):void{
  const workspace=readNativeCallerAuthorityV1(this.invocation.capabilities).repositoryRoot;
  if(resolve(process.env.SEMIO_WORKSPACE_ROOT??"")!==workspace)throw Error("Actual Semio preparation workspace required");
  runSemioPreparationV1(["prepare",...args],workspace,resolve(this.root,"../.."));
 }
}

const router=new ScriptRouter(import.meta.dir).register("prepare",PrepareScript);
if(import.meta.main)await receiveScriptProcessInvocation(process.env,invocation=>runScriptMain(router,{invocation}));
