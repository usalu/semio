/** 🧾️ Contract: the task plan handed from the native planner to the executor. Language-agnostic vectors decide which plans are refused and why, what pointer the executor trusts and what plan the Bazel executor receives; Ajv recomputes the schema verdicts independently, and the Rust side checks the same file. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "./vectors.json" with {type:"json"};
import corpus from "../../../../🔧️tools/🏗️bazel/🎬️scopes/🧪️tests/🧱️workspace/🔣️.json" with {type:"json"};
import {parseTaskPlanV1,readTaskPlanHandoffV1,TASK_PLAN_HANDOFF_V1,TaskPlanRefusalV1,taskPlanToBazelV1} from "../🟦️.ts";

const verdict=(run:()=>unknown):string=>{try{run();return "ok";}catch(error){if(error instanceof TaskPlanRefusalV1)return error.code;throw error;}};
const ajv=new Ajv({strict:false}),plan=ajv.compile({...schema,$ref:"#/definitions/Plan"});

test("every vector gets the verdict the contract names",()=>{
 for(const row of vectors.cases)expect(verdict(()=>parseTaskPlanV1(JSON.stringify(row.plan))),row.name).toBe(row.verdict);
});

test("Ajv agrees with the schema verdicts, and the semantic refusals are the ones the schema cannot see",()=>{
 for(const row of vectors.cases)expect(plan(row.plan),row.name).toBe(row.verdict!=="schema");
});

test("the handoff pointer is trusted only when the file has its digest and size",()=>{
 for(const row of vectors.pointers){
  const environment={[TASK_PLAN_HANDOFF_V1]:JSON.stringify({path:"plan.json",...row.hash===null?{}:{hash:row.hash},size:row.size})};
  expect(verdict(()=>readTaskPlanHandoffV1(environment,()=>row.body)),row.name).toBe(row.verdict);
 }
 expect(readTaskPlanHandoffV1({})).toBeUndefined();
 expect(verdict(()=>readTaskPlanHandoffV1({[TASK_PLAN_HANDOFF_V1]:JSON.stringify({path:"x",hash:"0".repeat(64),size:1})},()=>{throw new Error("gone");}))).toBe("unreadable");
});

test("the Bazel executor receives exactly the plan the vector names",()=>{
 for(const row of vectors.cases.filter(row=>row.verdict==="ok")){
  const converted=taskPlanToBazelV1(parseTaskPlanV1(JSON.stringify(row.plan)),{definition:(project,target,configuration)=>({of:project+":"+target+(configuration?":"+configuration:"")}),label:id=>"t_"+id});
  expect(converted,row.name).toEqual((row as {bazel:unknown}).bazel as typeof converted);
 }
});

const handedEnvironment=(directory:string,text:string)=>{const path=join(directory,"task-plan.json");writeFileSync(path,text);return {[TASK_PLAN_HANDOFF_V1]:JSON.stringify({path,hash:createHash("sha256").update(text).digest("hex"),size:Buffer.byteLength(text)})};};

test("the Bazel executor runs the handed plan exactly as its own planner would have planned the same request, and plans itself when nothing is handed over",async()=>{
 const api=await import("../../../../🔧️tools/🏗️bazel/📜️script.ts"),graph=corpus.graph as never,request=corpus.request as never,planned=api.planBazelTasksV1(graph,request),directory=mkdtempSync(join(tmpdir(),"task-plan-"));
 try{
  const envelope={version:1,tool:"bazel",generation:vectors.generation,selected:planned.selected,tasks:Object.fromEntries(Object.values(planned.tasks).map(task=>[task.id,{project:task.project,target:task.target,...task.configuration?{configuration:task.configuration}:{},root:task.root,dependencies:task.dependencies,...task.args.length?{args:task.args}:{}}]))};
  expect(api.bazelTaskPlanOfV1(graph,request,handedEnvironment(directory,JSON.stringify(envelope)))).toEqual(planned);
  expect(api.bazelTaskPlanOfV1(graph,request,{})).toEqual(planned);
  expect(api.bazelTaskPlanOfV1(graph,request,handedEnvironment(directory,JSON.stringify({...envelope,tool:"nx"})))).toEqual(planned);
  const stale={...envelope,tasks:{...envelope.tasks,"gone:build":{project:"gone",target:"build",root:"gone",dependencies:[]}}};
  expect(()=>api.bazelTaskPlanOfV1(graph,request,handedEnvironment(directory,JSON.stringify(stale)))).toThrow(/unknown-task/);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
