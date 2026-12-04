#!/usr/bin/env repo
import {realpathSync} from "node:fs";
import {BundleScript,ScriptRouter,receiveScriptProcessInvocation,runScriptMain} from "@semio-tech/process/routing";
import {scriptCompilerAdmissionControlV1} from "@semio-tech/process/compiler-capacity";
import {readNativeCallerAuthorityV1} from "@semio-tech/repo-lib/artifacts";
import schema from "../🧬️schema/🔣️.json";
import {hubVitestBudgetsV1} from "../📏️budget/🟦️.ts";
import {runHubVitestV1} from "../🟦️.ts";
import {liveRootAcceptedV1,liveReleaseSelectionAcceptedV1} from "./🟦️.ts";

/** 🧪️ Holds live release storage and dependency custody for authenticated CAD acceptance. */
class AcceptanceScript extends BundleScript {
  async run(args:string[]):Promise<void> {
    if(args.length!==1||args[0]!=="authenticated-cad")throw Error("Exact Hub acceptance selection required");
    const authority=readNativeCallerAuthorityV1(this.invocation.capabilities);
    const roots=[realpathSync(this.repoRoot),authority.repositoryRoot,authority.codeRoot,authority.sourceRoot];
    if(authority.role!=="build-orchestration"||!("selection" in authority.original)||!liveReleaseSelectionAcceptedV1(authority.original.selection)||!liveRootAcceptedV1(authority.original.buildMode,process.env.SEMIO_SOURCE_SNAPSHOT_MODE,process.env.SEMIO_SOURCE_SNAPSHOT!==undefined,roots)||process.env.HUB_CAD_ROOT_E2E!=="1")throw Error("Live release CAD acceptance requires the original live repository, snapshot mode off and the explicit CAD gate");
    const request={version:1,level:"long",scenario:"two-client-document",backend:"sqlite",arguments:[`--testNamePattern=${schema.definitions.Policy.const.cadRoot.selector}`]} as const;
    const budget=hubVitestBudgetsV1(request,true);
    if(!budget.cadRoot)throw Error("Canonical CAD selection required");
    await runHubVitestV1(this.invocation,scriptCompilerAdmissionControlV1(this.invocation,"hub:cad-live-acceptance",budget.phaseMs),request);
  }
}

await receiveScriptProcessInvocation(process.env,invocation=>runScriptMain(new ScriptRouter(import.meta.dirname).register("test",AcceptanceScript),{invocation}));
