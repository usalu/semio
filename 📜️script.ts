#!/usr/bin/env repo
/**
 * 🧭️ Monorepo command router: `repo ./📜️script.ts <command> [segments…]` (e.g. `📜️script.ts dev storybook`, `📜️script.ts dev mcp stdio os`).
 * The commands, what each needs before it starts and its help live in the registry `🎛️commands/🗂️registry/🔣️.json`; a command that needs the locked dependencies gets them installed through `repo dependencies ensure` before its module is loaded, and `<command> --help` never loads a command.
 */
import type { TechnologyLinter } from "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🚨️policy/🧩️linters/🟦️.ts";
import { type BreachRecord } from "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🚨️policy/🔖️breach/🟦️.ts";
import { ScriptRouter, withHandledScriptInvocationSignalV1, receiveScriptProcessInvocation, SCRIPT_PROCESS_INVOCATION_ENV } from "./🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { registerRootCommandsV1, rootCommandHelpV1, rootCommandRegistryV1 } from "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎛️commands/🗂️registry/🟦️.ts";
import { dependencyGateV1 } from "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎛️commands/🗂️registry/🥾️provision/🟦️.ts";
import { dirname } from "node:path";
import { fileURLToPath } from "node:url";
import {defaultPlaygroundSourceCutArgumentsV1,sourceCutOptionV1} from "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📸️cut-flag/🟦️.ts";

import {rootDevPlaygroundRequestV1} from "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts";

const WORKSPACE_ROOT = dirname(fileURLToPath(import.meta.url));

/** 🎟️ Holds the root reservation before a fresh React source-cut birth and through its dispatch. */
export function withRootPlaygroundBirthCapacityV1<T>(argv:readonly string[],environment:NodeJS.ProcessEnv,guard:(body:(admitted:Readonly<Record<string,string>>)=>Promise<T>)=>Promise<T>,body:(admitted:Readonly<Record<string,string>>,guarded:boolean)=>Promise<T>):Promise<T>{
 const request=rootDevPlaygroundRequestV1(argv);
 return environment[SCRIPT_PROCESS_INVOCATION_ENV]===undefined&&request?.renderer==="react"&&request.sourceCut===true&&!request.serveExisting&&!(request.variant==="layout"&&request.profile==="prototype"&&request.sourceCutDigest!==undefined)?guard(admitted=>body(admitted,true)):body({},false);
}

