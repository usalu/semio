/**
 * 🗓️ TS oracle of the real-target vectors: plans each target over the whole sealed graph with the TypeScript planner
 * (`planBuildTasksV1` + `buildDryRunPlanV1`) and writes the exact expected plan text.
 * Usage: repo tools exec --light bun -- run-native-plan-real-oracle.ts <real-graph.json> <output.json> <task>...
 */
import {resolve} from "node:path";
import {readFileSync,writeFileSync} from "node:fs";

const root=process.env.SEMIO_WORKSPACE_ROOT??resolve(import.meta.dir,"../".repeat(7));
const task=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧮️task-model/🟦️.ts"));
const [source,target,...ids]=process.argv.slice(2);
const graph=JSON.parse(readFileSync(source!,"utf8"));
const cases=ids.map(id=>{
 const mode=id.endsWith(":release")?"release":"prototype";
 const started=performance.now(),plan=task.planBuildTasksV1(graph,{tasks:[id],args:[],authority:mode}),milliseconds=Math.round(performance.now()-started);
 return {task:id,mode,tasks:Object.keys(plan.tasks).length,milliseconds,expected:JSON.stringify(task.buildDryRunPlanV1(plan),null,2)};
});
writeFileSync(target!,JSON.stringify({generation:graph.generation,cases},null,1)+"\n");
