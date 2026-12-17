import type {SemioActionReceiptRequestV1,SemioActionReceiptReportV1} from "../🔧️tools/🐙️semio/🟦️.ts";
import semioSchema from "../🔧️tools/🐙️semio/🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import type { BuildCacheClearV1, BuildCacheContextV1, BuildCacheStatusV1, BuildCacheToolV1, BuildToolNameV1 } from "./📋️contract/🟦️.ts";
import {buildBackendIdsV1,buildBackendRowV1} from "../🔌️backends/🟦️.ts";
import catalogue from "./🔣️catalog.json" with {type:"json"};
import {advanceScriptInvocation,type ScriptInvocation} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

type RequirementV1="none"|"dependencies";
type OperationRequirementsV1={name:string;requires:RequirementV1;toolRequirements?:Readonly<Record<string,RequirementV1>>};

/** 🛗️ Reads the prerequisite declared for the selected backend, with the operation's prerequisite as its default. */
export function buildOperationRequiresV1(name:string,tool?:string):RequirementV1{
 const operation=(catalogue.operations as readonly OperationRequirementsV1[]).find(row=>row.name===name),requirements=operation?.toolRequirements;
 if(tool!==undefined&&requirements!==undefined&&Object.hasOwn(requirements,tool))return requirements[tool]!;
 return operation?.requires??"dependencies";
}

/** 🧭️ A dependency-free neutral operation owns its bootstrap and never needs another build tool's task graph. */
export function buildOperationHasNeutralBootstrapV1(name:string):boolean{
 const operation=catalogue.operations.find(row=>row.name===name);
 return operation?.requires==="none"&&buildBackendIdsV1().every(id=>(buildBackendRowV1(id).operations[name]??"neutral")==="neutral");
}

/** 🧭️ Parses only the cache operations and the exact Semio receipt query. */
export function parseBuildCacheArgumentsV1(tool:BuildToolNameV1,args:readonly string[]):Readonly<{operation:"status"|"clear";action?:SemioActionReceiptRequestV1}>{
 const operation=args[0],fail=():never=>{throw Error("Expected repo cache status|clear (status accepts --tasks)");};
 if(operation!=="status"&&operation!=="clear")return fail();
 let tasks=false,json=false,key:string|undefined,task:string|undefined;
 for(let i=1;i<args.length;i++){
  const word=args[i]!;
  if(word==="--tasks"&&!tasks){tasks=true;continue;}
  if(word==="--json"&&!json){json=true;continue;}
  const match=/^--(action-key|task)(?:=([\s\S]*))?$/u.exec(word);
  if(!match)return fail();
  const value=match[2]??args[++i];
  if(value===undefined||value.length===0||(match[2]===undefined&&value.startsWith("-")))return fail();
  if(match[1]==="action-key"){if(key!==undefined)return fail();key=value;}
  else{if(task!==undefined)return fail();task=value;}
 }
 if(operation==="clear")return tasks||json||key!==undefined||task!==undefined?fail():{operation};
 if(key===undefined&&task===undefined)return {operation};
 if(tool!=="semio"||!tasks||!json||key===undefined||task===undefined||!/^[0-9a-f]{64}$/u.test(key))return fail();
 if(validateJsonSchemaSubset(semioSchema.definitions.ActionReceiptRequest,{key,task},semioSchema).length)return fail();
 return {operation,action:{key,task}};
}

/** 🔨️ Runs `cache status|clear` against the tool the caller resolves, so this neutral module never imports an adapter, and returns the portable result. */
export async function runBuildCacheOperationV1(tool:BuildToolNameV1,args:readonly string[],context:Omit<BuildCacheContextV1,"progress">,resolveImplementation:(tool:BuildToolNameV1)=>Promise<BuildCacheToolV1>):Promise<BuildCacheStatusV1|BuildCacheClearV1|SemioActionReceiptReportV1>{
 const {operation,action}=parseBuildCacheArgumentsV1(tool,args);
 const progress=async(stage:string)=>{checkResourceLeaseControl(context.phaseControl);await advanceScriptInvocation(context.invocation,"build:cache:"+stage,"running");checkResourceLeaseControl(context.phaseControl);},actual={...context,action,progress},implementation=await resolveImplementation(tool);
 checkResourceLeaseControl(context.phaseControl);
 if(operation==="status")return implementation.status(actual);
 const before=await implementation.status(actual);await progress("clearing");await implementation.clear(actual);const after=await implementation.status(actual);
 if(!("entries" in before)||!("entries" in after))throw Error("Cache clear requires aggregate status");
 return Object.freeze({version:1,tool,cleared:after.entries===0,removedEntries:Math.max(0,before.entries-after.entries),removedBytes:Math.max(0,before.bytes-after.bytes)});
}

/** 🕸️ Tool-neutral task graph of a dry run: ids, their targets, ordering dependencies, and dependencies that must only be running. */
export type BuildTaskGraphV1=Readonly<{roots:readonly string[];tasks:Readonly<Record<string,Readonly<{id:string;target:Readonly<{project:string;target:string;configuration?:string}>}>>>;dependencies:Readonly<Record<string,readonly string[]>>;continuousDependencies?:Readonly<Record<string,readonly string[]>>}>;

/** 📋️ What every tool prints for `--dry-run`: the task graph it would execute. */
export type BuildDryRunPlanV1=Readonly<{tasks:BuildTaskGraphV1}>;

/** 🗓️ Plans `exec` without running anything: one `project:repo-exec` task per selected project, shaped like every other dry run. */
export function buildExecPlanV1(projects:readonly string[]):BuildDryRunPlanV1{
 const ids=projects.map(project=>project+":repo-exec");
 return Object.freeze({tasks:Object.freeze({roots:ids,tasks:Object.fromEntries(projects.map((project,index)=>[ids[index]!,{id:ids[index]!,target:{project,target:"repo-exec"}}])),dependencies:Object.fromEntries(ids.map(id=>[id,[] as string[]]))})});
}
