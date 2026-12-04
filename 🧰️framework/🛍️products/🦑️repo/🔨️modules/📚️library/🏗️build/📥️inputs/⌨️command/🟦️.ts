import type {BuildGraphV1} from "../../🕸️graph/📋️model/🟦️.ts";
import {checkScriptInvocation,requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {profileMarkV1} from "../../⏱️profile/🟨️.mjs";
import inputSchema from "../../🧮️task-model/📥️declared-inputs/🧬️schema/🔣️.json" with {type:"json"};
import transport from "../../🕸️graph/🔍️projection/📡️worker/🔣️.json" with {type:"json"};

/** 🧭️ Selects the pinned read only when the launcher provides its actual task projection worker. */
export function nativeTaskInputsEnabledV1(environment:Readonly<Record<string,string|undefined>>):boolean{
 return environment[transport.definitions.Worker.const.taskInputsEnvironment]==="1";
}

/** 🎯️ Requires the producer to return the same canonical task selection the Original requested. */
export async function requireTaskInputGraphV1(graph:BuildGraphV1,args:readonly string[]):Promise<void>{
 const {buildInvocationGraphSelectionV1,requireBuildGraphAdmissionV1}=await import("../../🕸️graph/🚪️admission/🟦️.ts");
 requireBuildGraphAdmissionV1(graph,buildInvocationGraphSelectionV1(args));
}

/** 📌️ Resolves the selected pinned read entirely within the existing Graph consumer lease. */
export async function projectPinnedSemioTaskInputsV1(root:string,args:readonly string[],original:ScriptInvocation,control:ResourceLeaseControl):Promise<string>{
 requireIssuedResourceControlInvocationV1(control,original);
 const {withRepositoryBuildGraphPublicationV1}=await import("../../🕸️graph/📌️retained/🟦️.ts");
 return withRepositoryBuildGraphPublicationV1(root,control,async(graph,_digest,reader)=>{
  checkScriptInvocation(original);
  await requireTaskInputGraphV1(graph,args);
  profileMarkV1("inputs.authority","pinned");
  return projectSemioTaskInputsV1(root,graph,args[1]??"",original,reader);
 },async(pin,reader)=>{
  checkScriptInvocation(original);
  const {nativePinnedTaskInputsV1}=await import("../../🕸️graph/🔍️projection/📡️worker/🟦️.ts");
  const {buildInvocationGraphSelectionV1}=await import("../../🕸️graph/🚪️admission/🟦️.ts");
  const selection=buildInvocationGraphSelectionV1(args);
  const document=await nativePinnedTaskInputsV1(root,{...pin,target:args[1]??"",selection},original,reader);
  if(document!==undefined){
   profileMarkV1("inputs.authority","pinned");
   profileMarkV1("inputs.projection","rust");
  }
  return document;
 });
}

/** 📥️ Projects the task declarations from the exact graph the Original's reader admitted. */
export async function projectSemioTaskInputsV1(root:string,graph:BuildGraphV1,target:string,original:ScriptInvocation,control:ResourceLeaseControl):Promise<string>{
 const {nativeTaskInputsV1,nativeDeclaredInputsV1}=await import("../../🕸️graph/🔍️projection/📡️worker/🟦️.ts");
 const document=await nativeTaskInputsV1(root,graph,target,original,control);
 if(document!==undefined){profileMarkV1("inputs.projection","rust");return document;}
 if(!target){const {en,de}=inputSchema.definitions.MissingTask.const;throw Error(en+"\n"+de);}
 const {buildTaskInputsV1,planBuildTasksV1}=await import("../../🧮️task-model/🟦️.ts");
 const plan=planBuildTasksV1(graph,{tasks:[target],excludeDependencies:true}),task=plan.tasks[plan.selected[0]!]!;
 const projected=await nativeDeclaredInputsV1(root,graph,task,original,control);
 control.signal.throwIfAborted();
 profileMarkV1("inputs.projection",projected===undefined?"typescript":"rust");
 return JSON.stringify(projected??buildTaskInputsV1(graph,task),null,2);
}
