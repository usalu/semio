import type { NativeBuildCallerCapabilitiesV1 } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📋️contract/🟦️.ts";
import type{ResourceLeaseControl}from"../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{requireIssuedResourceControlInvocationV1}from"../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {requireBuildOrchestrationContextV1,projectBuildOrchestrationCapabilitiesV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️orchestration/🟨️.mjs";
import {declaredCapabilitiesV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🛰️service/🟦️.ts";
import authoringSchema from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧬️schema/📥️authoring.json" with { type: "json" };
import schema from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧬️schema/📥️caller.json" with { type: "json" };
import nativeSchema from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧬️schema/🔣️.json" with { type: "json" };
import executionPolicy from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/🔣️policy.json" with { type: "json" };
import { canonicalArchitectureEnvironment } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🌿️environment/🟦️.ts";
import {readNativeOwnerCapabilities } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import type { NativeOwnerCapabilities } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import { validateJsonSchemaSubset } from "../../../../../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { checkScriptInvocation, readIssuedScriptProcessEnvelopeV1, scriptProcessEnvironment, type ScriptInvocation } from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type { BuildExecutionV1, BuildGraphV1 } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📋️model/🟦️.ts";
import type { selectBuildTasksV1 } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️selection/🟦️.ts";
import { resolve } from "node:path";
import {createRequire} from "node:module";
import {buildOperationArgumentsV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🔤️options/🟦️.ts";
/** 🪶️ Loads the Cargo execution contract only when a native owner command asks for it, so no other command pays for the Cargo test harness, its sandbox and the native build storage. */
const issueCargoExecutionBackendV1=(...call:Parameters<typeof import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🏃️execution/🟦️.ts").issueRepositoryCargoExecutionBackendV1>)=>(createRequire(import.meta.url)("../../🏃️process/🦀️cargo/🏃️execution/🟦️.ts") as typeof import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🏃️execution/🟦️.ts")).issueRepositoryCargoExecutionBackendV1(...call);

/** 🔎️ Reports bounded schema diagnostics without serializing caller capabilities. */
function nativeCapabilityRefusalV1(label:string,errors:readonly string[]):Error {
 const details=errors.slice(0,8).map(error=>error.slice(0,256)).join("; "),remaining=errors.length>8?"; additional schema errors omitted":"";
 return Error(label+": "+details+remaining);
}

/** 🎟️ Creates the configured native grant before the build process envelope is issued. */
export function createNativeBuildCallerCapabilitiesV1(root:string,args:readonly string[],tool:string,environment:NodeJS.ProcessEnv):NativeBuildCallerCapabilitiesV1 {
  const policyErrors=validateJsonSchemaSubset(nativeSchema.$defs.NativeOwnerExecutionPolicyV1,executionPolicy);if(policyErrors.length)throw nativeCapabilityRefusalV1("Build native execution policy refused",policyErrors);
  const canonical=canonicalArchitectureEnvironment(root,environment),offline=canonical.CARGO_NET_OFFLINE??"false";
  if(!["true","false"].includes(offline))throw Error("Build native network selection refused");
  const capabilities={tool,workspaceRoot:resolve(root),codeRoot:resolve(root),arguments:["repo",...args],selection:["repo",...args],buildMode:(environment.SEMIO_BUILD_MODE??"prototype") as "prototype"|"release",native:{artifactDirectory:canonical.CARGO_TARGET_DIR!,transport:executionPolicy.transport,child:executionPolicy.child,network:{offline:offline==="true"}},launches:[["repo",...args]]};
  const issues=validateJsonSchemaSubset(schema,capabilities);if(issues.length)throw nativeCapabilityRefusalV1("Build native caller capabilities refused",issues);
  return capabilities;
}

/** 📝️ Admits explicit editor resource grants before an original process envelope is created. */
export function readBuildAuthoringCapabilitiesV1(root:string,args:readonly string[],tool:string,value:unknown):NativeBuildCallerCapabilitiesV1 {
  if(validateJsonSchemaSubset(authoringSchema,value).length)throw Error("Build authoring capabilities refused");
  const declared=value as NativeBuildCallerCapabilitiesV1,request=["repo",...args],workspaceRoot=resolve(root);
  if(resolve(workspaceRoot,declared.workspaceRoot)!==workspaceRoot||resolve(workspaceRoot,declared.codeRoot)!==workspaceRoot||declared.tool!==undefined&&declared.tool!==tool||JSON.stringify(declared.arguments)!==JSON.stringify(request)||JSON.stringify(declared.selection)!==JSON.stringify(request)||!declared.launches.some(launch=>JSON.stringify(launch)===JSON.stringify(request)))throw Error("Original authored build request changed");
  const capabilities={...declared,tool,workspaceRoot,codeRoot:workspaceRoot,native:{...declared.native,artifactDirectory:resolve(workspaceRoot,declared.native.artifactDirectory)}};
  if(validateJsonSchemaSubset(schema,capabilities).length)throw Error("Initial build caller capabilities refused");
  return capabilities;
}

/** 📤️ Combines declared literal defaults with this caller's original task arguments. */
export function buildExecutionArgumentsV1(execution:BuildExecutionV1,args:readonly string[]):string[] {
  if(execution.forwardAllArgs===false)return [];
  const defaults=execution.args??[];
  if(!Array.isArray(defaults)||defaults.some(argument=>typeof argument!=="string"))throw Error("Build execution arguments must be literal strings");
  return [...defaults,...args];
}

/** 🔑️ Issues one inferred native command from the selected graph's original orchestration resources. */
export function issueBuildTaskEnvironmentV1(root:string,invocation:ScriptInvocation,execution:BuildExecutionV1,args:readonly string[],environment:NodeJS.ProcessEnv):NodeJS.ProcessEnv {
 return buildTaskEnvironmentV1(root,invocation,execution,args,environment);
}

function buildTaskEnvironmentV1(root:string,invocation:ScriptInvocation,execution:BuildExecutionV1,args:readonly string[],environment:NodeJS.ProcessEnv,orchestration?:object):NodeJS.ProcessEnv {
  readIssuedScriptProcessEnvelopeV1(invocation);
  const capabilities=declaredCapabilitiesV1(invocation.capabilities as NativeBuildCallerCapabilitiesV1);
  if(validateJsonSchemaSubset(schema,capabilities).length||resolve(capabilities.workspaceRoot)!==resolve(root))throw Error("Original build caller authority required");
  const canonical=canonicalArchitectureEnvironment(root,{...environment,SEMIO_BUILD_MODE:capabilities.buildMode,CARGO_NET_OFFLINE:String(capabilities.native.network.offline)});
  if(resolve(capabilities.native.artifactDirectory)!==canonical.CARGO_TARGET_DIR)throw Error("Build native artifact authority changed");
  const request=execution.nativeOwnerCommand,effective=buildExecutionArgumentsV1(execution,args);
  let selected:object=capabilities;
  if(orchestration!==undefined){if(request!==undefined)throw Error("Native commands cannot receive orchestration authority");selected=orchestration;}
  if(request!==undefined){
    if(validateJsonSchemaSubset(nativeSchema.properties.command,request).length)throw Error("Discovered native build command required");
    const declared=request as NativeOwnerCapabilities["command"],command={...declared,arguments:[...declared.arguments,...effective]},cargoExecutionBackend=issueCargoExecutionBackendV1(root,command,capabilities.native.transport);
    selected=readNativeOwnerCapabilities({version:1,buildMode:capabilities.buildMode,repositoryRoot:root,codeRoot:capabilities.codeRoot,artifactDirectory:capabilities.native.artifactDirectory,command,transport:capabilities.native.transport,child:capabilities.native.child,network:capabilities.native.network,...(cargoExecutionBackend?{cargoExecutionBackend}:{})});
  }
  const result=scriptProcessEnvironment({...readIssuedScriptProcessEnvelopeV1(invocation),capabilities:selected},{...canonical,SEMIO_BUILD_TOOL:capabilities.tool,SEMIO_WORKSPACE_ROOT:root});
  delete result.SEMIO_SCRIPT_CAPABILITIES;
  if(orchestration===undefined)delete result.SEMIO_BUILD_GENERATION_PIN;
  if(execution.ownerArguments)result.SEMIO_OWNER_ARGUMENTS=JSON.stringify({version:1,arguments:effective});
  return result;
}

/** 🪪️ Admits only an already declared Repo request beneath its privately live original; the `--parallel` of a host capacity grant is a resource, not part of the declared identity. */
export function readOwnedBuildInvocationV1(root:string,invocation:ScriptInvocation,args:readonly string[]):NativeBuildCallerCapabilitiesV1{
 const original=readIssuedScriptProcessEnvelopeV1(invocation),capabilities=declaredCapabilitiesV1(original.capabilities as NativeBuildCallerCapabilitiesV1);if(validateJsonSchemaSubset(schema,capabilities).length||resolve(capabilities.workspaceRoot)!==resolve(root)||capabilities.arguments[0]!=="repo")throw Error("Original Repo build caller required");
 const request:string[]=["repo"];let tool=capabilities.tool;const selected:string[]=[];for(let index=0;index<args.length;index++){const argument=args[index]!;if(argument==="--"){selected.push(...args.slice(index));break;}if(argument==="--tool"){tool=args[++index]as typeof tool;continue;}if(argument.startsWith("--tool=")){tool=argument.slice(7)as typeof tool;continue;}if(argument==="--workers"){index++;continue;}if(argument.startsWith("--workers=")){continue;}if(argument==="--graph-policy"){index++;continue;}if(argument.startsWith("--graph-policy=")){continue;}selected.push(argument);}request.push(...buildOperationArgumentsV1(selected));const granted=(list:readonly string[]):string[]=>{const kept:string[]=[];for(let position=0;position<list.length;position++){const word=list[position]!;if(word==="--"){kept.push(...list.slice(position));break;}if(word==="--parallel"||word==="--parallelism"){position++;continue;}if(word.startsWith("--parallel=")||word.startsWith("--parallelism="))continue;kept.push(word);}return kept;},bare=JSON.stringify(granted(request));if(tool!==capabilities.tool||!capabilities.launches.some(launch=>JSON.stringify(granted(launch))===bare))throw Error("Undeclared original Repo build selection");return capabilities;
}

/** 🗺️ Plans one selected request into the declared neutral task roster; the composition root injects its planner so the caller never imports a build tool. */
export type BuildOrchestrationPlannerV1=(graph:BuildGraphV1,request:Awaited<ReturnType<typeof selectBuildTasksV1>>)=>Readonly<{tasks:Readonly<Record<string,Readonly<{args:readonly string[]}>>>}>;

/** 🧭️ Keeps actual pinned graph custody while issuing only a reachable neutral task's declared descendants. */
export async function withBuildOrchestrationTaskEnvironmentV1<T>(root:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,execution:BuildExecutionV1,args:readonly string[],environment:NodeJS.ProcessEnv,context:object,planner:BuildOrchestrationPlannerV1,body:(environment:NodeJS.ProcessEnv,actual:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 requireIssuedResourceControlInvocationV1(phaseControl,invocation);const original=readIssuedScriptProcessEnvelopeV1(invocation),caller=declaredCapabilitiesV1(original.capabilities as NativeBuildCallerCapabilitiesV1);
 if(validateJsonSchemaSubset(schema,caller).length||resolve(caller.workspaceRoot)!==resolve(root)||caller.selection[0]!=="repo")throw Error("Original selected Repo orchestration required");
 const processPin={path:process.env.SEMIO_BUILD_GRAPH_PATH,digest:process.env.SEMIO_BUILD_GRAPH_DIGEST},check=()=>{checkScriptInvocation(invocation);if(environment.SEMIO_BUILD_GRAPH_PATH!==processPin.path||environment.SEMIO_BUILD_GRAPH_DIGEST!==processPin.digest||process.env.SEMIO_BUILD_GRAPH_PATH!==processPin.path||process.env.SEMIO_BUILD_GRAPH_DIGEST!==processPin.digest)throw Error("Original process orchestration graph binding changed");};check();
 const [{withRepositoryBuildGraphPublicationV1,resolveBuildTargetV1},{parseBuildInvocationV1,resolveBuildInvocationV1},{selectBuildTasksV1}]=await Promise.all([import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🟦️.ts"),import("../g135/🟦️.ts"),import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️selection/🟦️.ts")]);check();
 return withRepositoryBuildGraphPublicationV1(root,phaseControl,async(graph,_digest,actual)=>{
   check();const bound=requireBuildOrchestrationContextV1(graph.projects,context),selection=bound.task,target=graph.projects[selection.project]!.targets[selection.target]!,effective=resolveBuildTargetV1(target,selection.configuration);
   if(JSON.stringify(effective.execution)!==JSON.stringify(execution))throw Error("Immutable orchestration execution changed");
   const parsed=parseBuildInvocationV1(caller.selection.slice(1),{...environment,SEMIO_BUILD_TOOL:caller.tool,SEMIO_BUILD_MODE:caller.buildMode}),resolved=resolveBuildInvocationV1(root,parsed.args,{...environment,SEMIO_BUILD_MODE:caller.buildMode}),request=await selectBuildTasksV1(root,graph,resolved.args,invocation),plan=planner(graph,request),id=[selection.project,selection.target,...(selection.configuration?[selection.configuration]:[])].join(":");
   if(!Object.hasOwn(plan.tasks,id))throw Error("Original orchestration task is unreachable");if(JSON.stringify(plan.tasks[id]!.args)!==JSON.stringify(args))throw Error("Original orchestration task arguments changed");if(JSON.stringify(effective.execution)!==JSON.stringify(execution))throw Error("Immutable orchestration execution changed");check();const capabilities=projectBuildOrchestrationCapabilitiesV1(original,resolve(root),caller.tool,bound,Date.now()),result=await body(buildTaskEnvironmentV1(root,invocation,execution,args,environment,capabilities),actual);check();return result;
 });
}
