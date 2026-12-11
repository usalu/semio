#!/usr/bin/env repo
/** 🔮️ Estimates reclaimable compiler storage through its owned dry-run collector. */
import {BundleScript,ScriptRouter,findWorkspaceRoot,createIssuedResourceControlV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {machinePathV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {createBuildBootstrapCapabilitiesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts";
import {issueRepositoryScriptProvidersV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts";
import {runWorkspaceScriptMain} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🚨️policy/🧭️entrypoints/🟦️.ts";
import {readyImageStoreV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🖼️image-guard/🟦️.ts";
import {estimateUnitStorageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🟦️.ts";

class Estimate extends BundleScript {
 async run(args:string[]):Promise<void>{
  if(args.length!==1||!/^\d+$/.test(args[0]!))throw Error("Expected a positive byte target");
  const need=Number(args[0]);if(!Number.isSafeInteger(need)||need<=0)throw Error("Expected a positive byte target");
  const control=createIssuedResourceControlV1(this.invocation,"unit-cache:estimate",0);checkResourceLeaseControl(control);
  const store=readyImageStoreV1(machinePathV1(this.repoRoot,".cache","b","r"));
  const estimatedBytes=await estimateUnitStorageV1(store,need,{signal:control.signal});checkResourceLeaseControl(control);
  console.log(JSON.stringify({version:1,store,requestedBytes:need,estimatedBytes,dryRun:true}));
 }
}
const root=findWorkspaceRoot(import.meta.dirname),args=process.argv.slice(2);
const router=new ScriptRouter(root,root).register("estimate",Estimate);
issueRepositoryScriptProvidersV1(process.env);
await runWorkspaceScriptMain(router,{argv:["estimate",...args],freshCapabilities:()=>createBuildBootstrapCapabilitiesV1(root,["run","workspace:unit-cache-estimate","--",...args],process.env)});
