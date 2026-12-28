/** 🧭 Contract: the planner port sizes a loaded graph from a bounded sample of its project records, never by serialising the whole graph.
 * @see ../../🔌️ports/🧭️plan/🟨️.mjs */
import{expect,spyOn,test}from"bun:test";
import{createGraphPlannerPortV1,estimatedGraphBytesV1}from"../../🔌️ports/🧭️plan/🟨️.mjs";

import {stateConfigurationFromBuildGraphV1} from "../../🔌️ports/🗺️graph/🟨️.mjs";
import limits from "./plan-limits.json";
import {Database} from "bun:sqlite";

const graph=(count:number)=>({projects:Object.fromEntries(Array.from({length:count},(_,at)=>["p"+at,{root:"r/"+at,targets:{build:{inputs:["x".repeat(200)+at]}}}]))});

test("the estimate is twice the serialised projects within a tenth and serialises at most a bounded sample",()=>{
 const value=graph(4000),exact=Buffer.byteLength(JSON.stringify(value.projects))*2,spy=spyOn(JSON,"stringify");
 const estimate=estimatedGraphBytesV1(value),calls=spy.mock.calls.length;spy.mockRestore();
 expect(Math.abs(estimate-exact)/exact).toBeLessThan(0.1);
 expect(calls).toBeLessThanOrEqual(65);
});

test("an empty graph is zero and a graph smaller than the sample is sized within a tenth",()=>{
 expect(estimatedGraphBytesV1({projects:{}})).toBe(0);
 const small=graph(10),exact=Buffer.byteLength(JSON.stringify(small.projects))*2;expect(Math.abs(estimatedGraphBytesV1(small)-exact)/exact).toBeLessThan(0.1);
});


test("sampling stays within the declared limit on both sides of each boundary",()=>{
 for(const count of limits.graphSizes){
  const value=graph(count),spy=spyOn(JSON,"stringify");
  try{estimatedGraphBytesV1(value);expect(spy.mock.calls.length).toBe(Math.min(count,limits.maximumSamples));}finally{spy.mockRestore();}
 }
});

test("the resident planner orders a deep dependency chain from leaf to root",async()=>{
 const db=new Database(":memory:");
 try{
  const rows=db.query("WITH RECURSIVE chain(n) AS (VALUES(0) UNION ALL SELECT n+1 FROM chain WHERE n+1<?1) SELECT n FROM chain ORDER BY n DESC").all(limits.dependencyChain) as {n:number}[];
  const tasks=new Map(rows.map(({n})=>[String(n),{id:String(n),dependsOn:n+1<limits.dependencyChain?[String(n+1)]:[],outputs:[],cacheable:true}]));
  const planner=createGraphPlannerPortV1({loadGraph:async()=>({})});
  const result=await planner.plan({index:{value:{tasks},key:"test"},workspace:"test",revision:"test",targets:["0"]} as never);
  expect(result.tasks.map(task=>task.id)).toEqual(rows.map(({n})=>String(n)));
 }finally{db.close();}
});

test("sorted dependency order is stable across repeated roots, shared children and cycles",async()=>{
 const {tasks:edges,roots,order}=limits.sharedCycle;
 const tasks=new Map(Object.entries(edges).map(([id,dependsOn])=>[id,{id,dependsOn,outputs:[],cacheable:true}]));
 const planner=createGraphPlannerPortV1({loadGraph:async()=>({})});
 const result=await planner.plan({index:{value:{tasks},key:"test"},workspace:"test",revision:"test",targets:roots} as never);
 expect(result.tasks.map(task=>task.id)).toEqual(order);
});

test("a pending cancellation interrupts a deep dependency walk",async()=>{
 const tasks=new Map(Array.from({length:limits.dependencyChain},(_,n)=>[String(n),{dependsOn:n?[String(n-1)]:[],outputs:[],cacheable:true}]));
 const planner=createGraphPlannerPortV1({loadGraph:async()=>({})}),controller=new AbortController();
 const reason=new Error("cancel dependency walk");
 const abort=setImmediate(()=>controller.abort(reason));
 try{
  await expect(planner.plan({index:{value:{tasks},key:"test"},workspace:"test",revision:"test",targets:[String(tasks.size-1)],signal:controller.signal} as never)).rejects.toBe(reason);
 }finally{clearImmediate(abort);}
});

test("graph dependencies reference declared projects and targets and keep each edge once",()=>{
 const {from,known,observed,requested,owners,tasks}=limits.edges;
 const projects=Object.fromEntries([from,...known].map(name=>[name,{name,root:name,targets:{build:{dependsOn:name===from?requested:[]}}}]));
 const result=stateConfigurationFromBuildGraphV1({projects,dependencies:observed.map(target=>({source:from,target}))});
 const app=result.owners.find(owner=>owner.name===from)!;
 expect(app.deps).toEqual(owners);
 expect(app.tasks[0]!.dependsOn).toEqual(tasks);
});

import qualified from "./qualified-dependencies.json";
import {planBuildTasksV1} from "../../../🧮️task-model/🟦️.ts";

