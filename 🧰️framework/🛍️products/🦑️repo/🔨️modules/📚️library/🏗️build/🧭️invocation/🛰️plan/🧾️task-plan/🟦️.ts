import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🪢️ The environment variable that hands the task plan of the native planner to the process that executes the invocation: a pointer to a digest-verified file, like the slice of {@link PLAN_HANDOFF_V1}. */
export const TASK_PLAN_HANDOFF_V1:string=schema.definitions.Environment.const.handoff;

/** 🧵️ One planned task: its identity, the ids it waits for and the ids that only need to be running. */
export type TaskPlanTaskV1=Readonly<{project:string;target:string;configuration?:"prototype"|"release";root:string;dependencies:readonly string[];continuousDependencies?:readonly string[];args?:readonly string[]}>;

/** 📋️ The task plan of the sealed generation as the executor of any tool consumes it. */
export type TaskPlanV1=Readonly<{version:1;tool:"nx"|"bazel"|"semio";generation:Readonly<{number:number;manifest:string}>;selected:readonly string[];tasks:Readonly<Record<string,TaskPlanTaskV1>>}>;

/** 🚫️ Why a task plan or its pointer is refused; `code` is the language-neutral reason the shared vectors name. */
export class TaskPlanRefusalV1 extends Error{readonly code: "schema"|"unknown-task"|"id-mismatch"|"self-dependency"|"cycle"|"digest"|"size"|"unreadable";
constructor(code:"schema"|"unknown-task"|"id-mismatch"|"self-dependency"|"cycle"|"digest"|"size"|"unreadable",detail:string){super(`${code}: ${detail}`); this.code=code;}}

const identity=(task:TaskPlanTaskV1)=>task.project+":"+task.target+(task.configuration?":"+task.configuration:"");

/** 🔎️ Parses and verifies a task plan: the schema, every id naming its task, every edge and selection naming a task, and no cycle. */
export function parseTaskPlanV1(text:string):TaskPlanV1{
 let value:unknown;try{value=JSON.parse(text);}catch(error){throw new TaskPlanRefusalV1("schema",(error as Error).message);}
 const problems=validateJsonSchemaSubset({...schema,$ref:"#/definitions/Plan"},value);
 if(problems.length)throw new TaskPlanRefusalV1("schema",problems[0]!);
 const plan=value as TaskPlanV1,ids=Object.keys(plan.tasks);
 for(const id of ids){
  const task=plan.tasks[id]!;
  if(identity(task)!==id)throw new TaskPlanRefusalV1("id-mismatch",id);
  for(const dependency of [...task.dependencies,...task.continuousDependencies??[]]){
   if(dependency===id)throw new TaskPlanRefusalV1("self-dependency",id);
   if(!plan.tasks[dependency])throw new TaskPlanRefusalV1("unknown-task",`${id} -> ${dependency}`);
  }
 }
 for(const id of plan.selected)if(!plan.tasks[id])throw new TaskPlanRefusalV1("unknown-task",id);
 const state=new Map<string,boolean>();
 for(const start of ids){
  if(state.has(start))continue;
  const stack:[string,number][]=[[start,0]];state.set(start,false);
  while(stack.length){
   const frame=stack[stack.length-1]!,task=plan.tasks[frame[0]]!,edges=[...task.dependencies,...task.continuousDependencies??[]];
   if(frame[1]>=edges.length){state.set(frame[0],true);stack.pop();continue;}
   const next=edges[frame[1]++]!;
   if(state.get(next)===false)throw new TaskPlanRefusalV1("cycle",next);
   if(!state.has(next)){state.set(next,false);stack.push([next,0]);}
  }
 }
 return plan;
}

/** 📨️ Reads the task plan the environment points to, `undefined` when no plan was handed over; the file must match the digest and size of its pointer. */
export function readTaskPlanHandoffV1(environment:Readonly<Record<string,string|undefined>>,read:(path:string)=>string=path=>readFileSync(path,"utf8")):TaskPlanV1|undefined{
 const raw=environment[TASK_PLAN_HANDOFF_V1];if(raw===undefined)return undefined;
 let pointer:{path:string;hash:string;size:number};
 try{pointer=JSON.parse(raw);}catch(error){throw new TaskPlanRefusalV1("schema",(error as Error).message);}
 const problems=validateJsonSchemaSubset({...schema,$ref:"#/definitions/Pointer"},pointer);
 if(problems.length)throw new TaskPlanRefusalV1("schema",problems[0]!);
 let body:string;try{body=read(pointer.path);}catch(error){throw new TaskPlanRefusalV1("unreadable",(error as Error).message);}
 if(Buffer.byteLength(body)!==pointer.size)throw new TaskPlanRefusalV1("size",pointer.path);
 if(createHash("sha256").update(body).digest("hex")!==pointer.hash)throw new TaskPlanRefusalV1("digest",pointer.path);
 return parseTaskPlanV1(body);
}

/** 🪣️ What the Bazel planner owes a task besides the plan: its resolved definition and its stable label. */
export type BazelResolutionV1<Definition>=Readonly<{definition:(project:string,target:string,configuration?:string)=>Definition;label:(id:string)=>string}>;

/** 🧱️ Projects the handed task plan into the plan the Bazel executor consumes, so that it neither reads the owners nor plans: dependencies keep their order and merge the continuous ones, as the Bazel planner does. */
export function taskPlanToBazelV1<Definition>(plan:TaskPlanV1,resolution:BazelResolutionV1<Definition>){
 const tasks:Record<string,{id:string;project:string;target:string;configuration?:string;label:string;dependencies:string[];args:string[];definition:Definition;root:string}>={};
 for(const id of Object.keys(plan.tasks)){
  const task=plan.tasks[id]!;
  tasks[id]={id,project:task.project,target:task.target,...task.configuration?{configuration:task.configuration}:{},label:resolution.label(id),dependencies:[...new Set([...task.dependencies,...task.continuousDependencies??[]])].sort(),args:[...task.args??[]],definition:resolution.definition(task.project,task.target,task.configuration),root:task.root};
 }
 return {version:1 as const,tasks,selected:[...plan.selected]};
}
