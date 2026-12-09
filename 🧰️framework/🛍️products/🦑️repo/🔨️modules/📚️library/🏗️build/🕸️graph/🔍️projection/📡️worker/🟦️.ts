import {checkResourceLeaseControl, type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {advanceScriptInvocation,withIssuedResourceControlV1,requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {refuseBuildV1} from "../../../📖️texts/🟦️.ts";
import {profileMarkV1,profilePhaseV1} from "../../../⏱️profile/🟨️.mjs";
import {taskPlanningViewV1,buildTargetForConfigurationV1,buildTaskLabelV1,type BuildDryRunGraphV1,type BuildTaskInputV1,type BuildTaskPlanV1,type BuildTaskRequestV1,type BuildTaskV1} from "../../../🧮️task-model/🟦️.ts";
import inputSchema from "../../../🧮️task-model/📥️declared-inputs/🧬️schema/🔣️.json" with {type:"json"};
import planSchema from "../../../🧮️task-model/🗓️dry-run/🧬️schema/🔣️.json" with {type:"json"};
import type {BuildGraphV1,BuildTargetV1} from "../../📋️model/🟦️.ts";
import {message,project,projectionExecutableV1,sendProjection,worker} from "../👓️reader/🟦️.ts";
import pinnedInputSchema from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📇️records/🧬️schema/🔣️inputs.json" with {type:"json"};
import {buildBooleanOptionV1} from "../../../🧭️selection/📥️options/🟦️.ts";
import transport from "./🔣️.json" with {type:"json"};
import residentInputs from "../../../📥️inputs/⌨️command/🏡️resident/🧬️schema/🔣️.json" with {type:"json"};
export {projectionExecutableV1,streamNativeBuildGraphV1,nativeBuildGraphAssemblyV1,nativeCatalogueNamesV1,nativeSealedBuildCatalogueV1,nativeBuildProjectDocumentV1,nativeBuildProjectSelectionV1,type CataloguePresentationV1,type SealedCatalogueResultV1} from "../👓️reader/🟦️.ts";

/** 🧩️ Computes compilation-unit layer numbers on the admitted native executable. */
export async function nativeUnitLayersV1(root: string, dependencies: readonly (readonly number[])[], original: ScriptInvocation): Promise<number[] | undefined> {
 if (process.env[worker.unitLayersEnvironment] !== "1") return undefined;
 const answer = await withIssuedResourceControlV1(original, "units:plan", 0, control => project(root, {version:1, operation:"unit-layers", dependencies}, original, control));
 if (answer === undefined) return undefined;
 const layers = answer.layers;
 if (!Array.isArray(layers) || layers.length !== dependencies.length || layers.some(n => !Number.isSafeInteger(n) || n < 0 || n >= layers.length)) throw Error(message);
 return layers;
}

/** 📥️ Projects the task only from the graph already admitted by the original build invocation. */
export async function nativeDeclaredInputsV1(root: string, graph: BuildGraphV1, task: Pick<BuildTaskV1,"project"|"definition">, original: ScriptInvocation, control: ResourceLeaseControl): Promise<BuildTaskInputV1[] | undefined> {
 if (process.env[worker.environment] !== "1") return undefined;
 const projects = Object.fromEntries(Object.entries(graph.projects).map(([name,{root,namedInputs}])=>[name,{root,namedInputs}]));
 const answer = await project(root, {version:1,operation:"declared-inputs",project:task.project,graph:{version:1,projects,dependencies:graph.dependencies,namedInputs:graph.namedInputs},inputs:task.definition.inputs}, original, control);
 if (answer === undefined) return undefined;
 if (typeof answer.reason === "string") throw Error(answer.reason);
 if (validateJsonSchemaSubset(inputSchema,answer.inputs).length) throw Error(message);
 return (answer.inputs as BuildTaskInputV1[]).map(row => {
  const {kind} = row;
  switch (kind) {
   case "file": return {kind,exclude:row.exclude,pattern:row.pattern};
   case "environment": return {kind,name:row.name};
   case "runtime": return {kind,command:row.command};
   case "external": return {kind,names:row.names};
   case "dependency-outputs": return {kind};
   case "unsupported": return {kind,description:row.description};
  }
 });
}

/** 🗜️ Keeps only target fields that can affect the dry-run plan or its validation. */
function dryRunTarget(target:BuildTargetV1,includeInputs:boolean) {
 const {configurations,continuous,defaultConfiguration,dependsOn,execution,inputs,metadata}=target;
 const semio=(metadata as {semio?:{arguments?:unknown;buildMode?:{fixed?:unknown}}}|undefined|null)?.semio;
 return {configurations,continuous,defaultConfiguration,dependsOn,
  execution:execution&&Object.fromEntries(["program","command","commands"].filter(key=>Object.hasOwn(execution,key)).map(key=>[key,null])),
  inputs:includeInputs?inputs:undefined,
  metadata:semio===undefined?undefined:{semio:{arguments:semio?.arguments,buildMode:{fixed:semio?.buildMode?.fixed}}},
 };
}

/** 🎯️ Selects affected projects from the same admitted graph used for task execution. */
export async function nativeAffectedProjectsV1(root:string,graph:BuildGraphV1,files:readonly string[],original:ScriptInvocation,control:ResourceLeaseControl):Promise<readonly string[]|undefined>{
 if(process.env[worker.environment]!=="1"||"lean" in graph&&graph.lean===true)return undefined;
 requireIssuedResourceControlInvocationV1(control,original);
 checkResourceLeaseControl(control);
 if(!files.length)return [];
 const selection=files.includes("nx.json"),projects=Object.entries(graph.projects).map(([name,{root,targets,namedInputs}])=>{
  checkResourceLeaseControl(control);
  return {name,root,namedInputs:selection?undefined:namedInputs,targets:selection?{}:Object.fromEntries(Object.entries(targets).flatMap(([target,{inputs}])=>inputs===undefined?[]:[[target,{inputs}]]))};
 });
 const dependencies=selection?[]:graph.dependencies.map(({source,target})=>({source,target}));
 const answer=await profilePhaseV1("graph.native-affected-projects",()=>project(root,{
  version:1,operation:"affected-projects",files,graph:{version:graph.version,projects,dependencies,namedInputs:selection?undefined:graph.namedInputs},
 },original,control));
 if(answer===undefined)return undefined;
 if(validateJsonSchemaSubset(transport.definitions.AffectedProjectsResult,answer,transport).length)throw Error(message);
 const names=answer.projects as string[];
 if(names.some((name,index)=>!Object.hasOwn(graph.projects,name)||(index>0&&names[index-1]!>=name)))throw Error(message);
 return names;
}

function taskPlanningGraph(graph:BuildGraphV1,control:ResourceLeaseControl,includeInputs:boolean|((project:string,target:string)=>boolean)) {
 const projects=Object.fromEntries(Object.entries(graph.projects).map(([name,{root,tags,targets,namedInputs}])=>{
  checkResourceLeaseControl(control);
  return [name,{root,tags,namedInputs:includeInputs?namedInputs:undefined,targets:Object.fromEntries(Object.entries(targets).map(([targetName,target])=>[targetName,
   dryRunTarget(target,typeof includeInputs==="function"?includeInputs(name,targetName):includeInputs)]))}];
 }));
 const projectOrder=Object.keys(projects),targetOrder=[...new Set(Object.values(projects).flatMap(({targets})=>Object.keys(targets)))];
 const dependencies=graph.dependencies.map(({source,target})=>({source,target}));
 return {graph:{version:graph.version,projects,dependencies,namedInputs:includeInputs?graph.namedInputs:undefined},projectOrder,targetOrder};
}

/** 📋️ Selects and renders an input query while the original invocation holds the authoritative graph. */
export async function nativeTaskInputsV1(root:string,graph:BuildGraphV1,target:string,original:ScriptInvocation,control:ResourceLeaseControl):Promise<string|undefined>{
 if(process.env[worker.taskInputsEnvironment]!=="1"||"lean" in graph&&graph.lean===true)return undefined;
 requireIssuedResourceControlInvocationV1(control,original);
 checkResourceLeaseControl(control);
 const [projectName,targetName]=target.split(":",2);
 const source=taskPlanningGraph(graph,control,(project,target)=>project===projectName&&target===targetName);
 const answer=await profilePhaseV1("graph.native-task-inputs",()=>project(root,{
  version:1,operation:"task-inputs",graph:source.graph,request:{target,projectOrder:source.projectOrder,targetOrder:source.targetOrder},
 },original,control));
 return taskInputsResultV1(answer);
}

/** 📌️ Passes the exact Original snapshot to the verified native reader without rebuilding its graph in TypeScript. */
export async function nativePinnedTaskInputsV1(root:string,request:Readonly<{store:string;digest:string;target:string;selection:unknown}>,original:ScriptInvocation,control:ResourceLeaseControl):Promise<string|undefined>{
 const policy=pinnedInputSchema.definitions.Transport.const;
 if(process.env[policy.environment]!=="1")return undefined;
 requireIssuedResourceControlInvocationV1(control,original);
 checkResourceLeaseControl(control);
 const executable=await projectionExecutableV1(root);
 if(executable===undefined)return undefined;
 const body={version:1,workspace:root,...request};
 if(validateJsonSchemaSubset(pinnedInputSchema,body).length)return undefined;
 const input=Buffer.from(JSON.stringify(body));
 if(input.length>policy.maximumRequestBytes)return undefined;
 const answer=await profilePhaseV1("graph.native-task-inputs",()=>sendProjection(root,executable,policy.argument,input,original,control));
 if(answer!==undefined)profileMarkV1("inputs.pinned-records.served");
 return taskInputsResultV1(answer);
}

/** 🛰️ Projects the exact authenticated resident slice while the Original owns the reader. */
export async function nativeResidentTaskInputsV1(root:string,source:string,reference:Readonly<{hash:string;size:number}>,target:string,original:ScriptInvocation,control:ResourceLeaseControl):Promise<string|undefined>{
 const policy=residentInputs.definitions.Worker.const;
 if(process.env[policy.environment]!=="1"||reference.size>worker.maximumBytes)return undefined;
 requireIssuedResourceControlInvocationV1(control,original);
 checkResourceLeaseControl(control);
 const executable=await projectionExecutableV1(root);
 if(executable===undefined)return undefined;
 const header=JSON.stringify({version:1,operation:policy.operation,target,hash:reference.hash,size:reference.size});
 const input=Buffer.from(header.slice(0,-1)+',"slice":'+source+"}");
 const answer=await profilePhaseV1("graph.native-resident-inputs",()=>sendProjection(root,executable,worker.argument,input,original,control));
 if(answer===undefined)return undefined;
 return taskInputsResultV1(answer);
}

function taskInputsResultV1(answer:Record<string,unknown>|undefined):string|undefined{
 if(answer===undefined)return undefined;
 if(validateJsonSchemaSubset(transport.definitions.TaskInputsResult,answer,transport).length)throw Error(message);
 if(typeof answer.reason==="string"){
  profileMarkV1("inputs.native-task.refused");
  throw Error(answer.reason);
 }
 if(typeof answer.document!=="string"||validateJsonSchemaSubset(inputSchema,JSON.parse(answer.document)).length)throw Error(message);
 profileMarkV1("inputs.native-task.served");
 return answer.document;
}

/** 🏗️ Plans an already parsed request for the admitted graph and attaches its original target definitions. */
export async function nativeTaskPlanV1(root:string,graph:BuildGraphV1,request:BuildTaskRequestV1,original:ScriptInvocation,control:ResourceLeaseControl):Promise<BuildTaskPlanV1|undefined>{
 if(process.env[worker.environment]!=="1"||"lean" in graph&&graph.lean===true)return undefined;
 requireIssuedResourceControlInvocationV1(control,original);
 checkResourceLeaseControl(control);
 graph=taskPlanningViewV1(graph,request);
 const source=taskPlanningGraph(graph,control,false);
 const {tasks,args=[],authority,configuration,excludeDependencies=false}=request;
 const answer=await profilePhaseV1("graph.native-task-plan",()=>project(root,{version:1,operation:"task-plan",graph:source.graph,
  request:{tasks,args,authority,configuration,excludeDependencies,projectOrder:source.projectOrder,targetOrder:source.targetOrder}},original,control));
 if(answer===undefined)return undefined;
 if(validateJsonSchemaSubset(transport.definitions.TaskPlanResult,answer,transport).length)throw Error(message);
 return attachTaskDefinitions(graph,answer.plan as TaskPlanWireV1,args,control);
}

type TaskPlanWireV1={selected:string[];tasks:{id:string;project:string;target:string;configuration?:string;dependencies:string[];arguments:boolean}[]};
function attachTaskDefinitions(graph:BuildGraphV1,plan:TaskPlanWireV1,args:readonly string[],control:ResourceLeaseControl,empty=false):BuildTaskPlanV1 {
 const byId:Record<string,BuildTaskV1>=Object.create(null);
 for(const row of plan.tasks){
  checkResourceLeaseControl(control);
  const owner=Object.hasOwn(graph.projects,row.project)?graph.projects[row.project]:undefined,base=owner&&Object.hasOwn(owner.targets,row.target)?owner.targets[row.target]:undefined;
  if(!owner||!base||row.id!==`${row.project}:${row.target}${row.configuration?":"+row.configuration:""}`||Object.hasOwn(byId,row.id)
    ||row.dependencies.some((id,index)=>!Object.hasOwn(byId,id)||index>0&&row.dependencies[index-1]!>=id))throw Error(message);
  const {id,project,target,configuration,dependencies}=row;
  byId[id]={id,project,target,...(configuration?{configuration}:{}),label:buildTaskLabelV1(id),dependencies,args:row.arguments?[...args]:[],definition:buildTargetForConfigurationV1(base,configuration),root:owner.root};
 }
 if((!plan.selected.length&&(!empty||plan.tasks.length))||new Set(plan.selected).size!==plan.selected.length||plan.selected.some(id=>!Object.hasOwn(byId,id)))throw Error(message);
 return {version:1,tasks:byId,selected:plan.selected};
}

export type NativeExecutionRequestV1=Readonly<{
 selection:({operation:"run";task:string}|{operation:"run-many";projects:string[];exclude:string[];targets:string[]}|{operation:"run-argv"|"run-many-argv";argv:readonly string[]}|{operation:"affected-argv";argv:readonly string[];observedFiles?:readonly string[]}|{operation:"affected";files:readonly string[];all:boolean;exclude:string[];targets:string[]})&{mode?:string};
 configuration?:string;args:string[];authority?:BuildTaskRequestV1["authority"];excludeDependencies:boolean;
}>;

/** 🧮️ Enables literal task arguments only for the frontend that registered the respective worker. */
export function nativeTaskArgumentsEnabledV1(operation:"run"|"run-many"|"affected"):boolean{
 return process.env[operation==="run"?worker.runArgvEnvironment:operation==="affected"?worker.affectedArgvEnvironment:worker.runManyArgvEnvironment]==="1";
}

/** 🔍️ Projects only revision operands and untracked-file intent for the Original's Git capture. */
export async function nativeAffectedGitQueryV1(root:string,argv:readonly string[],original:ScriptInvocation,control:ResourceLeaseControl):Promise<{revisions:string[];untracked:boolean}|undefined>{
 if(process.env[worker.affectedGitQueryEnvironment]!=="1")return undefined;
 const answer=await project(root,{version:1,operation:"affected-git-query",argv},original,control);
 if(answer===undefined)return undefined;
 if(validateJsonSchemaSubset(transport.definitions.AffectedGitQueryResult,answer,transport).length)throw Error(message);
 profileMarkV1("affected.native-git-query.served");
 return answer.query as {revisions:string[];untracked:boolean};
}

function needsAffectedInputs(selection?:{operation?:string;all?:boolean;argv?:readonly string[]}):boolean {
 return selection?.operation==="affected-argv"?buildBooleanOptionV1(selection.argv!,"all")!==true:selection?.operation==="affected"&&selection.all!==true;
}

/** 🧭️ Selects and plans real executable tasks in one bounded operation on the Original's graph. */
export async function nativeExecutionPlanV1(root:string,graph:BuildGraphV1,request:()=>Promise<NativeExecutionRequestV1>,original:ScriptInvocation,control:ResourceLeaseControl):Promise<Readonly<{requested:string[];plan:BuildTaskPlanV1;args:string[]}>|undefined>{
 if(process.env[worker.taskExecutionEnvironment]!=="1"||"lean" in graph&&graph.lean===true)return undefined;
 requireIssuedResourceControlInvocationV1(control,original);
 checkResourceLeaseControl(control);
 const document=await request(),{selection,args}=document;
 const source=taskPlanningGraph(graph,control,needsAffectedInputs(selection));
 const answer=await profilePhaseV1("graph.native-execution-plan",()=>project(root,{
  version:1,operation:"task-execution-plan",graph:source.graph,request:{...document,projectOrder:source.projectOrder,targetOrder:source.targetOrder},
 },original,control));
 if(answer===undefined)return undefined;
 if(validateJsonSchemaSubset(transport.definitions.ExecutionPlanResult,answer,transport).length)throw Error(message);
 const {requested,plan,forwarded}=answer.execution as {requested:string[];plan:TaskPlanWireV1;forwarded?:string[]};
 if((requested.length===0)!==(plan.selected.length===0)||new Set(requested).size!==requested.length)throw Error(message);
 const raw=selection.operation==="run-argv"||selection.operation==="run-many-argv"||selection.operation==="affected-argv";
 if(raw!==Array.isArray(forwarded))throw Error(message);
 if(raw){
  const boundary=selection.argv.indexOf("--"),expected=boundary<0?[]:selection.argv.slice(boundary+1);
  if(expected.length!==forwarded!.length||expected.some((value,index)=>value!==forwarded![index]))throw Error(message);
  profileMarkV1(selection.operation.slice(0,-5)+".native-argv.served");
 }
 const literal=forwarded??args;
 const result=attachTaskDefinitions(graph,plan,literal,control,selection.operation==="affected"||selection.operation==="affected-argv");
 profileMarkV1("graph.native-execution-plan.served",raw?selection.operation.slice(0,-5):selection.operation);
 return {requested,plan:result,args:literal};
}

/** 🎯️ Selects run-many task identities from the Original's admitted project graph. */
export async function nativeRunManySelectionV1(root:string,graph:BuildGraphV1,request:{selection:{operation:"run-many";projects:string[];exclude:string[];targets:string[];mode?:string};configuration?:string},original:ScriptInvocation,control:ResourceLeaseControl):Promise<string[]|undefined>{
 if(process.env[worker.taskSelectionEnvironment]!=="1"||"lean" in graph&&graph.lean===true)return undefined;
 requireIssuedResourceControlInvocationV1(control,original);
 checkResourceLeaseControl(control);
 const mode=request.selection.mode;
 const projects=Object.fromEntries(Object.entries(graph.projects).map(([name,{root,tags,targets}])=>{
  checkResourceLeaseControl(control);
  return [name,{root,tags,targets:Object.fromEntries(Object.entries(targets).map(([target,{configurations}])=>{
   checkResourceLeaseControl(control);
   return [target,mode&&configurations?.[mode]?{configurations:{[mode]:true}}:{}];
  }))}];
 }));
 const answer=await profilePhaseV1("graph.native-run-many-selection",()=>project(root,{version:1,operation:"task-selection",graph:{version:graph.version,projects},request},original,control));
 if(answer===undefined)return undefined;
 if(validateJsonSchemaSubset(transport.definitions.TaskSelectionResult,answer,transport).length)throw Error(message);
 await advanceScriptInvocation(original,"build:semio:native-run-many-selection","running");
 checkResourceLeaseControl(control);
 profileMarkV1("graph.native-run-many-selection.served");
 return answer.tasks as string[];
}

/** 🧭️ Selects and plans targets against the graph held by the original build invocation. */
export async function nativeDryRunV1(root: string, graph: BuildGraphV1, request: object | (()=>Promise<object>), original: ScriptInvocation, control: ResourceLeaseControl): Promise<Readonly<{tasks:BuildDryRunGraphV1;selected:readonly string[]}> | Error | undefined> {
 if (process.env[worker.environment] !== "1" || "lean" in graph && graph.lean === true) return undefined;
 requireIssuedResourceControlInvocationV1(control, original);
 checkResourceLeaseControl(control);
 const document=typeof request==="function"?await request():request;
 const selection=(document as {selection?:{operation?:string;all?:boolean;argv?:readonly string[]}}).selection,includeInputs=needsAffectedInputs(selection);
 const source=taskPlanningGraph(graph,control,includeInputs);
 const answer = await project(root, {version:1,operation:"dry-run",graph:source.graph,request:{...document,projectOrder:source.projectOrder,targetOrder:source.targetOrder}}, original, control);
 if (answer === undefined) return undefined;
 if (Object.hasOwn(answer,"refusal")) {
  if (validateJsonSchemaSubset(transport.definitions.DryRunRefusalResult,answer,transport).length) throw Error(message);
  const refusal=answer.refusal as Readonly<{kind:"dependency-cycle";tasks:string[]}|{kind:"task.arguments-policy"|"task.arguments-refused";task:string}>;
  if(refusal.kind==="dependency-cycle")return refuseBuildV1("failed","graph.build-task-dependency-cycle",{tasks:refusal.tasks.join(" -> ")});
  return refuseBuildV1("invalid",refusal.kind,{task:refusal.task});
 }
 if (validateJsonSchemaSubset(planSchema,answer.plan).length) throw Error(message);
 if(selection?.operation==="run-argv"||selection?.operation==="run-many-argv"||selection?.operation==="affected-argv")profileMarkV1(selection.operation.slice(0,-5)+".native-argv.served");
 return answer.plan as Readonly<{tasks:BuildDryRunGraphV1;selected:readonly string[]}>;
}
