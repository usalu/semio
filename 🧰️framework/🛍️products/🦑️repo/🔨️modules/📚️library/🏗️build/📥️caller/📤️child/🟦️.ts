import {bootstrapRepoCommandV1} from "../🚪️command/🟦️.ts";
import type { NativeBuildCallerCapabilitiesV1 } from "../📋️contract/🟦️.ts";
import callerSchema from"../../🧬️schema/📥️caller.json" with { type: "json" };
import {buildOperationHasNeutralBootstrapV1} from "../../⚙️operations/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {advanceScriptInvocation,scriptInvocationBudget,requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {compilerAdmissionBudgetV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {runOwnedCommand} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";

/** 🛠️ Declares concrete resources for the selected build implementation. */
export async function createBuildBootstrapCapabilitiesV1(root:string,arguments_:readonly string[],environment:NodeJS.ProcessEnv) {
  const {parseBuildInvocationV1,resolveBuildInvocationV1,readBuildDependencyInvocationV1}=await import("../../🧭️invocation/🟦️.ts");
  const args=arguments_[0]==="repo"?arguments_.slice(1):arguments_,authored=environment.SEMIO_SCRIPT_CAPABILITIES===undefined?undefined:JSON.parse(environment.SEMIO_SCRIPT_CAPABILITIES),effective={...environment,...(environment.SEMIO_BUILD_MODE===undefined&&authored?.buildMode?{SEMIO_BUILD_MODE:authored.buildMode}:{})},selected=parseBuildInvocationV1(args,effective),resolved=resolveBuildInvocationV1(root,selected.args,effective);
  const {createNativeBuildCallerCapabilitiesV1,readBuildAuthoringCapabilitiesV1}=await import("../🟦️.ts");
  if(arguments_[0]==="repo"){const {buildInvocationRequestsHelpV1}=await import("../../🧭️invocation/🟦️.ts"),command=resolved.args[0];if(command!==undefined&&!buildInvocationRequestsHelpV1(resolved.args)){const known=((await import("../../⚙️operations/🔣️catalog.json",{with:{type:"json"}})).default.operations as readonly {name:string}[]).map(row=>row.name);if(!known.includes(command))throw Error(`Unknown repo command "${command}"; expected one of: ${known.join(", ")} / Unbekannter repo-Befehl "${command}"; erwartet wird einer von: ${known.join(", ")}`);}}
  if(resolved.args[0]==="preflight"){const {buildInvocationRequestsHelpV1}=await import("../../🧭️invocation/🟦️.ts");if(!buildInvocationRequestsHelpV1(resolved.args)){const {readBuildPreflightArgumentsV1}=await import("../../🩺️preflight/🟦️.ts");readBuildPreflightArgumentsV1(resolved.args);}}
  const launchArgs=selected.launchArgs??selected.args;
  const grant=authored===undefined?createNativeBuildCallerCapabilitiesV1(root,launchArgs,selected.tool,{...effective,...resolved.env}):readBuildAuthoringCapabilitiesV1(root,launchArgs,selected.tool,authored,effective);
  if(effective.SEMIO_BUILD_MODE!==undefined&&effective.SEMIO_BUILD_MODE!==grant.buildMode)throw Error("Original authored build mode changed");
  const expanded=await expandBuildBootstrapCapabilitiesV1(root,selected.args,effective,grant);
  if(selected.args[0]!=="service"||selected.args[1]!=="executor")return expanded;
  const{createServiceGrantV1}=await import("../🛰️service/🟦️.ts"),holder={...expanded,service:createServiceGrantV1(root,effective)};
  if(validateJsonSchemaSubset(callerSchema,holder).length)throw Error("Closed build service capabilities required");return holder;
}

