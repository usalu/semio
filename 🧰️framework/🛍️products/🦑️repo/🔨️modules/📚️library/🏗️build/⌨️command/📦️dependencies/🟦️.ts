import{join}from"node:path";
import{checkResourceLeaseControl,type ResourceLeaseControl}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {answerKernelCheckV1} from "../📥️entry/✅️check/🟦️.ts";
import{runCapturedRepositoryKernelV1,type CapturedBuildCommandProofV1}from"../📥️entry/🟦️.ts";
import{withRepositoryCommandEnvironmentV1,withRepositoryCommandDiagnosticsV1,type RepositoryCommandContextV1}from"../📥️context/🟦️.ts";
import{readOwnedBuildInvocationV1}from"../../📥️caller/🟦️.ts";
import{parseBuildInvocationV1,readBuildDependencyInvocationV1,buildInvocationRequestsHelpV1}from"../../🧭️invocation/🟦️.ts";
import{buildHelpForArgumentsV1}from"../../⚙️operations/📖️help/🟦️.ts";
import{SyncScript,RefreshLockScript}from"../../../⚡️caching/🚀️bootstrap/📦️dependencies/⌨️commands/🟦️.ts";
import{NativeDependenciesScript}from"../../../⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts";
import{isOwnedPythonReadyV1}from"../../../⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🐍️python.ts";
import{pythonEnvironmentMissingV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🧰️toolchains/🟦️.ts";
/** 🩹️ Unbinds the dangling Source links of the checkout, and the recorded links whose `node_modules` holds an entry that no longer resolves, before `ensure` looks at the receipt, so a retired work image never leaves a link the walks of the build stat through. While the dependency store is not attached (a new machine has none yet) no link can be judged and nothing is unbound; the removal changes the directory the link sat in, so the receipt then reads stale and the install republishes what is still bound.
 * @see ../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔗️consumers/🟦️.ts */
export async function repairDependencyLinksV1(root:string,checkpoint:()=>void):Promise<readonly string[]>{
 const{cacheAreaHomeV1}=await import("../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts"),{repairDanglingDependencyLinksV1}=await import("../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔗️consumers/🟦️.ts"),{unbindUnresolvedDependencyLinksV1}=await import("../../../⚡️caching/🚀️bootstrap/📦️dependencies/♻️collection/🟦️.ts");
 let home:string;try{home=cacheAreaHomeV1(root,"dependencies").directory;}catch(error){if(error instanceof Error&&error.name==="CacheAreaDetachedError")return[];throw error;}
 const store=join(home,"m"),removed=[...repairDanglingDependencyLinksV1(store,root,checkpoint),...unbindUnresolvedDependencyLinksV1(store,root)];
 if(removed.length)console.error("[DATA] Dangling dependency links unbound "+JSON.stringify({version:1,purpose:"dependency-dangling-links-unbound",count:removed.length,links:removed.slice(0,16)}));
 return removed;
}

/** 🐍️ Whether a dependency command also synchronizes the Python environment: `ensure` only while it is missing, `sync --all` always, a scoped sync or a lock refresh never.
 * @see ./🧪️tests/🟦️.ts */
export const pythonSyncDueV1=(mode:"sync"|"lock"|"ensure",selection:Readonly<{kind:"all"|"scope"|"scopes"}>,missing:boolean):boolean=>mode==="ensure"?missing:mode==="sync"&&selection.kind==="all";

/** 🎟️ Rechecks missing Python after the deferred dependency grant is admitted. */
export async function ensureMissingPythonV1(check:()=>void,missing:()=>boolean|Promise<boolean>,admit:(run:()=>Promise<void>)=>Promise<void>,sync:()=>Promise<void>):Promise<void>{
 check();
 if(!await missing())return;
 await admit(async()=>{
  check();
  if(await missing())await sync();
 });
}

/** 🛂️ Accepts only the producer’s direct, pre-publication admission refusal. */
export function dependencyCommandAdmissionV1(error:unknown):Readonly<{scope:string;neededBytes:number;freeBytes:number}>|undefined{
 const cause=error instanceof Error?error.cause:undefined;
 if(!cause||typeof cause!=="object"||!("purpose" in cause)||cause.purpose!=="dependency-admission-refusal"||!("version" in cause)||cause.version!==1||!("scope" in cause)||typeof cause.scope!=="string"||!cause.scope||!("neededBytes" in cause)||!Number.isSafeInteger(cause.neededBytes)||Number(cause.neededBytes)<0||!("freeBytes" in cause)||!Number.isSafeInteger(cause.freeBytes)||Number(cause.freeBytes)<0)return undefined;
 return {scope:cause.scope,neededBytes:Number(cause.neededBytes),freeBytes:Number(cause.freeBytes)};
}

/** 🔁️ Retries a command once only after its scoped invocation has closed and its remedy succeeds. */
export async function retryDependencyCommandV1(run:()=>Promise<void>,remedy:(error:unknown)=>Promise<boolean>):Promise<void>{
 try{await run();}catch(error){if(!await remedy(error))throw error;await run();}
}

/** 📦️ Runs dependency production without importing command-driver tests or graph task backends. */
export async function runCapturedBuildSourceV1(args:readonly string[],proof:CapturedBuildCommandProofV1):Promise<void>{
 if(answerKernelCheckV1(args,proof))return;
 await runCapturedRepositoryKernelV1(args,proof,import.meta.semioCapturedImplementationIdentity,import.meta.semioCapturedLoaderIdentity,async(root,args,original,phase)=>{
  readOwnedBuildInvocationV1(root,original,args);
  const selected=parseBuildInvocationV1(args,process.env);
  if(buildInvocationRequestsHelpV1(selected.args)){console.log(buildHelpForArgumentsV1(selected.args,process.env));return;}
  if(selected.args[0]!=="dependencies")throw Error("Dependency command kernel required");
  const withCommand=(body:(context:RepositoryCommandContextV1,actual:ResourceLeaseControl)=>Promise<void>)=>
   withRepositoryCommandDiagnosticsV1(root,original,phase,actual=>withRepositoryCommandEnvironmentV1(root,args,original,actual,context=>body(context,actual)));
  let ensure=false;
  await retryDependencyCommandV1(()=>withCommand(async({resolved,invocation},actual)=>{
   const{mode,selection}=readBuildDependencyInvocationV1(resolved.args);
   if(mode==="ensure"){
    const{ensureBuildEnvironmentV1,capacityBuildEnvironmentInstallerV1}=await import("../../🚀️bootstrap/🟦️.ts");
    await repairDependencyLinksV1(root,()=>checkResourceLeaseControl(actual));
    await ensureBuildEnvironmentV1(root,invocation,actual,capacityBuildEnvironmentInstallerV1);
    ensure=true;
    return;
   }
   await new(mode==="lock"?RefreshLockScript:SyncScript)(root,root,invocation).run(selection.kind==="all"?["--all"]:selection.kind==="scope"?["--scope",selection.owner]:selection.owners.flatMap(owner=>["--scope",owner]));
   if(pythonSyncDueV1(mode,selection,pythonEnvironmentMissingV1(root)))await new NativeDependenciesScript(root,root,invocation).run(["python"]);
  }),async error=>{
   checkResourceLeaseControl(phase);
   const refusal=dependencyCommandAdmissionV1(error);if(refusal===undefined)return false;
   const {growJavascriptDependencyImageV1}=await import("../../../⚡️caching/🚀️bootstrap/📦️dependencies/🪴️image-growth/🟦️.ts"),grown=await growJavascriptDependencyImageV1(root,original,phase,refusal);
   checkResourceLeaseControl(phase);return grown;
  });
  if(ensure)await ensureMissingPythonV1(
   ()=>checkResourceLeaseControl(phase),
   async()=>{let ready=false;await withCommand(async({invocation},actual)=>{ready=await isOwnedPythonReadyV1("workspace",root,invocation,actual);});return !ready;},
   async run=>{
    const{withBuildCapacityV1,requireRanHereV1}=await import("../../🌡️host-capacity/🟦️.ts");
    requireRanHereV1(await withBuildCapacityV1(["dependencies","ensure"],process.env,run,{control:phase,admitDeferred:true,cwd:root,repositoryRoot:root}));
   },
   ()=>withCommand(({invocation},actual)=>new NativeDependenciesScript(root,root,invocation).runWithControl(["python"],actual,true)),
  );
 });
}
