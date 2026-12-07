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