//#region 🔖️Dispatch
const registry = rootCommandRegistryV1();
const provision = dependencyGateV1(WORKSPACE_ROOT, registry);
const router = registerRootCommandsV1(new ScriptRouter(WORKSPACE_ROOT, WORKSPACE_ROOT), registry, {
  repo: async () => (await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🏗️build/📜️script/🟦️.ts")).RepoScript,
  dev: async () => (await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🎛️commands/🛠️dev/🟦️.ts")).DevScript,
  verify: async () => (await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎛️commands/✅️verify/🌳️root/🟦️.ts")).RootVerifyScript,
  test: async () => (await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎛️commands/🧪️test/🚦️root/🟦️.ts")).RootTestScript,
  components: async () => (await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🎛️commands/🚀️release/🟦️.ts")).ComponentsScript,
  bench: async () => (await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🎛️commands/🧪️test/🟦️.ts")).BenchScript,
}, async (command, segments, invocation) => {
  if (command.id === "dev" && sourceCutOptionV1(segments.at(-1))) {
    const {admitRootReceivedPlaygroundDependenciesV1,admitRootBoundPlaygroundDependenciesV1} = await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🚪️entry/🟦️.ts");
    if (admitRootReceivedPlaygroundDependenciesV1(invocation) || await admitRootBoundPlaygroundDependenciesV1(WORKSPACE_ROOT,["dev",...segments],invocation)) return;
  }
  await provision(command, segments, invocation);
});
//#endregion 🔖️Dispatch

/** 🧷️ Issues only the verified origin's exact playground capability for its held code root. */
async function heldPlaygroundCapabilitiesV1(origin:string,codeRoot:string,args:readonly string[],environment:NodeJS.ProcessEnv){
 const {rootCommandFreshCapabilitiesV1}=await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎛️commands/🌱️birth/🟦️.ts");
 return {...await rootCommandFreshCapabilitiesV1(origin,args,environment),codeRoot};
}

/** 🎟️ Starts a verified held-runtime parent under ordinary root capacity and Original. */
async function runHeldPlaygroundParentV1(args:readonly string[],bootstrap:typeof import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🌱️bootstrap/🟦️.ts")):Promise<void>{
 if(process.env[SCRIPT_PROCESS_INVOCATION_ENV]!==undefined)throw Error("Fresh held playground invocation required");
 const stop=new AbortController(),{onTerminationV1}=await import("./🧰️framework/🔨️modules/⚙️runtime/🏁️main/🟦️.ts");
 const release=onTerminationV1(signal=>{process.exitCode=signal==="SIGHUP"?129:signal==="SIGTERM"?143:130;stop.abort(new Error("Held playground interrupted: "+signal));});
 try{await bootstrap.withHeldRuntimePlaygroundBootstrapV1(WORKSPACE_ROOT,args,stop.signal,async(token,facts)=>{
  const [{runRootCommandWithRestartV1,runWorkspaceScriptMain},{withRootCommandCapacityV1,BUILD_HOST_CAPACITY_POLICY_V1},{residentBuildReservationV1,residentRootReservationV1},{hostCapacityDirectoryV1,readHostEstimateStoreV1},{createIssuedResourceControlV1,withScriptInvocationSignalV1}]=await Promise.all([
   import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🚨️policy/🧭️entrypoints/🟦️.ts"),
   import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts"),
   import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛰️resident-servers/🟦️.ts"),
   import("./🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts"),
   import("./🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),
  ]);
  const estimates=readHostEstimateStoreV1(hostCapacityDirectoryV1(process.env)),megabytes=residentRootReservationV1(args,BUILD_HOST_CAPACITY_POLICY_V1,estimates,Date.now());
  const outcome=await runRootCommandWithRestartV1(()=>withRootCommandCapacityV1("root:"+args.slice(0,3).join(" "),(environment,pending)=>runWorkspaceScriptMain(router,{
   argv:args,capacityEnvironment:environment,capacityPending:pending,retryFreshBuild:true,
   freshCapabilities:()=>heldPlaygroundCapabilitiesV1(facts.origin,facts.executionRoot,args,process.env),
   withReceivedInvocation:invocation=>withScriptInvocationSignalV1(invocation,stop.signal,actual=>bootstrap.withHeldRuntimeBootstrapInvocationV1(token,actual,()=>bootstrap.withHeldRuntimeBoundCloneV1(actual,createIssuedResourceControlV1(actual,"dev:playground:runtime-overlay",0),facts.executionRoot,facts.origin,args))),
  }),{signal:stop.signal,retainReservation:residentBuildReservationV1(args),...megabytes===undefined?{}:{megabytes}}));
  if(outcome.status!=="completed")process.exitCode=outcome.code;
 });}catch(error){if(!Object.is(error,stop.signal.reason))throw error;}finally{release();}
}

/** 🪟️ Runs the verified bound clone as the prepared playground parent under a fresh scoped Original. */
async function runHeldPlaygroundBoundV1(args:readonly string[],bootstrap:typeof import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🌱️bootstrap/🟦️.ts"),token:import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🌱️bootstrap/🟦️.ts").HeldRuntimeBootstrapV1,origin:string,signal:AbortSignal):Promise<void>{
 const environment={...process.env},wire=process.env[SCRIPT_PROCESS_INVOCATION_ENV];
 delete process.env[SCRIPT_PROCESS_INVOCATION_ENV];
 try{
  const [{runRootCommandWithRestartV1,runWorkspaceScriptMain},{withScriptInvocationSignalV1}]=await Promise.all([
   import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🚨️policy/🧭️entrypoints/🟦️.ts"),
   import("./🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),
  ]);
  const capacityEnvironment=Object.fromEntries(Object.entries(environment).filter((entry):entry is [string,string]=>entry[0]!==SCRIPT_PROCESS_INVOCATION_ENV&&typeof entry[1]==="string"));
  const outcome=await runRootCommandWithRestartV1(()=>runWorkspaceScriptMain(router,{
   argv:args,capacityEnvironment,retryFreshBuild:true,
   freshCapabilities:()=>heldPlaygroundCapabilitiesV1(origin,WORKSPACE_ROOT,args,process.env),
   withReceivedInvocation:(invocation,dispatch)=>withScriptInvocationSignalV1(invocation,signal,actual=>bootstrap.withHeldRuntimeBootstrapInvocationV1(token,actual,()=>dispatch(actual))),
  }),{environment});
  if(outcome.status!=="completed")process.exitCode=outcome.code;
 }finally{if(wire!==undefined)process.env[SCRIPT_PROCESS_INVOCATION_ENV]=wire;}
}

/** ⚖️ The Wave 4 app-plugin consistency lint the policy runner loads from this script (`repo ./📜️script.ts policy`). */
export const policy = async (_l: TechnologyLinter): Promise<BreachRecord[]> => {
  const { policyBreaches } = await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/⚖️laws/🧩️plugin-consistency/🧭️breaches/🟦️.ts");
  return policyBreaches();
};

if (import.meta.main) {
  const rawArgs = process.argv.slice(2);
  const bootstrap = await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🌱️bootstrap/🟦️.ts");
  if (rawArgs[0] === bootstrap.heldRuntimeChildFlagV1) {
    const args = rawArgs.slice(1);
    if (args[0] === "semio-mcp-model-v1") {
      if (args.length !== 2) throw Error("Exact held MCP model frame required");
      const {AsyncResource} = await import("node:async_hooks"), birth = new AsyncResource("held-mcp-model-child");
      try {
        await bootstrap.receiveHeldRuntimeFrameV1((digest, signal, bindingDigest) => receiveScriptProcessInvocation(process.env, async parent => {
          const {receiveHeldMcpModelV1} = await import("./🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/📦️component-models/🚀️child/📜️contract/📥️receiver.ts");
          await receiveHeldMcpModelV1(WORKSPACE_ROOT,args[1]!,digest,signal,bindingDigest,parent,birth);
        }));
      } finally { birth.emitDestroy(); }
    } else if (bootstrap.heldRuntimePlaygroundEntryV1(args, false, true) === "bound") {
      const {AsyncResource} = await import("node:async_hooks"), birth = new AsyncResource("held-playground-child");
      try {
        await bootstrap.receiveHeldRuntimeFrameV1((digest, signal, bindingDigest) => receiveScriptProcessInvocation(process.env, parent =>
          bootstrap.withHeldBoundRuntimePlaygroundV1(WORKSPACE_ROOT,args,digest,signal,bindingDigest,parent,(token,facts) =>
            birth.runInAsyncScope(() => runHeldPlaygroundBoundV1(args,bootstrap,token,facts.origin,signal)))));
      } finally { birth.emitDestroy(); }
    } else {
      const { AsyncResource } = await import("node:async_hooks");
      const birth = new AsyncResource("held-exec-child");
      try {
        await bootstrap.receiveHeldRuntimeFrameV1((digest, signal, bindingDigest) => receiveScriptProcessInvocation(process.env, async parent => {
          const environment = { ...process.env };
          delete environment[SCRIPT_PROCESS_INVOCATION_ENV];
          await bootstrap.withHeldBoundRuntimeExecV1(WORKSPACE_ROOT, args, digest, signal, bindingDigest, parent, environment, async (token, facts) => {
            const { runBuildCliV1 } = await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🏗️build/📜️script/🟦️.ts");
            await birth.runInAsyncScope(() => runBuildCliV1(facts.origin, args, environment, token));
          });
        }));
      } finally { birth.emitDestroy(); }
    }
  } else {
  const args = defaultPlaygroundSourceCutArgumentsV1(rawArgs);
  if (args[0] === "dev") (await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🚧️refusal/🪞️store-read/📣️notice/🟦️.ts")).noteSilentStoreV1(WORKSPACE_ROOT, process.env, line => console.error(line));
  const help = args[0] === "repo" || args[0] === "policy" ? undefined : rootCommandHelpV1(registry, args, process.env);
  if (help !== undefined) console.log(help);
  else if (bootstrap.heldRuntimePlaygroundRequestV1(args) && bootstrap.heldRuntimePlaygroundEntryV1(args,(await import("node:fs")).existsSync(new URL(".snapshot.json",import.meta.url)),false,process.env[SCRIPT_PROCESS_INVOCATION_ENV]!==undefined)==="parent") await runHeldPlaygroundParentV1(args,bootstrap);
  else if (args[0] === "repo") {
    const { runBuildCliV1 } = await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🏗️build/📜️script/🟦️.ts");
    const { existsSync } = await import("node:fs");
    if (existsSync(new URL(".snapshot.json", import.meta.url)) && await bootstrap.heldRuntimeExecRequestV1(args, process.env)) {
      const stop = new AbortController();
      await bootstrap.withHeldRuntimeExecBootstrapV1(WORKSPACE_ROOT, args, stop.signal, process.env, (token, facts) => runBuildCliV1(facts.origin, args, process.env, token));
    } else await runBuildCliV1(WORKSPACE_ROOT, args);
  }
  else {
    if (args[0] === "dev" && args[1] === "browser-site") {
      const {rootDevBrowserModeV1} = await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🌐️browser/🟦️.ts");
      rootDevBrowserModeV1(args, process.env);
    }
    if (args[0] === "dev" && args[1] === "playground" && process.env[SCRIPT_PROCESS_INVOCATION_ENV] === undefined) {
      const {admittedPreflightGateV1} = await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🚦️preflight/admission.ts");
      const stop = new AbortController();
      const {onTerminationV1} = await import("./🧰️framework/🔨️modules/⚙️runtime/🏁️main/🟦️.ts");
      let interrupted = 0;
      const release = onTerminationV1(signal => { interrupted = signal === "SIGTERM" ? 143 : signal === "SIGHUP" ? 129 : 130; stop.abort(); });
      try {
        const status = await admittedPreflightGateV1(WORKSPACE_ROOT, args, process.env, console.log, undefined, stop.signal);
        if (status !== undefined) process.exit(status);
      } catch (error) {
        if (!stop.signal.aborted) throw error;
        process.exit(interrupted);
      } finally { release(); }
    }
    const early = args.slice(0,4).join(" ") === "dev mcp stdio os" ? (await import("./🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🚪️gateway/⏳️early/🟦️.ts")).beginEarlyMcpInputV1(process.stdin) : undefined;
    try {
    const { dispatchPolicyArgv, runRootCommandWithRestartV1, runWorkspaceScriptMain } = await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🚨️policy/🧭️entrypoints/🟦️.ts");
    if (!(await dispatchPolicyArgv(args, import.meta.url))) {
      const {prepareRootPlaygroundBirthV1,rootCommandFreshCapabilitiesV1,rootCommandRetriesFreshBuildV1,rootDevMcpBuildRequestV1,rootDevMcpModelBuildRequestV1}=await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎛️commands/🌱️birth/🟦️.ts");
      const { withLazyRootCommandCapacityV1, withRootCommandCapacityV1, withOrchestratorCapacityV1, BUILD_HOST_CAPACITY_POLICY_V1 } = await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts");
      const { residentServerV1, residentBuildReservationV1, residentServiceReservationV1, residentRootReservationV1, residentOrchestratorMegabytesV1 } = await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛰️resident-servers/🟦️.ts");
      const { hostCapacityDirectoryV1, readHostEstimateStoreV1 } = await import("./🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts");
      const estimates = readHostEstimateStoreV1(hostCapacityDirectoryV1(process.env)), now = Date.now();
      const serviceMegabytes = residentServiceReservationV1(args, BUILD_HOST_CAPACITY_POLICY_V1, estimates, now);
      const matrixMegabytes = args[0] === "dev" && args[1] === "process-matrix"
        ? (await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🟦️.ts")).processMatrixSourceReserveMegabytesV1(args)
        : undefined;
      const rootMegabytes = matrixMegabytes ?? residentRootReservationV1(args, BUILD_HOST_CAPACITY_POLICY_V1, estimates, now);
      const outcome = await runRootCommandWithRestartV1(async () => {
        const label = "root:" + args.slice(0, 3).join(" ");
        const reservation = { ...early ? {signal:early.signal} : {}, retainReservation: residentBuildReservationV1(args), ...serviceMegabytes !== undefined ? { service: true, megabytes: serviceMegabytes } : rootMegabytes !== undefined ? { megabytes: rootMegabytes } : {} };
        return withRootPlaygroundBirthCapacityV1(args,process.env,body=>withRootCommandCapacityV1(label,admitted=>body(admitted),reservation),async (birthCapacity,birthGuarded)=>{
        early?.signal.throwIfAborted();
        const birthEnvironment = {...process.env,...birthCapacity};
        const prepared = await prepareRootPlaygroundBirthV1(args, birthEnvironment, () => rootCommandFreshCapabilitiesV1(WORKSPACE_ROOT,args,birthEnvironment));
        early?.signal.throwIfAborted();
        type Options = NonNullable<Parameters<typeof runWorkspaceScriptMain>[1]>;
        const dispatch = async (capacityEnvironment: Readonly<Record<string, string>>, capacityPending: Options["capacityPending"], serviceCapacity?: Options["serviceCapacity"]) => {
          const run = (selected:readonly string[]) => runWorkspaceScriptMain(router,{argv:[...selected],capacityEnvironment,capacityPending,...serviceMegabytes!==undefined?{serviceCapacity}:{},
          freshCapabilities:async()=>{early?.signal.throwIfAborted();const value=await(prepared??rootCommandFreshCapabilitiesV1(WORKSPACE_ROOT,selected,{...process.env,...capacityEnvironment}));early?.signal.throwIfAborted();return value;},retryFreshBuild:rootCommandRetriesFreshBuildV1(selected),
          withReceivedInvocation: async (invocation, dispatch) => {
            const route = async (actual:typeof invocation) => {
              if (selected[0] !== "dev" || selected[1] !== "playground" || !sourceCutOptionV1(selected.at(-1))) return dispatch(actual);
              const {withRootReceivedPlaygroundV1} = await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🚪️entry/🟦️.ts");
              return withRootReceivedPlaygroundV1(WORKSPACE_ROOT, selected, actual, () => dispatch(actual));
            };
            if (!early) return route(invocation);
            await withHandledScriptInvocationSignalV1(invocation,early.signal,route);
          }});
          if (args[0] === "dev" && args[1] === "process-matrix") {
            const {runProcessMatrixSourceArgumentsV1} = await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🟦️.ts");
            return runProcessMatrixSourceArgumentsV1(WORKSPACE_ROOT,args,process.env,capacityEnvironment,run);
          }
          return run(args);
        };
        if (birthGuarded) return dispatch(birthCapacity, undefined);
        const orchestrator = args[3] === "react" ? residentOrchestratorMegabytesV1(args, process.memoryUsage().rss / 1048576) : undefined;
        if (orchestrator !== undefined && typeof withOrchestratorCapacityV1 === "function") return withOrchestratorCapacityV1(label + " orchestrator", orchestrator, () => withLazyRootCommandCapacityV1(label, dispatch, reservation), early ? {signal:early.signal} : {});
        if (rootDevMcpBuildRequestV1(args) || rootDevMcpModelBuildRequestV1(args)!==null || args[0] === "dev" && args[1] === "playground" && args[3] === "react") return withLazyRootCommandCapacityV1(label, dispatch, reservation);
        return withRootCommandCapacityV1(label, dispatch, { ...reservation, background: residentServerV1(args) });
        });
      });
      if (outcome.status !== "completed") process.exitCode = outcome.code;
    }
    } catch (error) {
      if (early === undefined || error !== early.endReason) throw error;
    } finally { early?.dispose(); }
  }
  }
}
