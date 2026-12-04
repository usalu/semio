import {expect, test} from "bun:test";
import {createRequire} from "node:module";
import {buildTaskInputsV1, planBuildTasksV1} from "../../🟦️.ts";
import {readBuildGraphV1} from "../../../🕸️graph/📜️contract/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const Ajv = createRequire(process.cwd() + "/package.json")("ajv").default;
const accepts = new Ajv({strict:false}).compile(schema);
const graph = readBuildGraphV1(fixture.graph);
const project = (target: string) => {
 if (!target) {const {en,de}=schema.definitions.MissingTask.const;throw Error(en+"\n"+de);}
 const plan = planBuildTasksV1(graph, {tasks:[target], excludeDependencies:true});
 return buildTaskInputsV1(graph, plan.tasks[plan.selected[0]!]!);
};

test("admitted input projections agree with neutral examples and Ajv", () => {
 for (const [target, expected] of Object.entries(fixture.projections)) {
  const actual = project(target);
  expect(accepts(actual), JSON.stringify(accepts.errors)).toBe(true);
  expect(actual).toEqual(expected);
 }
 for (const [target, message] of Object.entries({...fixture.refusals,...fixture.targetRefusals})) expect(() => project(target)).toThrow(message);
});

const literalGraph=readBuildGraphV1({version:1,projects:{local:{name:"local",root:fixture.literalPath.root,targets:{
 build:{execution:{kind:"noop"},inputs:fixture.literalPath.inputs},
}}},dependencies:[]});
test("project root substitutions preserve literal directory names",()=>{
 const plan=planBuildTasksV1(literalGraph,{tasks:["local:build"]});
 const actual=buildTaskInputsV1(literalGraph,plan.tasks[plan.selected[0]!]!);
 expect(accepts(actual)).toBe(true);
 expect(actual).toEqual(fixture.literalPath.expected);
});

const executable = process.env.SEMIO_TEST_GRAPH_WORKER;
test.skipIf(!executable)("actual native executable projects only inside the original issued phase", async () => {
 const {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope,withScriptInvocationSignalV1} = await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
 const {nativeDeclaredInputsV1,nativeTaskInputsV1} = await import("../../../🕸️graph/🔍️projection/📡️worker/🟦️.ts");
 const previous = [process.env.SEMIO_ADMITTED_GRAPH_WORKER, process.env.SEMIO_TOOL_REPO, process.env.SEMIO_ADMITTED_TASK_INPUTS];
 const mark = (key:string,value:string | undefined) => {if (value === undefined) delete process.env[key]; else process.env[key] = value;};
 try {
  process.env.SEMIO_ADMITTED_GRAPH_WORKER = "1";
  process.env.SEMIO_TOOL_REPO = executable!;
  process.env.SEMIO_ADMITTED_TASK_INPUTS = "1";
  const envelope = () => createScriptProcessEnvelope({version:1,owner:"test:admitted-graph-projection",maximumElapsedMilliseconds:10000},{},Date.now());
  await withScriptProcessEnvelope(envelope(),async original => {
   const call = (target: string) => {
    const plan = planBuildTasksV1(graph,{tasks:[target],excludeDependencies:true});
    const phase = createIssuedResourceControlV1(original,"test:build-inputs",5000);
    return nativeDeclaredInputsV1(process.cwd(),graph,plan.tasks[plan.selected[0]!]!,original,phase);
   };
   const document = (target: string) => nativeTaskInputsV1(process.cwd(),graph,target,original,createIssuedResourceControlV1(original,"test:build-input-document",5000));
   const literal=await nativeTaskInputsV1(process.cwd(),literalGraph,"local:build",original,createIssuedResourceControlV1(original,"test:literal-project-path",5000));
   expect(literal).toBe(JSON.stringify(fixture.literalPath.expected,null,2));
   for (const [target, expected] of Object.entries(fixture.projections)) {
    const result = await call(target);
    expect(result).toEqual(expected);
    expect(JSON.stringify(result,null,2)).toBe(JSON.stringify(project(target),null,2));
    expect(await document(target)).toBe(JSON.stringify(project(target),null,2));
   }
   for (const [target, message] of Object.entries(fixture.refusals)) await expect(call(target)).rejects.toThrow(message);
   for (const [target, message] of Object.entries({...fixture.refusals,...fixture.targetRefusals})) await expect(document(target)).rejects.toThrow(message);
   delete process.env.SEMIO_ADMITTED_TASK_INPUTS;
   expect(await document("app:build")).toBeUndefined();
   delete process.env.SEMIO_ADMITTED_GRAPH_WORKER;
   expect(await call("app:build")).toBeUndefined();
  });
  process.env.SEMIO_ADMITTED_GRAPH_WORKER = "1";
  process.env.SEMIO_ADMITTED_TASK_INPUTS = "1";
  const controller = new AbortController();
  controller.abort(Error("cancel before starting native child"));
  await expect(withScriptProcessEnvelope(envelope(),async original => withScriptInvocationSignalV1(original,controller.signal,async child => {
   const plan = planBuildTasksV1(graph,{tasks:["app:build"],excludeDependencies:true});
   const phase = createIssuedResourceControlV1(child,"test:build-inputs",5000);
   await nativeDeclaredInputsV1(process.cwd(),graph,plan.tasks[plan.selected[0]!]!,child,phase);
  }))).rejects.toThrow("cancel before starting native child");
  await expect(withScriptProcessEnvelope(envelope(),async original => withScriptInvocationSignalV1(original,controller.signal,async child => {
   const phase = createIssuedResourceControlV1(child,"test:build-input-document",5000);
   await nativeTaskInputsV1(process.cwd(),graph,"app:build",child,phase);
  }))).rejects.toThrow("cancel before starting native child");
 } finally {
  mark("SEMIO_ADMITTED_GRAPH_WORKER",previous[0]);
  mark("SEMIO_TOOL_REPO",previous[1]);
  mark("SEMIO_ADMITTED_TASK_INPUTS",previous[2]);
 }
},15000);
