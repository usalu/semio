import type {NativeRepoRecoveryPlanV1,NativeRepoRecoveryPortsV1} from "../🟦️.ts";

/** 🚪️ Asks the holds before the build whose result `repo run repo-mcp:install` installs; `repo run repo-mcp:build` by itself installs and publishes nothing and is not asked.
 * @see ../../../✋️holds/📤️publication/🟦️.ts `installRefusedV1` */
async function installHeldV1(root:string):Promise<boolean>{
 const [{installRefusedV1},{fleetFetchContextV1}]=await Promise.all([import("../../../✋️holds/📤️publication/🟦️.ts"),import("../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts")]);
 return installRefusedV1(root,fleetFetchContextV1(process.env,root).storeRoot!==undefined,[],line=>console.log(line),process.env);
}

/** 🔌️ Composes the fixed owners of one native recovery plan; this composition root is the only place that imports the layers which run above the recovery frontend. */
export async function nativeRepoRecoveryPortsV1(plan:NativeRepoRecoveryPlanV1):Promise<NativeRepoRecoveryPortsV1> {
 if(plan.kind==="native-dependencies")return{nativeDependencies:async(context,target,manifest)=>{const {NativeDependenciesScript}=await import("../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts");await new NativeDependenciesScript(context.repoRoot,context.repoRoot,context.invocation).runWithControl(manifest===undefined?[target]:[target,"--cargo-manifest",manifest],context.control);}};
 if(plan.kind==="terminal-hook")return{terminalHook:async({repoRoot,control},step)=>{
  const {runDevcontainerHookV1}=await import("../../../../⚡️caching/📦️artifacts/🐳️containers/🔁️lifecycle/🟦️.ts");
  await runDevcontainerHookV1(step,repoRoot,control.signal);
 }};
 if(plan.kind==="cache-reset")return{reset:async(context,profile)=>(await import("../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/📜️script.ts")).runInactiveRepositoryCacheResetV1(context,profile)};
 if(plan.kind==="maintenance")return{maintenance:async(context,operation)=>(await import("../../../../⚡️caching/🧹️pruning/🏪️budget/📜️script.ts")).runInactiveCompilerMaintenanceV1(context,operation)};
 const builder=await import("../../../../../💻️client/🔌️mcp/🟦️.ts");
 return{build:builder.runBuildScript,install:async context=>(await import("../../../../../💻️client/🔌️mcp/📥️installation/🟦️.ts")).installNativeRepoV1(context),child:async(workspace,request,parent,control)=>{if(await installHeldV1(workspace))return;await (await import("../../../📥️caller/📤️child/🟦️.ts")).runOwnedBuildChildInvocationV1(workspace,request,parent,control);}};
}
