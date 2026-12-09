#!/usr/bin/env repo
import {relative,resolve} from "node:path";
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

/** 🛂️ Requires the workspace the issuer names (`SEMIO_WORKSPACE_ROOT`) to be the checkout of the caller (the preparation runs, observes and writes there): its issued repository root, or the original checkout when that root is a frozen command snapshot of it (the same identity law as the routing of scripts); never a foreign path and never an unset variable. */
export function requireSemioPreparationWorkspaceV1(environment:Readonly<Record<string,string|undefined>>,authority:Readonly<{repositoryRoot:string;originalRoot:string}>):string{
 const named=environment.SEMIO_WORKSPACE_ROOT;
 if(!named||![authority.repositoryRoot,authority.originalRoot].map(path=>resolve(path)).includes(resolve(named)))throw Error("Actual Semio preparation workspace required");
 return resolve(named);
}

/** 🗂️ The owner directory of the preparation inside the caller's workspace: the place of the script's package below the checkout its code was loaded from (a pinned lane or snapshot), taken below the workspace, so the sources read and the definition written are the caller's own even when the code runs from another checkout. */
export function semioPreparationOwnerRootV1(workspace:string,implementationRoot:string,root:string):string{
 return resolve(workspace,relative(resolve(implementationRoot),resolve(root,"../..")));
}

class PrepareScript extends BundleScript{
 run(args:string[]):void{
  const workspace=requireSemioPreparationWorkspaceV1(process.env,readNativeCallerAuthorityV1(this.invocation.capabilities));
  runSemioPreparationV1(["prepare",...args],workspace,semioPreparationOwnerRootV1(workspace,this.implementationRoot,this.root));
 }
}

const router=new ScriptRouter(import.meta.dir).register("prepare",PrepareScript);
if(import.meta.main)await receiveScriptProcessInvocation(process.env,invocation=>runScriptMain(router,{invocation}));
