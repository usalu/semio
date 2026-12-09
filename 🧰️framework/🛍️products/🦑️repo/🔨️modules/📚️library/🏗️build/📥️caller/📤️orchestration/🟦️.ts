import type { NativeBuildCallerCapabilitiesV1 } from "../📋️contract/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{requireIssuedResourceControlInvocationV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {buildOrchestrationGraphIdentityV1,requireBuildOrchestrationContextV1,projectBuildOrchestrationCapabilitiesV1} from "./🟨️.mjs";
import {declaredCapabilitiesV1} from "../🛰️service/🟦️.ts";
import schema from "../../🧬️schema/📥️caller.json" with { type: "json" };
import { validateJsonSchemaSubset } from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { checkScriptInvocation, readIssuedScriptProcessEnvelopeV1, type ScriptInvocation } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type { BuildExecutionV1, BuildGraphV1 } from "../../🕸️graph/📋️model/🟦️.ts";
import type { selectBuildTasksV1 } from "../../🧭️selection/🟦️.ts";
import { resolve } from "node:path";
import {sameWorkspaceCheckoutV1} from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧊️frozen-origin/🟨️.mjs";
import {buildTaskEnvironmentV1} from "../🎫️task/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

type OrchestrationRosterV1=Readonly<{tasks:Readonly<Record<string,Readonly<{args:readonly string[]}>>>}>;

/** 🗺️ Plans one selected request into the declared neutral task roster; the composition root injects its planner so the caller never imports a build tool. */
export type BuildOrchestrationPlannerV1=(graph:BuildGraphV1,request:Awaited<ReturnType<typeof selectBuildTasksV1>>,control:ResourceLeaseControl)=>OrchestrationRosterV1|Promise<OrchestrationRosterV1>;

/** 🧭️ Keeps actual pinned graph custody while issuing only a reachable neutral task's declared descendants. */
export async function withBuildOrchestrationTaskEnvironmentV1<T>(root:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,execution:BuildExecutionV1,args:readonly string[],environment:NodeJS.ProcessEnv,context:object,planner:BuildOrchestrationPlannerV1,body:(environment:NodeJS.ProcessEnv,actual:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 requireIssuedResourceControlInvocationV1(phaseControl,invocation);const original=readIssuedScriptProcessEnvelopeV1(invocation),caller=declaredCapabilitiesV1(original.capabilities as NativeBuildCallerCapabilitiesV1);
 if(validateJsonSchemaSubset(schema,caller).length||!sameWorkspaceCheckoutV1(caller,root)||caller.selection[0]!=="repo")throw refuseBuildV1("invalid","caller.original-selected-repo-orchestration-required");
 const processPin={path:process.env.SEMIO_BUILD_GRAPH_PATH,digest:process.env.SEMIO_BUILD_GRAPH_DIGEST},check=()=>{checkScriptInvocation(invocation);if(environment.SEMIO_BUILD_GRAPH_PATH!==processPin.path||environment.SEMIO_BUILD_GRAPH_DIGEST!==processPin.digest||process.env.SEMIO_BUILD_GRAPH_PATH!==processPin.path||process.env.SEMIO_BUILD_GRAPH_DIGEST!==processPin.digest)throw refuseBuildV1("failed","caller.original-process-orchestration-graph-binding-changed");};check();
 const [{withRepositoryBuildGraphPublicationV1,resolveBuildTargetV1},{parseBuildInvocationV1,resolveBuildInvocationV1},{selectBuildTasksV1}]=await Promise.all([import("../../🕸️graph/🟦️.ts"),import("../../🧭️invocation/🟦️.ts"),import("../../🧭️selection/🟦️.ts")]);check();
 return withRepositoryBuildGraphPublicationV1(root,phaseControl,async(graph,digest,actual)=>{
   check();const bound=requireBuildOrchestrationContextV1(graph.projects,context),selection=bound.task,target=graph.projects[selection.project]!.targets[selection.target]!,effective=resolveBuildTargetV1(target,selection.configuration);
   if(JSON.stringify(effective.execution)!==JSON.stringify(execution))throw refuseBuildV1("failed","caller.immutable-orchestration-execution-changed");
   const parsed=parseBuildInvocationV1(caller.selection.slice(1),{...environment,SEMIO_BUILD_TOOL:caller.tool,SEMIO_BUILD_MODE:caller.buildMode}),resolved=resolveBuildInvocationV1(root,parsed.args,{...environment,SEMIO_BUILD_MODE:caller.buildMode}),request=await selectBuildTasksV1(root,graph,resolved.args,invocation),plan=await planner(graph,request,actual),id=[selection.project,selection.target,...(selection.configuration?[selection.configuration]:[])].join(":");
   checkResourceLeaseControl(actual);check();
   if(!Object.hasOwn(plan.tasks,id))throw refuseBuildV1("failed","caller.original-orchestration-task-is-unreachable");if(JSON.stringify(plan.tasks[id]!.args)!==JSON.stringify(args))throw refuseBuildV1("failed","caller.original-orchestration-task-arguments-changed");if(JSON.stringify(effective.execution)!==JSON.stringify(execution))throw refuseBuildV1("failed","caller.immutable-orchestration-execution-changed");check();const capabilities=projectBuildOrchestrationCapabilitiesV1(original,resolve(root),caller.tool,bound,Date.now(),buildOrchestrationGraphIdentityV1(graph,processPin.path,digest)),result=await body(buildTaskEnvironmentV1(root,invocation,execution,args,environment,capabilities),actual);check();return result;
 });
}