async function expandBuildBootstrapCapabilitiesV1(root:string,args:readonly string[],effective:NodeJS.ProcessEnv,grant:NativeBuildCallerCapabilitiesV1){
 const{readNativeRepoRecoveryPlanV1,nativeRepoRecoveryBuildDescendantsV1}=await import("../../🚀️bootstrap/⌨️cli/🟦️.ts");
 const{parseBuildInvocationV1,resolveBuildInvocationV1}=await import("../../🧭️invocation/🟦️.ts"),{nxOperationArgumentsV1}=await import("../../../⚡️caching/🚀️bootstrap/🛠️tools/⚙️operations/🟦️.ts"),selected=parseBuildInvocationV1(args,{...effective,SEMIO_BUILD_TOOL:grant.tool});if(selected.tool!==grant.tool)throw Error("Original bootstrap build implementation changed");
  const {watchBuildChildArgumentsV1,maximumWatchBuildDescendantsV1}=await import("../../🧭️selection/👁️watch/🟦️.ts"),launches=[...grant.launches],pending=[selected.args],seen=new Set<string>();
  const add=(request:readonly string[])=>{if(!launches.some(owned=>JSON.stringify(owned)===JSON.stringify(request)))launches.push([...request]);};
  while(pending.length){
   const args=pending.shift()!,key=JSON.stringify(args);if(seen.has(key))continue;if(seen.size>=maximumWatchBuildDescendantsV1)throw Error("Bounded watch descendant declarations required");seen.add(key);
   const parsed=parseBuildInvocationV1(args,{...effective,SEMIO_BUILD_TOOL:selected.tool});if(parsed.tool!==selected.tool)throw Error("Watch callback cannot change the original build implementation");
   const invocation=resolveBuildInvocationV1(root,parsed.args,{...effective,SEMIO_BUILD_MODE:grant.buildMode}),command=invocation.args[0],tools=invocation.args[2]??selected.tool,nativeRecovery=readNativeRepoRecoveryPlanV1(root,invocation.args),main=nativeRecovery?undefined:await(await import("../../🔌️backends/🚀️launch/🟦️.ts")).buildBackendBootstrapV1(invocation.args,selected.tool);
   add(["repo",...parsed.args]);
   for(const child of nativeRepoRecoveryBuildDescendantsV1(root,invocation.args))pending.push([...child]);
    if(nativeRecovery)continue;
   if(["build","test","dev","run"].includes(command??"")){const{storybookBuildDescendantsV1}=await import("../../📖️storybook/🧰️preparation/🕸️engines/🟦️.ts");for(const child of await storybookBuildDescendantsV1(root,invocation.args,{...effective,SEMIO_BUILD_MODE:grant.buildMode}))pending.push([...child]);}
   if(command==="run"&&invocation.args[1]?.startsWith("@semio-tech/repo-dashboard-rs:")){const{dashboardBuildDescendantsV1}=await import("../../../⚡️caching/🚀️bootstrap/🎛️dashboard/📦️installation/🟦️.ts");for(const child of dashboardBuildDescendantsV1(invocation.args))pending.push(child);}
   if(main){const{resolveNxBootstrapLaunchesV1}=await import("../../../⚡️caching/🚀️bootstrap/📥️caller/🟦️.ts"),nx=resolveNxBootstrapLaunchesV1(root,[main.namespace,...main.arguments],{...effective,...invocation.env,SEMIO_BUILD_MODE:grant.buildMode});for(const launch of nx.launches)add([main.namespace,...launch]);}
   const boundary=invocation.args.indexOf("--"),callback=command==="watch"?watchBuildChildArgumentsV1(root,boundary<0?[]:invocation.args.slice(boundary+1)):undefined;
   if(callback)pending.push(callback);if(invocation.watch)pending.push(["run",invocation.watch,"--output=stream"]);
  }
  const capabilities={...grant,launches};if(validateJsonSchemaSubset(callerSchema,capabilities).length)throw Error("Closed build bootstrap capabilities required");return capabilities;
}

/** 📨️ Projects a declared neutral child beneath the same exact active issued phase. The child is its own root with its own declared request, so it never inherits the pinned graph of its parent: that graph admits only the parent's selection and the child plans (or reads from the sealed generation) exactly its own. */
export async function projectOwnedBuildChildEnvironmentV1(root:string,args:readonly string[],parent:ScriptInvocation,phaseControl:ResourceLeaseControl,changes?:import("../../🧭️selection/👁️watch/🟦️.ts").BuildWatchChangesV1,baseEnvironment:NodeJS.ProcessEnv=process.env):Promise<NodeJS.ProcessEnv>{
 return projectBuildChildEnvironmentV1(root,args,parent,phaseControl,changes,baseEnvironment);
}