test("only reached tasks refuse an absent explicitly qualified prerequisite",async()=>{
 const db=new Database(":memory:");
 try{
  for(const row of qualified.cases){
   const projects=Object.fromEntries(Object.entries(row.projects).map(([name,targets])=>[name,{name,root:name,targets:Object.fromEntries(Object.entries(targets).map(([target,dependsOn])=>[target,{dependsOn}]))}]));
   const graph={projects,dependencies:[],unavailable:row.unavailable??[]};
   const sql=`WITH RECURSIVE task(id,deps) AS (SELECT p.key||':'||t.key,t.value FROM json_each(?1,'$.projects') p,json_each(p.value) t), edge(src,dependency) AS (SELECT task.id,CASE WHEN substr(CASE d.type WHEN 'object' THEN json_extract(d.value,'$.target') ELSE d.value END,1,1)='^' THEN substr(CASE d.type WHEN 'object' THEN json_extract(d.value,'$.target') ELSE d.value END,2) ELSE CASE d.type WHEN 'object' THEN json_extract(d.value,'$.target') ELSE d.value END END FROM task,json_each(task.deps) d), reached(id) AS (VALUES(?2) UNION SELECT edge.dependency FROM reached r JOIN edge ON edge.src=r.id WHERE instr(edge.dependency,':')>0 AND EXISTS (SELECT 1 FROM task present WHERE present.id=edge.dependency)) SELECT reached.id consumer,edge.dependency FROM reached JOIN edge ON edge.src=reached.id WHERE instr(edge.dependency,':')>0 AND NOT EXISTS (SELECT 1 FROM task present WHERE present.id=edge.dependency) ORDER BY consumer,dependency LIMIT 1`;
   const oracleRow="arguments" in row&&row.arguments?.includes("--exclude-dependencies")?{...row,projects:Object.fromEntries(Object.entries(row.projects).map(([name,targets])=>[name,Object.fromEntries(Object.entries(targets).map(([target,deps])=>[target,deps.filter(entry=>{const operation=(typeof entry==="string"?entry:entry.target).replace(/^\^/u,"");if(!operation.includes(":"))return false;const [owner,target]=operation.split(":");return Object.hasOwn(row.projects,owner!)&&!Object.hasOwn(row.projects[owner as keyof typeof row.projects],target!);})]))]))}:row;
   const expected=db.query(sql).get(JSON.stringify(oracleRow),row.target) as {consumer:string;dependency:string}|null;
   expect(expected??null).toEqual(row.missing?{consumer:row.missing.consumer,dependency:row.missing.dependency}:null);
   const planner=createGraphPlannerPortV1({loadGraph:async()=>graph});
   const index=await planner.load({root:"test",workspace:"test"} as never);
   const run=planner.plan({index,workspace:"test",revision:"test",targets:[row.target],arguments:"arguments" in row?row.arguments:undefined} as never);
   if(row.missing)await expect(run).rejects.toMatchObject({code:"missing-qualified-dependency",consumer:row.missing.consumer,dependency:row.missing.dependency,...row.missing.reason?{reason:row.missing.reason}:{}});
   else {const order=(await run).tasks.map(task=>task.id);expect(order).toContain(row.target);if("order" in row)expect(order).toEqual(row.order);}
  }
 }finally{db.close();}
});

test("an incomplete selected slice is refused before a plan seal is written",async()=>{
 const row=qualified.cases[0]!,projects=Object.fromEntries(Object.entries(row.projects).map(([name,targets])=>[name,{name,root:name,targets:Object.fromEntries(Object.entries(targets).map(([target,dependsOn])=>[target,{dependsOn}]))}]));
 let writes=0;
 const capture=Object.assign(async (_request:unknown,body:()=>Promise<unknown>)=>({result:await body(),pinned:{revision:{id:"a".repeat(64)},manifest:{digest:"b".repeat(64),entries:[]},pin:{}},footprint:[],unstaged:[]}),{repin:async()=>({revision:"a".repeat(64)})});
 const planner=createGraphPlannerPortV1({loadSlice:async()=>({graph:{projects,dependencies:[],unavailable:row.unavailable}}),capture,seal:{implementation:"test",store:{read:async()=>undefined,write:async()=>{writes++;return{written:true,bytes:0};}}}} as never);
 await expect(planner.plan({index:{key:"test",value:{tasks:new Map()}},workspace:"test",root:"test",targets:[row.target],arguments:["run",row.target]} as never)).rejects.toMatchObject({code:"missing-qualified-dependency",consumer:row.missing!.consumer,dependency:row.missing!.dependency,reason:row.missing!.reason});
 expect(writes).toBe(0);
});

test("qualified fixture outcomes agree with the portable task planner",async()=>{
 for(const row of qualified.cases){
  const projects=Object.fromEntries(Object.entries(row.projects).map(([name,targets])=>[name,{name,root:name,targets:Object.fromEntries(Object.entries(targets).map(([target,dependsOn])=>[target,{dependsOn,execution:{kind:"command",program:"example",args:[]}}]))}]));
  const graph={version:1,projects,dependencies:[],unavailable:row.unavailable??[]},excludeDependencies="arguments" in row&&row.arguments?.includes("--exclude-dependencies")===true;
  let portableMissing=false;try{planBuildTasksV1(graph as never,{tasks:[row.target],excludeDependencies});}catch(error){if(!String(error).includes("Unknown build task dependency"))throw error;portableMissing=true;}
  const planner=createGraphPlannerPortV1({loadGraph:async()=>graph}),index=await planner.load({root:"test",workspace:"test"} as never);
  let residentMissing=false;try{await planner.plan({index,workspace:"test",targets:[row.target],arguments:"arguments" in row?row.arguments:undefined} as never);}catch(error){if((error as {code?:string}).code!=="missing-qualified-dependency")throw error;residentMissing=true;}
  expect(residentMissing).toBe(portableMissing);
 }
});
