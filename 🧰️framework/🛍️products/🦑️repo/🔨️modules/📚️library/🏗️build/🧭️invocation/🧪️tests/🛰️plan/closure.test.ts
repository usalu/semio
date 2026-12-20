import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createGraphPlannerPortV1} from "../../../🏡️resident/🔌️ports/🧭️plan/🟨️.mjs";
import {buildInvocationGraphSelectionV1} from "../../../🕸️graph/🚪️admission/🟦️.ts";
import {invocationPlanRequestV1,scopedPlanOfReplyV1} from "../../🛰️plan/🟦️.ts";
import fixture from "./closure.json" with {type:"json"};

test("workspace setup requests only its exact planner root and retains the task closure",async()=>{
 const root=process.cwd(),db=new Database(":memory:");
 try{
  const request=await invocationPlanRequestV1(root,fixture.args,{SEMIO_BUILD_TOOL:fixture.tool});
  if(request===undefined)throw Error("Workspace setup must be planned");
  expect(request.targets).toEqual(fixture.targets);
  expect(buildInvocationGraphSelectionV1(request.arguments)).toMatchObject({
   kind:"closure",roots:[{project:"workspace",target:"setup"}],
  });

  const projects=Object.fromEntries(Object.entries(fixture.owners).map(([name,targets])=>[name,{
   name,root:name,targets:Object.fromEntries(Object.entries(targets).map(([target,dependsOn])=>[target,{execution:{kind:"noop"},dependsOn}])),
  }]));
  const edges=Object.entries(fixture.owners).flatMap(([owner,targets])=>Object.entries(targets).flatMap(([target,dependencies])=>
   dependencies.map(dependency=>({from:owner+":"+target,to:dependency.includes(":")?dependency:owner+":"+dependency}))));
  const oracle=db.query(`WITH RECURSIVE edges AS (
   SELECT json_extract(value,'$.from') AS parent, json_extract(value,'$.to') AS child FROM json_each(?2)
  ), closure(id) AS (
   SELECT value FROM json_each(?1) UNION SELECT child FROM edges JOIN closure ON parent=id
  ) SELECT id FROM closure ORDER BY id`).all(JSON.stringify(fixture.targets),JSON.stringify(edges)) as {id:string}[];
  expect(oracle.map(row=>row.id)).toEqual(fixture.tasks);

  const planner=createGraphPlannerPortV1({loadSlice:async({arguments:args})=>{
   expect(args).toEqual(request.arguments);
   return {graph:{version:1,projects,dependencies:[{source:"workspace",target:"repo-mcp"}]}};
  }});
  const index=await planner.load({root,workspace:"fixture"});
  const plan=await planner.plan({...request,index,root,workspace:"fixture"});
  const ids=plan.tasks.map(task=>task.id);
  expect([...ids].sort()).toEqual(oracle.map(row=>row.id));
  const plannedEdges=plan.tasks.flatMap(task=>task.dependsOn.map(prerequisite=>[task.id,prerequisite].join(" "))).sort();
  expect(plannedEdges).toEqual(edges.filter(edge=>fixture.tasks.includes(edge.from)).map(({from,to})=>[from,to].join(" ")).sort());
  for(const task of plan.tasks)for(const prerequisite of task.dependsOn){
   const position=ids.indexOf(prerequisite);
   expect(position).toBeGreaterThanOrEqual(0);
   expect(position).toBeLessThan(ids.indexOf(task.id));
  }
  expect(scopedPlanOfReplyV1(request,plan.tasks).scope.targets).toEqual([{project:"workspace",target:"setup"}]);
 }finally{db.close();}
});
