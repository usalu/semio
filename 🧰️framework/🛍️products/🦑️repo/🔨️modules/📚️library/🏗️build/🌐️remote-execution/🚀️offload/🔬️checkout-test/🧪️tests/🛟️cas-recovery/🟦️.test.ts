import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json" with {type:"json"};
import {RemoteExecutionContentErrorV1,type RemoteExecutionContentV1} from "../../../../🗄️content/🟦️.ts";
import {offloadCheckoutTestV1} from "../../🔌️client/🟦️.ts";

test("checkout preparation recovers replayable CAS transfers without repeating execution",async()=>{
 using db=new Database(":memory:");const oracle=db.query("select case when ? in ('transient') then 1 else 0 end as executions");
 for(const row of fixture.cases){
  let failures=0,executions=0,clock=0,pauses=0;const controller=new AbortController();
  const fail=(operation:string)=>{if(row.operation!==operation||failures++>0&&row.fault!=="outage")return;if(row.fault==="full")throw new RemoteExecutionContentErrorV1(8,"full",undefined,507);throw new RemoteExecutionContentErrorV1(14,"socket closed");};
  const content:RemoteExecutionContentV1={has:async()=>false,missing:async(_i,digests)=>{fail("missing");return [...digests];},read:async()=>undefined,stream:async()=>undefined,write:async()=>{fail("write");},readActionResult:async()=>undefined,writeActionResult:async()=>{}};
  const outcome=await offloadCheckoutTestV1({root:".",memoRoot:".",environment:{},file:"fixture.ts",budgetSeconds:1,language:"en",retryMilliseconds:0,signal:controller.signal,ports:{replica:{origin:"worker",cut:async()=>({worker:{segment:1,bytes:1}}),ready:async()=>({ready:true,detail:""}),digest:()=>"a".repeat(64)},openSession:async()=>({endpoint:"http://scheduler.invalid",content,instance:"",token:undefined,executionToken:undefined,workspace:undefined}),execute:async()=>{executions++;return{kind:"declined",reason:"no-idle-machine",detail:""};},now:()=>clock,sleep:async milliseconds=>{pauses++;clock+=milliseconds;if(row.fault==="cancel")controller.abort();}}});
  expect(executions,row.name).toBe(row.execute);expect(executions).toBe((oracle.get(row.fault) as {executions:number}).executions);
  expect(outcome.kind).toBe("local");if(outcome.kind==="local")expect(outcome.reason).toBe(row.fault==="cancel"?"cancelled":row.fault==="full"||row.fault==="outage"?"infrastructure":"no-idle-machine");
  if(row.fault==="outage"){expect(clock).toBeLessThanOrEqual(30000);expect(pauses).toBeGreaterThan(1);}else expect(pauses).toBe(row.fault==="full"?0:1);
 }
});