async function projectBuildChildEnvironmentV1(root:string,args:readonly string[],parent:ScriptInvocation,phaseControl:ResourceLeaseControl,changes:import("../../🧭️selection/👁️watch/🟦️.ts").BuildWatchChangesV1|undefined,baseEnvironment:NodeJS.ProcessEnv,heldRoot?:string):Promise<NodeJS.ProcessEnv>{
 requireIssuedResourceControlInvocationV1(phaseControl,parent);checkResourceLeaseControl(phaseControl);
 const labels=changes===undefined?{}:(await import("../../🧭️selection/👁️watch/🟦️.ts")).buildWatchChangesEnvironmentV1(changes);checkResourceLeaseControl(phaseControl);
 const{readOwnedBuildInvocationV1}=await import("../🟦️.ts");checkResourceLeaseControl(phaseControl);
 const{parseBuildInvocationV1}=await import("../../🧭️invocation/🟦️.ts");checkResourceLeaseControl(phaseControl);
 const{PLAN_HANDOFF_V1}=await import("../../🧭️invocation/🛰️plan/🟦️.ts");checkResourceLeaseControl(phaseControl);
 const{readIssuedScriptProcessEnvelopeV1,scriptProcessEnvironment}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");checkResourceLeaseControl(phaseControl);
 const original=readIssuedScriptProcessEnvelopeV1(parent),{parentGraph:_parentGraph,...caller}=readOwnedBuildInvocationV1(root,parent,args),selected=parseBuildInvocationV1(args,{SEMIO_BUILD_TOOL:caller.tool}),request=["repo",...(selected.launchArgs??selected.args)],declared={...caller,...heldRoot===undefined?{}:{workspaceRoot:heldRoot,originalRoot:root,codeRoot:heldRoot,sourceRoot:heldRoot},arguments:request,selection:request,launches:[request]},environment={...baseEnvironment,SEMIO_BUILD_TOOL:caller.tool,SEMIO_BUILD_MODE:caller.buildMode,CARGO_NET_OFFLINE:String(caller.native.network.offline),CARGO_TARGET_DIR:caller.native.artifactDirectory,SEMIO_SCRIPT_CAPABILITIES:JSON.stringify(declared)},capabilities=await expandBuildBootstrapCapabilitiesV1(heldRoot??root,selected.args,environment,declared);
 checkResourceLeaseControl(phaseControl);if(JSON.stringify((capabilities as any).native)!==JSON.stringify(caller.native))throw Error("Original neutral child native resources changed");
 return scriptProcessEnvironment({...original,capabilities},{...environment,...labels,SEMIO_BUILD_GRAPH_PATH:undefined,SEMIO_BUILD_GRAPH_DIGEST:undefined,SEMIO_BUILD_REUSE_GRAPH:undefined,[PLAN_HANDOFF_V1]:undefined,SEMIO_SCRIPT_CAPABILITIES:undefined,SEMIO_SCRIPT_POLICY:JSON.stringify(original.policy)});
}

/** 🧊️ Launches an issued descendant from the exact live captured exec workspace. */
export async function runHeldExecBuildChildInvocationV1(args:readonly string[],parent:ScriptInvocation,phaseControl:ResourceLeaseControl):Promise<void>{
 const {requireReceivedExecRuntimeV1}=await import("../../⌨️command/📥️entry/🤝️runtime-exec/🟦️.ts"),{readNativeCallerAuthorityV1}=await import("../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts"),{readOwnedBuildInvocationV1}=await import("../🟦️.ts"),scope=requireReceivedExecRuntimeV1(parent),authority=readNativeCallerAuthorityV1(parent.capabilities),root=authority.repositoryRoot;
 const schema=(await import("../../⌨️command/📥️entry/🤝️runtime-exec/🔣️children.json",{with:{type:"json"}})).default;if(validateJsonSchemaSubset(schema,{version:1,kind:"build-child",nonce:"0".repeat(32),id:1,argv:args}).length)throw Error("Bounded held build child controls required");
 const check=()=>{requireIssuedResourceControlInvocationV1(phaseControl,parent);checkResourceLeaseControl(phaseControl);if(requireReceivedExecRuntimeV1(parent)!==scope||authority.role!=="build-orchestration"||scope.origin!==root||scope.executionRoot!==authority.codeRoot)throw Error("Exact live held exec build authority required");readOwnedBuildInvocationV1(root,parent,args);};
 check();const child=await projectBuildChildEnvironmentV1(root,args,parent,phaseControl,undefined,process.env,scope.executionRoot);check();
 const progress=async()=>{check();await advanceScriptInvocation(parent,"build:neutral-child","running");check();};await progress();const [executable,arguments_,environment]=bootstrapRepoCommandV1(scope.executionRoot,args,child),milliseconds=compilerAdmissionBudgetV1(phaseControl);
 await runOwnedCommand(executable,arguments_,scope.executionRoot,"build:neutral-child",scriptInvocationBudget(parent,milliseconds),{env:environment,signal:AbortSignal.any([phaseControl.signal,scope.signal]),onProgress:progress});check();
}

/** 🧷️ Launches a predeclared neutral descendant within its actual parent's finite phase and signal. */
export async function runOwnedBuildChildInvocationV1(root:string,args:readonly string[],parent:ScriptInvocation,phaseControl:ResourceLeaseControl,changes?:import("../../🧭️selection/👁️watch/🟦️.ts").BuildWatchChangesV1):Promise<void>{
 requireIssuedResourceControlInvocationV1(phaseControl,parent);checkResourceLeaseControl(phaseControl);
 const child=await projectOwnedBuildChildEnvironmentV1(root,args,parent,phaseControl,changes);checkResourceLeaseControl(phaseControl);
 const progress=async()=>{checkResourceLeaseControl(phaseControl);await advanceScriptInvocation(parent,"build:neutral-child","running");checkResourceLeaseControl(phaseControl);};await progress();
 const milliseconds=compilerAdmissionBudgetV1(phaseControl);
 const [executable,arguments_,environment]=bootstrapRepoCommandV1(root,args,child);
 await runOwnedCommand(executable,arguments_,root,"build:neutral-child",scriptInvocationBudget(parent,milliseconds),{env:environment,signal:phaseControl.signal,onProgress:progress});checkResourceLeaseControl(phaseControl);
}
