#!/usr/bin/env repo
import { ScriptRouter, findWorkspaceRoot, receiveScriptProcessInvocation, runScriptMain, SCRIPT_PROCESS_INVOCATION_ENV, createScriptProcessEnvelope, readScriptPolicy, withScriptProcessEnvelope, withScriptInvocationCapacityV1, withScriptInvocationSignalV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { isMainModuleV1 } from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏁️main/🟦️.ts";
import { SetupScript } from "./🟦️.ts";
import { setupDependenciesCallerV1 } from "./caller.ts";

/** 🔧️ The TypeScript owner of the one subcommand the native `repo setup` delegates: `deps`.
 * @see 🦀️.rs */
const workspace = findWorkspaceRoot(import.meta.dirname);
const router = new ScriptRouter(workspace, workspace).register("setup", SetupScript);

/** 🌱️ Runs an exact native setup dependency request under its own admitted Original. */
async function runFreshSetupDependenciesV1(root:string,argv:readonly string[],environment:NodeJS.ProcessEnv):Promise<void>{
 if(environment[SCRIPT_PROCESS_INVOCATION_ENV]!==undefined||environment.SEMIO_SCRIPT_CAPABILITIES!==undefined||environment.SEMIO_SCRIPT_POLICY!==undefined)throw Error("Fresh setup dependency invocation required");
 const capabilities=setupDependenciesCallerV1(root,argv,environment),policy=readScriptPolicy({version:1,owner:"setup:dependencies",maximumElapsedMilliseconds:0}),stop=new AbortController(),cancel=()=>stop.abort(new Error("Setup dependency request cancelled"));
 process.once("SIGINT",cancel);process.once("SIGTERM",cancel);
 try{
  const {withRootCommandCapacityV1}=await import("../../🏗️build/🌡️host-capacity/🟦️.ts");
  await withRootCommandCapacityV1("root:"+argv.join(" "),capacity=>withScriptProcessEnvelope(createScriptProcessEnvelope(policy,capabilities,Date.now()),original=>withScriptInvocationCapacityV1(original,capacity,()=>withScriptInvocationSignalV1(original,stop.signal,invocation=>runScriptMain(router,{invocation,argv})))),{environment,signal:stop.signal});
 }finally{process.off("SIGINT",cancel);process.off("SIGTERM",cancel);}
}

if (isMainModuleV1(import.meta.url)) {
 const argv=process.argv.slice(2);
 if(process.env[SCRIPT_PROCESS_INVOCATION_ENV]!==undefined)await receiveScriptProcessInvocation(process.env,(original)=>runScriptMain(router,{invocation:original,argv}));
 else await runFreshSetupDependenciesV1(workspace,argv,process.env);
}
