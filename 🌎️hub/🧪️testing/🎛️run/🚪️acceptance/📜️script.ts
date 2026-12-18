#!/usr/bin/env repo
import {realpathSync} from "node:fs";
import {BundleScript,ScriptRouter,receiveScriptProcessInvocation,runScriptMain} from "@semio-tech/process/routing";
import {scriptCompilerAdmissionControlV1} from "@semio-tech/process/compiler-capacity";
import {readNativeCallerAuthorityV1} from "@semio-tech/repo-lib/artifacts";
import {snapshotOriginOfRootV1} from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧷️origin/🟨️.mjs";
import {snapshotReceiptOfV1} from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import {hubVitestBudgetsV1} from "../📏️budget/🟦️.ts";
import {runHubVitestV1} from "../🟦️.ts";
import {heldReceiptBindingV1,pinnedReleaseRefusalsV1,pinnedReleaseRefusalTextV1} from "./🟦️.ts";

/** 🧪️ Holds release storage and dependency custody for authenticated CAD acceptance on a pinned source generation. */
class AcceptanceScript extends BundleScript {
  async run(args:string[]):Promise<void> {
    if(args.length!==1||args[0]!=="authenticated-cad")throw Error("Exact Hub acceptance selection required");
    const authority=readNativeCallerAuthorityV1(this.invocation.capabilities);
    const root=realpathSync(this.repoRoot),snapshot=snapshotOriginOfRootV1(root),receipt=snapshotReceiptOfV1(process.env);
    const physical=(path:string|undefined)=>{try{return path===undefined?undefined:realpathSync(path);}catch{return undefined;}};
    const bound=()=>{const current=snapshotOriginOfRootV1(root),row=snapshotReceiptOfV1(process.env);return snapshot!==undefined&&current!==undefined&&receipt!==undefined&&row!==undefined&&current.digest===snapshot.digest&&row.digest===receipt.digest&&heldReceiptBindingV1({marker:process.env.SEMIO_SOURCE_SNAPSHOT,digest:current.digest,receipt:physical(current.receiptFile),declared:physical(process.env.SEMIO_SOURCE_SNAPSHOT_RECEIPT),original:physical(authority.originalRoot),origin:physical(current.liveRoot),consistent:row.consistent===true&&row.mode==="root"&&row.digest===current.digest&&physical(row.snapshotRoot)===root&&physical(row.liveRoot)===physical(current.liveRoot)});};
    const original=authority.original,refusals=pinnedReleaseRefusalsV1({
      role:authority.role,selection:"selection" in original?original.selection:undefined,buildMode:original.buildMode,
      snapshotMode:process.env.SEMIO_SOURCE_SNAPSHOT_MODE,
      snapshotMarker:bound(),
      roots:[root,authority.repositoryRoot,authority.codeRoot,authority.sourceRoot],gate:process.env.HUB_CAD_ROOT_E2E,
    });
    if(refusals.length)throw Error(pinnedReleaseRefusalTextV1(refusals));
    const request={version:1,level:"long",scenario:"two-client-document",backend:"sqlite",arguments:[`--testNamePattern=${schema.definitions.Policy.const.cadRoot.selector}`]} as const;
    const budget=hubVitestBudgetsV1(request,true);
    if(!budget.cadRoot)throw Error("Canonical CAD selection required");
    await runHubVitestV1(this.invocation,scriptCompilerAdmissionControlV1(this.invocation,"hub:cad-release-acceptance",budget.phaseMs),request);
    if(!bound())throw Error(pinnedReleaseRefusalTextV1([{coordinate:"snapshot-marker",values:{}}]));
  }
}

await receiveScriptProcessInvocation(process.env,invocation=>runScriptMain(new ScriptRouter(import.meta.dirname).register("test",AcceptanceScript),{invocation}));
