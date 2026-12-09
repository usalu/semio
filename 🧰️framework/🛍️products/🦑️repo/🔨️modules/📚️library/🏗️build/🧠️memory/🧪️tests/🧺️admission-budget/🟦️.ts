/** 🧺️ Contract: the admission budget of the graph parent comes from the grant the worker declares (`SEMIO_GRAPH_MEMORY_MB`), and what finished owners retain never lowers the headroom of the next owner; only the growth of owners in flight does.
 * @see ../../🟨️.mjs */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import vector from"./🔣️.json"with{type:"json"};
import{createGraphParentMemoryGovernorV1,graphParentManagedBytesV1}from"../../🟨️.mjs";

const MB=1048576;

test("the explicit grant of the worker is the budget, a grant below the minimum falls back to the host rule",()=>{
 const base=graphParentManagedBytesV1({});
 for(const row of vector.budget){
  const environment=row.explicitMegabytes===null?{}:{SEMIO_GRAPH_MEMORY_MB:row.explicitMegabytes};
  expect(graphParentManagedBytesV1(environment),row.name).toBe((row.expectedMegabytes===null?base/MB:row.expectedMegabytes)*MB);
 }
});

test("growth retained by finished owners does not shrink the headroom of the next owner",async()=>{
 const state={held:0},r=vector.retention;
 const governor=createGraphParentMemoryGovernorV1({workers:2,ports:{sample:()=>state.held,collect:()=>{}},budgetBytes:r.budgetMegabytes*MB,baselineBytes:0,headroom:()=>1e15,hold:()=>false,sleep:async()=>{}});
 const seen:boolean[]=[];
 for(const step of r.steps){
  if(step.do==="finish")await governor.run(async()=>{state.held+=step.ownerGrowthMegabytes*MB;});
  else{
   let release=()=>{};const gate=new Promise<void>(resolve=>{release=resolve;});
   const running=governor.run(async()=>{state.held+=step.ownerGrowthMegabytes*MB;seen.push(governor.pressure());await gate;});
   await new Promise(resolve=>setTimeout(resolve,20));
   release();await running;continue;
  }
  seen.push(governor.pressure());
 }
 governor.dispose();
 expect(seen).toEqual(r.steps.map(step=>step.pressure));
});

test("the independent Python oracle agrees with the vector",()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout).pressure).toEqual(vector.retention.steps.map(step=>step.pressure));
});
