import {isAbsolute} from "node:path";
import {captureOwnedCommandResultV1,finishOwnedCommandChannelInputV1,readOwnedCommandChannelLineV1,readOwnedCommandChannelTerminalV1,streamOwnedCommandChannelV1,withOwnedCommandChannelV1,writeOwnedCommandChannelV1,type OwnedCommandOutputSinkV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {checkResourceLeaseControl, type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {advanceScriptInvocation,withIssuedResourceControlV1,withRequestedIssuedResourceControlV1,requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {refuseBuildV1} from "../../../📖️texts/🟦️.ts";
import {profileMarkV1,profilePhaseV1} from "../../../⏱️profile/🟨️.mjs";
import {buildTargetForConfigurationV1,buildTaskLabelV1,type BuildDryRunGraphV1,type BuildTaskInputV1,type BuildTaskPlanV1,type BuildTaskRequestV1,type BuildTaskV1} from "../../../🧮️task-model/🟦️.ts";
import type {BuildGraphV1, BuildProjectV1, BuildTargetV1} from "../../📋️model/🟦️.ts";
import inputSchema from "../../../🧮️task-model/📥️declared-inputs/🧬️schema/🔣️.json" with {type:"json"};
import planSchema from "../../../🧮️task-model/🗓️dry-run/🧬️schema/🔣️.json" with {type:"json"};
import transport from "./🔣️.json" with {type:"json"};

import assemblyTransport from "../🧩️assembly/🔣️.json" with {type:"json"};
import type {GenerationAssemblyV1} from "../../🕰️generations/🔌️load/🟨️.mjs";

const worker = transport.definitions.Worker.const;
const message = "Invalid native build graph projection / Ungültige native Build-Graph-Projektion";

/** 🔒️ Resolves the exact graph worker bound by the native launcher. */
export async function projectionExecutableV1(root:string):Promise<string|undefined>{
 if(process.env[worker.environment]!=="1")return undefined;
 const configured=process.env.SEMIO_TOOL_REPO;
 if(!configured||!isAbsolute(configured))return undefined;
 const {registeredToolExecutableV1}=await import("../../../../../../../../🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts");
 try{const executable=registeredToolExecutableV1("repo",root);return executable===configured?executable:undefined;}
 catch(error){if((error as {code?:string}).code==="tool-missing")return undefined;throw error;}
}

async function project(root: string, request: object, original: ScriptInvocation, control: ResourceLeaseControl): Promise<Record<string, unknown> | undefined> {
 const executable=await projectionExecutableV1(root);
 if(executable===undefined)return undefined;
 return sendProjection(root,executable,worker.argument,Buffer.from(JSON.stringify(request)),original,control);
}

async function sendProjection(root:string,executable:string,argument:string,source:Buffer,original:ScriptInvocation,control:ResourceLeaseControl):Promise<Record<string,unknown>|undefined>{
 requireIssuedResourceControlInvocationV1(control, original);
 checkResourceLeaseControl(control);
 if (source.length > worker.maximumBytes) return undefined;
 const result = await captureOwnedCommandResultV1(executable,[argument],root,{
  control, input:{version:1,base64:source.toString("base64")},
  env:{}, output:{maximumBytes:worker.maximumBytes+1,maximumLines:1},
 });
 checkResourceLeaseControl(control);
 requireIssuedResourceControlInvocationV1(control, original);
 if (result.status === worker.unavailable && result.signal === null) return undefined;
 if (result.status !== 0 || result.signal !== null || result.stderr !== "") throw Error(message);
 const answer = JSON.parse(result.stdout);
 if (!answer || answer.version !== 1 || Object.keys(answer).length !== 2) throw Error(message);
 return answer;
}

/** 🌊️ Streams one admitted graph query document through the native renderer and original sink. */
export async function streamNativeBuildGraphV1(root:string,graph:BuildGraphV1|BuildProjectV1,original:ScriptInvocation,control:ResourceLeaseControl,output:OwnedCommandOutputSinkV1):Promise<boolean>{
 const executable=await projectionExecutableV1(root);
 if(executable===undefined)return false;
 requireIssuedResourceControlInvocationV1(control,original);
 const policy=transport.definitions.Stream.const,{writeJsonStreamV1}=await import("../../🕰️generations/🌊️json-stream/🟨️.mjs");
 await profilePhaseV1("graph.native-stream",()=>withRequestedIssuedResourceControlV1(control,policy.maximumMilliseconds,async reader=>{
  const result=await withOwnedCommandChannelV1(executable,[policy.argument],root,{control:reader,env:{},output:{maximumBytes:4096,maximumLines:4}},async channel=>{
   if(await readOwnedCommandChannelLineV1(channel)!==policy.ready)throw Error(message);
   await streamOwnedCommandChannelV1(channel,{stdout:output,stderr:{write(_text,complete){complete(Error(message));}},streamInput:true});
   await writeJsonStreamV1(graph,async text=>{
    const bytes=Buffer.from(text);
    for(let offset=0;offset<bytes.length;offset+=policy.chunkBytes){
     checkResourceLeaseControl(reader);
     await writeOwnedCommandChannelV1(channel,{version:1,base64:bytes.subarray(offset,offset+policy.chunkBytes).toString("base64")});
    }
   },{indent:0,chunkCharacters:policy.chunkBytes,signal:reader.signal});
   await finishOwnedCommandChannelInputV1(channel);
   const terminal=await readOwnedCommandChannelTerminalV1(channel);
   if(terminal.status!==0||terminal.signal!==null)throw Error(message);
  });
  if(result.capture.status!==0||result.capture.signal!==null)throw Error(message);
 }));
 checkResourceLeaseControl(control);
 requireIssuedResourceControlInvocationV1(control,original);
 profileMarkV1("graph.native-stream.served");
 return true;
}

/** 🧩️ Sends bounded records from a live shared reader for Rust to reconstruct one graph. */
export async function nativeBuildGraphAssemblyV1(root:string,original:ScriptInvocation,output:OwnedCommandOutputSinkV1,describe:(rows:NonNullable<BuildGraphV1["unavailable"]>)=>Promise<unknown>){
 const executable=await projectionExecutableV1(root);
 if(executable===undefined)return undefined;
 const policy=assemblyTransport.definitions.Policy.const,{writeJsonStreamV1}=await import("../../🕰️generations/🌊️json-stream/🟨️.mjs");
 return async (source:GenerationAssemblyV1,actual:unknown):Promise<boolean>=>{
  const control=actual as ResourceLeaseControl,oversize=Error("Native whole graph assembly exceeds its finite stream allocation");
  requireIssuedResourceControlInvocationV1(control,original);
  try{
   return await profilePhaseV1("graph.native-assembly",()=>withRequestedIssuedResourceControlV1(control,policy.maximumMilliseconds,async reader=>{
    const result=await withOwnedCommandChannelV1(executable,[policy.argument],root,{control:reader,env:{},output:{maximumBytes:4096,maximumLines:4}},async channel=>{
     const ready=await readOwnedCommandChannelLineV1(channel);
     if(ready===undefined)return false;
     if(ready!==policy.ready)throw Error(message);
     await streamOwnedCommandChannelV1(channel,{stdout:output,stderr:{write(_text,complete){complete(Error(message));}},streamInput:true});
     let streamBytes=0;
     const record=async (value:object)=>{
      let lineBytes=0;
      const send=async (text:string)=>{
       const bytes=Buffer.from(text);
       lineBytes+=bytes.length;streamBytes+=bytes.length;
       if(lineBytes>policy.maximumLineBytes||streamBytes>policy.maximumStreamBytes)throw oversize;
       for(let at=0;at<bytes.length;at+=policy.chunkBytes){
        checkResourceLeaseControl(reader);
        await writeOwnedCommandChannelV1(channel,{version:1,base64:bytes.subarray(at,at+policy.chunkBytes).toString("base64")});
       }
      };
      await writeJsonStreamV1(value,send,{indent:0,chunkCharacters:policy.chunkBytes,signal:reader.signal});
      await send("\n");
     };
     await record({kind:"begin",registry:source.registry,...source.witness});
     const tail=await source.read(async projects=>{
      for(const [name,project] of Object.entries(projects)){
       const owner=Object.hasOwn(source.owners,name)?source.owners[name]:undefined;
       if(owner?.kind!=="project")throw Error(message);
       await record({kind:"member",name,fragment:owner.fragment,project});
      }
     });
     const unavailable=tail.unavailable;
     await record({kind:"end",dependencies:tail.dependencies,namedInputs:source.namedInputs,externalNodes:tail.externalNodes,unavailable});
     await describe(unavailable);
     await finishOwnedCommandChannelInputV1(channel);
     const terminal=await readOwnedCommandChannelTerminalV1(channel);
     if(terminal.status===worker.unavailable&&terminal.signal===null)return false;
     if(terminal.status!==0||terminal.signal!==null)throw Error(message);
     return true;
    });
    checkResourceLeaseControl(control);
    requireIssuedResourceControlInvocationV1(control,original);
    if(!result.value)return false;
    if(result.capture.status!==0||result.capture.signal!==null)throw Error(message);
    profileMarkV1("graph.native-assembly.served");
    return true;
   }));
  }catch(error){if(error===oversize)return false;throw error;}
 };
}

/** 📇️ Projects catalogue names from the graph held by the original admitted invocation. */
export async function nativeCatalogueNamesV1(root:string,subject:"projects"|"targets",projects:readonly {name:string;targets:readonly string[]}[],original:ScriptInvocation,control:ResourceLeaseControl):Promise<string[]|undefined>{
 if(process.env[worker.environment]!=="1")return undefined;
 const rows=subject==="projects"?[projects.map(row=>row.name)]:projects.map(row=>row.targets);
 const answer=await profilePhaseV1("graph.native-catalogue",()=>project(root,{version:1,operation:"catalogue",subject,rows},original,control));
 if(answer===undefined)return undefined;
 if(!Array.isArray(answer.names)||answer.names.some(name=>typeof name!=="string"))throw Error(message);
 profileMarkV1("graph.native-catalogue.served");
 return answer.names as string[];
}

export type CataloguePresentationV1="json"|"text";
export type SealedCatalogueResultV1=Readonly<{unavailable:NonNullable<BuildGraphV1["unavailable"]>} & ({names:string[];document?:never}|{document:string;names?:never})>;

/** 📜️ Projects or renders the authenticated manifest supplied by the live graph reader. */
export async function nativeSealedBuildCatalogueV1(root:string,subject:"projects"|"targets",sealed:Readonly<{document:string;sha256:string;identity:string;generation:number}>,original:ScriptInvocation,control:ResourceLeaseControl,presentation?:CataloguePresentationV1):Promise<SealedCatalogueResultV1|undefined>{
 const policy=transport.definitions.SealedCatalogue.const;
 if(process.env[policy.environment]!=="1")return undefined;
 const executable=await projectionExecutableV1(root);
 if(executable===undefined)return undefined;
 const render=process.env[policy.presentationEnvironment]==="1"?presentation:undefined;
 const {document,...witness}=sealed,header=JSON.stringify({version:1,subject,...witness,...render?{presentation:render}:{}});
 const headerBytes=Buffer.byteLength(header);
 if(headerBytes>policy.maximumHeaderBytes||headerBytes+1+Buffer.byteLength(document)>worker.maximumBytes)return undefined;
 const answer=await profilePhaseV1("graph.native-sealed-catalogue",()=>sendProjection(root,executable,policy.argument,Buffer.from(header+"\n"+document),original,control));
 if(answer===undefined)return undefined;
 const catalogue=answer.catalogue as SealedCatalogueResultV1;
 if(validateJsonSchemaSubset(transport.definitions.SealedCatalogueResult,catalogue,transport).length||Boolean(render)!==("document" in catalogue))throw Error(message);
 profileMarkV1("graph.native-sealed-catalogue.served");
 if(render)profileMarkV1("graph.native-catalogue-rendered");
 return catalogue;
}

/** 📝️ Renders the single project already admitted by the original generation reader. */
export async function nativeBuildProjectDocumentV1(root:string,record:unknown,original:ScriptInvocation,control:ResourceLeaseControl):Promise<string|undefined>{
 if(process.env[worker.environment]!=="1")return undefined;
 const answer=await profilePhaseV1("graph.native-project",()=>project(root,{version:1,operation:"single-project",project:record},original,control));
 if(answer===undefined)return undefined;
 if(typeof answer.document!=="string")throw Error(message);
 profileMarkV1("graph.native-project.served");
 return answer.document;
}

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
 const source=taskPlanningGraph(graph,control,false);
 const {tasks,args=[],authority,configuration,excludeDependencies=false}=request;
 const answer=await profilePhaseV1("graph.native-task-plan",()=>project(root,{version:1,operation:"task-plan",graph:source.graph,
  request:{tasks,args,authority,configuration,excludeDependencies,projectOrder:source.projectOrder,targetOrder:source.targetOrder}},original,control));
 if(answer===undefined)return undefined;
 if(validateJsonSchemaSubset(transport.definitions.TaskPlanResult,answer,transport).length)throw Error(message);
 const plan=answer.plan as {selected:string[];tasks:{id:string;project:string;target:string;configuration?:string;dependencies:string[];arguments:boolean}[]};
 const byId:Record<string,BuildTaskV1>=Object.create(null);
 for(const row of plan.tasks){
  checkResourceLeaseControl(control);
  const owner=Object.hasOwn(graph.projects,row.project)?graph.projects[row.project]:undefined,base=owner&&Object.hasOwn(owner.targets,row.target)?owner.targets[row.target]:undefined;
  if(!owner||!base||row.id!==`${row.project}:${row.target}${row.configuration?":"+row.configuration:""}`||Object.hasOwn(byId,row.id)
    ||row.dependencies.some((id,index)=>!Object.hasOwn(byId,id)||index>0&&row.dependencies[index-1]!>=id))throw Error(message);
  const {id,project,target,configuration,dependencies}=row;
  byId[id]={id,project,target,...(configuration?{configuration}:{}),label:buildTaskLabelV1(id),dependencies,args:row.arguments?[...args]:[],definition:buildTargetForConfigurationV1(base,configuration),root:owner.root};
 }
 if(!plan.selected.length||new Set(plan.selected).size!==plan.selected.length||plan.selected.some(id=>!Object.hasOwn(byId,id)))throw Error(message);
 return {version:1,tasks:byId,selected:plan.selected};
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
 const selection=(document as {selection?:{operation?:string;all?:boolean}}).selection,includeInputs=selection?.operation==="affected"&&selection.all!==true;
 const source=taskPlanningGraph(graph,control,includeInputs);
 const answer = await project(root, {version:1,operation:"dry-run",graph:source.graph,request:{...document,projectOrder:source.projectOrder,targetOrder:source.targetOrder}}, original, control);
 if (answer === undefined) return undefined;
 if (Object.hasOwn(answer,"refusal")) {
  if (validateJsonSchemaSubset(transport.definitions.DryRunRefusalResult,answer,transport).length) throw Error(message);
  const refusal=answer.refusal as Readonly<{kind:"dependency-cycle";tasks:string[]}|{kind:"task.arguments-policy"|"task.arguments-refused";task:string}>;
  if(refusal.kind==="dependency-cycle")return Error(`Build task dependency cycle: ${refusal.tasks.join(" -> ")}`);
  return refuseBuildV1("invalid",refusal.kind,{task:refusal.task});
 }
 if (validateJsonSchemaSubset(planSchema,answer.plan).length) throw Error(message);
 return answer.plan as Readonly<{tasks:BuildDryRunGraphV1;selected:readonly string[]}>;
}
