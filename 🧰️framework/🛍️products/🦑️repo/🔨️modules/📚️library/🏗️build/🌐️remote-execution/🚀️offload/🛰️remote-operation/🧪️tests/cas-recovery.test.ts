import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "../../🔬️checkout-test/🧪️tests/🛟️cas-recovery/🔣️.json" with {type:"json"};
import {RemoteExecutionContentErrorV1,type RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import {runRemoteOperationV1} from "../🔌️client/🟦️.ts";

test("typed input shipping recovers only replayable transient CAS operations",async()=>{
 using db=new Database(":memory:");const oracle=db.query("select case when ? = ? then 1 else 0 end as executions");
 for(const row of fixture.cases){
  let failures=0,executions=0,clock=0,pauses=0;const controller=new AbortController();
  const fail=(operation:string)=>{if(row.operation!==operation||failures++>0&&row.fault!=="outage")return;if(row.fault==="full")throw new RemoteExecutionContentErrorV1(14,"full",undefined,507);throw new RemoteExecutionContentErrorV1(14,"socket closed");};
  const content:RemoteExecutionContentV1={has:async()=>false,missing:async(_i,digests)=>{fail("missing");return [...digests];},read:async()=>undefined,stream:async()=>undefined,write:async()=>{fail("write");},readActionResult:async()=>undefined,writeActionResult:async()=>{}};
  const outcome=await runRemoteOperationV1({root:".",memoRoot:".",environment:{},id:"leases status",arguments:{},target:{kind:"worker",name:"worker"},budget:{seconds:30,memoryMegabytes:512},language:"en",signal:controller.signal,ports:{replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:""}),digest:()=>"",peers:async()=>["worker"]},openSession:async()=>({endpoint:"http://scheduler.invalid",content,instance:"",token:undefined,executionToken:undefined,workspace:undefined}),execute:async()=>{executions++;return{kind:"declined",reason:"no-idle-machine",detail:"fixture"};},now:()=>clock,sleep:async ms=>{pauses++;clock+=ms;if(row.fault==="cancel")controller.abort();}}});
  expect(executions,row.name).toBe(row.execute);expect(executions).toBe((oracle.get(row.fault,"transient") as {executions:number}).executions);expect(outcome.kind).toBe("fault");
  if(row.fault==="outage"){expect(clock).toBeLessThanOrEqual(30000);expect(pauses).toBeGreaterThan(1);}else expect(pauses).toBe(row.fault==="full"?0:1);
 }
});

test("typed action repair retains the recovering content wrapper",async()=>{
 let repairing=false,missingFailures=0,writeFailures=0,executions=0;
 const content:RemoteExecutionContentV1={has:async()=>false,missing:async(_i,digests)=>{if(repairing&&missingFailures++===0)throw new RemoteExecutionContentErrorV1(14,"missing");return [...digests];},read:async()=>undefined,stream:async()=>undefined,write:async()=>{if(repairing&&writeFailures++===0)throw new RemoteExecutionContentErrorV1(14,"write");},readActionResult:async()=>undefined,writeActionResult:async()=>{}};
 await runRemoteOperationV1({root:".",memoRoot:".",environment:{},id:"leases status",arguments:{},target:{kind:"worker",name:"worker"},budget:{seconds:30,memoryMegabytes:512},language:"en",ports:{replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:""}),digest:()=>"",peers:async()=>["worker"]},openSession:async()=>({endpoint:"http://scheduler.invalid",content,instance:"",token:undefined,executionToken:undefined,workspace:undefined}),execute:async call=>{executions++;repairing=true;expect(await call.repair!([],new AbortController().signal)).toBeDefined();return{kind:"declined",reason:"no-idle-machine",detail:"fixture"};},sleep:async()=>{}}});
 expect(executions).toBe(1);expect(missingFailures).toBe(2);expect(writeFailures).toBeGreaterThan(1);
});

test("stream writes and reads are never retried",async()=>{
 const {checkoutContentRecoveryV1}=await import("../../🔬️checkout-test/🔌️client/🟦️.ts");
 let writes=0,reads=0,pauses=0;const failure=new RemoteExecutionContentErrorV1(14,"transient"),content:RemoteExecutionContentV1={has:async()=>false,missing:async()=>[],read:async()=>{reads++;throw failure;},stream:async()=>undefined,write:async()=>{writes++;throw failure;},readActionResult:async()=>undefined,writeActionResult:async()=>{}};
 const wrapped=checkoutContentRecoveryV1(content,()=>0,async()=>{pauses++;}),digest={hash:"a".repeat(64),size:1};
 async function* bytes(){yield new Uint8Array([1]);}
 await expect(wrapped.write("",digest,bytes())).rejects.toBe(failure);await expect(wrapped.read("",digest)).rejects.toBe(failure);
 expect([writes,reads,pauses]).toEqual([1,1,0]);
});
