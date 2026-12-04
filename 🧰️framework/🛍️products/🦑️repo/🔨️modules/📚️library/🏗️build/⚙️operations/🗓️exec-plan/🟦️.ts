import {checkResourceLeaseControl, type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import type {BuildGraphV1} from "../../🕸️graph/📋️model/🟦️.ts";
import {message,project,worker} from "../../🕸️graph/🔍️projection/👓️reader/🟦️.ts";
import {profileMarkV1} from "../../⏱️profile/🟨️.mjs";
import operationSchema from "../🧬️schema/🔣️.json" with {type:"json"};
import transport from "../../🕸️graph/🔍️projection/📡️worker/🔣️.json" with {type:"json"};
import {buildExecPlanV1,type BuildDryRunPlanV1} from "../🟦️.ts";
import {buildOptionV1,selectBuildProjectsV1} from "../../🧭️selection/🟦️.ts";
import {readExecRequestV1} from "../../🧭️selection/🏃️run-many/🟦️.ts";

function execOwners(graph:BuildGraphV1,control:ResourceLeaseControl){
 return Object.fromEntries(Object.entries(graph.projects).map(([name,project])=>{
  checkResourceLeaseControl(control);
  return [name,{root:project.root,tags:project.tags??[]}];
 }));
}

/** 🪪️ Checks the Original's exact exec arguments while its project graph is held. */
export async function nativeProjectExecArgumentsV1(root:string,graph:BuildGraphV1,args:readonly string[],dryRun:boolean,original:ScriptInvocation,control:ResourceLeaseControl):Promise<Readonly<{plan:BuildDryRunPlanV1;forwarded:string[]}>|undefined>{
 if(process.env[worker.execArgvEnvironment]!=="1")return undefined;
 requireIssuedResourceControlInvocationV1(control,original);
 checkResourceLeaseControl(control);
 const answer=await project(root,{version:1,operation:"exec-argv",owners:execOwners(graph,control),argv:args.slice(1),dryRun},original,control);
 if(answer===undefined)return undefined;
 if(validateJsonSchemaSubset(transport.definitions.ExecArgumentsResult,answer,transport).length)throw Error(message);
 const {plan,forwarded}=answer.execution as {plan:BuildDryRunPlanV1;forwarded:string[]};
 const boundary=args.indexOf("--"),expected=boundary<0?[]:args.slice(boundary+1);
 if(validateJsonSchemaSubset(operationSchema.definitions.DryRunPlan,plan,operationSchema).length||!Array.isArray(forwarded)||forwarded.length!==expected.length||expected.some((value,index)=>value!==forwarded[index]))throw Error(message);
 profileMarkV1("graph.native-exec-argv",dryRun?"plan":"execute");
 return {plan,forwarded};
}

/** 🗺️ Plans ephemeral exec targets using only the admitted project names, roots and tags. */
async function projectExecPlanV1(root:string,graph:BuildGraphV1,args:readonly string[],original:ScriptInvocation,control:ResourceLeaseControl):Promise<BuildDryRunPlanV1>{
 requireIssuedResourceControlInvocationV1(control,original);
 checkResourceLeaseControl(control);
 const native=await nativeProjectExecArgumentsV1(root,graph,args,true,original,control);
 if(native){profileMarkV1("graph.native-exec-plan");return native.plan;}
 const {projects,exclude}=readExecRequestV1(args);
 if(process.env[worker.execPlanEnvironment]==="1"){
  const owners=execOwners(graph,control);
  const answer=await project(root,{version:1,operation:"exec-plan",owners,projects,exclude},original,control);
  if(answer!==undefined){
   if(validateJsonSchemaSubset(operationSchema.definitions.DryRunPlan,answer.plan,operationSchema).length)throw Error(message);
   profileMarkV1("graph.native-exec-plan");
   return answer.plan as BuildDryRunPlanV1;
  }
 }
 return buildExecPlanV1(selectBuildProjectsV1(graph,projects,exclude));
}

/** 📄️ Emits the backend-neutral exec plan or publishes its requested repository report. */
export async function publishExecPlanV1(root:string,graph:BuildGraphV1,args:readonly string[],original:ScriptInvocation,control:ResourceLeaseControl):Promise<void>{
 const plan=await projectExecPlanV1(root,graph,args,original,control);
 const output=buildOptionV1(args,"graph");
 if(output&&output!=="stdout"&&output!=="true"){
  const {withRepositoryBuildReportV1}=await import("../../📊️reporting/🟦️.ts");
  await withRepositoryBuildReportV1(root,output,plan,original,async artifact=>{console.log(artifact.path);},control);
 }else console.log(JSON.stringify(plan,null,2));
}
