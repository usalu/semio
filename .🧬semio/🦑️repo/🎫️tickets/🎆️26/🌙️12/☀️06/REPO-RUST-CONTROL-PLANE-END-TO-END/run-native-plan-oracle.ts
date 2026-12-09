/**
 * 🗓️ TS oracle of the native `current-task-plan` vectors: plans every case of one synthetic closure graph with the TypeScript
 * planner (`planBuildTasksV1` + `buildDryRunPlanV1`) and writes the graph, the cases and the exact expected plan text.
 * Usage: repo tools exec --light bun -- run-native-plan-oracle.ts <output.json>
 */
import {resolve} from "node:path";
import {writeFileSync} from "node:fs";

const root=process.env.SEMIO_WORKSPACE_ROOT??resolve(import.meta.dir,"../".repeat(7));
const task=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧮️task-model/🟦️.ts"));
const command=(text:string)=>({kind:"command",command:text,cwd:"."});
const modes={configurations:{prototype:{execution:{env:{SEMIO_BUILD_MODE:"prototype"}}},release:{execution:{env:{SEMIO_BUILD_MODE:"release"}}}},defaultConfiguration:"prototype"};
const projects={
 app:{name:"app",root:"pkg/app",targets:{
  build:{execution:command("repo ./build.ts"),dependsOn:["^build","gen"],cache:true,...modes},
  gen:{execution:command("repo ./gen.ts"),cache:false,...modes},
  test:{execution:command("repo ./test.ts"),dependsOn:["build",{target:"lib:check"}],cache:true,...modes},
  lint:{execution:{kind:"noop"},dependsOn:[{target:"check",projects:"dependencies"}]},
  serve:{execution:command("repo ./serve.ts"),continuous:true},
 }},
 lib:{name:"lib",root:"pkg/lib",targets:{
  build:{execution:command("repo ./build.ts"),dependsOn:["^build"],cache:true,...modes},
  check:{execution:command("repo ./check.ts"),cache:true,...modes},
 }},
 core:{name:"core",root:"pkg/core",targets:{
  build:{execution:command("repo ./build.ts"),cache:true,...modes},
  check:{execution:command("repo ./check.ts"),cache:true},
 }},
 beyond:{name:"beyond",root:"pkg/beyond",targets:{
  build:{execution:command("repo ./build.ts"),dependsOn:["other:build"],cache:true},
 }},
 other:{name:"other",root:"pkg/other",targets:{build:{execution:command("repo ./build.ts"),cache:true}}},
};
const edges=[{source:"app",target:"lib"},{source:"lib",target:"core"}];
const graph={version:1,projects,dependencies:edges.map(edge=>({...edge,type:"static"}))};
const cases=[
 {name:"leaf",task:"core:build",closure:["core"]},
 {name:"dependencies",task:"app:build",closure:["app","lib","core"]},
 {name:"release-configuration",task:"app:build:release",closure:["app","lib","core"]},
 {name:"explicit-dependency",task:"app:test",closure:["app","lib","core"]},
 {name:"dependency-selector",task:"app:lint",closure:["app","lib"]},
 {name:"uncached",task:"app:gen",closure:["app"]},
 {name:"beyond-the-edges",task:"beyond:build",closure:["beyond","other"]},
];
const out=cases.map(({name,task:id,closure})=>{
 const [project]=id.split(":"),mode=id.endsWith(":release")?"release":"prototype";
 const plan=task.planBuildTasksV1(graph,{tasks:[id],args:[],authority:mode});
 return {name,task:id,mode,closure,expected:JSON.stringify(task.buildDryRunPlanV1(plan),null,2)};
});
const refused=(()=>{try{task.planBuildTasksV1(graph,{tasks:["app:nothing"],args:[],authority:"prototype"});return "planned";}catch(error){return String((error as Error).message);}})();
writeFileSync(process.argv[2]!,JSON.stringify({graph:{projects,edges},cases:out,refused:{task:"app:nothing",message:refused}},null,1)+"\n");
