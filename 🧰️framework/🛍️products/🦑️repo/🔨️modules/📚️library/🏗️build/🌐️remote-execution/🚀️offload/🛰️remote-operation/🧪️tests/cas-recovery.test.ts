import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {runFleetRunCliV1} from "../⌨️command/🟦️.ts";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "../../🔬️checkout-test/🧪️tests/🛟️cas-recovery/🔣️.json" with {type:"json"};
import {RemoteExecutionContentErrorV1,httpRemoteExecutionContentV1,type RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import refusal from "./content-http-refusal.json" with {type:"json"};
import capacity from "./cas-capacity-refusal.json" with {type:"json"};
import pressure from "./test-file-cas-pressure.json" with {type:"json"};
import operationSchema from "../🧬️schema/🔣️.json" with {type:"json"};
import {casTextV1} from "../../../../🗄️cas/🧬️schema/🟦️.ts";
import {runRemoteOperationV1} from "../🔌️client/🟦️.ts";
import {checkoutTestLogRefusalEntryV1} from "../../🔬️checkout-test/📐️policy/🟦️.ts";

test("typed input shipping recovers only replayable transient CAS operations",async()=>{
 using db=new Database(":memory:");const oracle=db.query("select case when ? = ? then 1 else 0 end as executions");
 for(const row of fixture.cases){
  let failures=0,executions=0,clock=0,pauses=0;const controller=new AbortController();
  const fail=(operation:string)=>{if(row.operation!==operation||failures++>0&&row.fault!=="outage")return;if(row.fault==="full")throw new RemoteExecutionContentErrorV1(14,"full",undefined,507);throw new RemoteExecutionContentErrorV1(14,"socket closed");};
  const content:RemoteExecutionContentV1={has:async()=>false,missing:async(_i,digests)=>{fail("missing");return [...digests];},read:async()=>undefined,stream:async()=>undefined,write:async()=>{fail("write");},readActionResult:async()=>undefined,writeActionResult:async()=>{}};
  const outcome=await runRemoteOperationV1({root:".",memoRoot:".",environment:{},platform:"linux-x64",id:"leases status",arguments:{},target:{kind:"worker",name:"worker"},budget:{seconds:30,memoryMegabytes:512},language:"en",signal:controller.signal,ports:{replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:""}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>"",peers:async()=>["worker"]},openSession:async()=>({endpoint:"http://scheduler.invalid",content,instance:"",token:undefined,executionToken:undefined,workspace:undefined}),execute:async()=>{executions++;return{kind:"declined",reason:"no-idle-machine",detail:"fixture"};},now:()=>clock,sleep:async ms=>{pauses++;clock+=ms;if(row.fault==="cancel")controller.abort();}}});
  expect(executions,row.name).toBe(row.execute);expect(executions).toBe((oracle.get(row.fault,"transient") as {executions:number}).executions);expect(outcome.kind).toBe("fault");
  if(row.fault==="outage"){expect(clock).toBeLessThanOrEqual(30000);expect(pauses).toBeGreaterThan(1);}else expect(pauses).toBe(row.fault==="full"?0:1);
 }
});

test("explicit test-file uploads can wait for CAS relief within their existing bound",async()=>{
 using db=new Database(":memory:");
 const admitted=db.query("select case when ? = 507 and ? = 1 and not ? then 1 else 0 end as executions");
 for(const row of pressure.cases){
  let clock=0,puts=0,executions=0;
  const controller=new AbortController();
  const content=httpRemoteExecutionContentV1({endpoint:"http://store.invalid",retries:0,fetch:(async (_target,options)=>{
   if(options?.method==="POST"){const asked=JSON.parse(new TextDecoder().decode(options.body as Uint8Array)) as {end:boolean;hashes:string[]};return Response.json({version:1,missing:asked.end?[]:asked.hashes});}
   return new Response("Fixture", {status:++puts<=row.failures?row.httpStatus:200});
  }) as typeof fetch});
  const result=await runRemoteOperationV1({root:".",memoRoot:".",environment:{},platform:"linux-x64",id:"test-file",arguments:{paths:["fixture.ts"],json:true},
   target:{kind:"worker",name:"worker"},budget:{seconds:30,memoryMegabytes:512},language:"en",signal:controller.signal,ports:{
    replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:""}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>"",peers:async()=>["worker"]},
    openSession:async()=>({endpoint:"http://scheduler.invalid",content,instance:"",token:undefined,executionToken:undefined,workspace:undefined}),
    execute:async()=>{executions++;return{kind:"declined",reason:"no-idle-machine",detail:"fixture"};},
    now:()=>clock,sleep:async delay=>{clock+=delay;if(row.cancel)controller.abort();}
   }});
  expect(executions,row.name).toBe(row.executions);
  expect(executions).toBe((admitted.get(row.httpStatus,row.failures,Number(row.cancel)) as {executions:number}).executions);
  expect(result.kind==="fault"?result.fault.code:null).toBe(row.fault);
  expect(clock).toBeLessThanOrEqual(30000);
  expect(clock>0).toBe(row.httpStatus===507);
 }
});

test("typed action repair retains the recovering content wrapper",async()=>{
 let repairing=false,missingFailures=0,writeFailures=0,executions=0;
 const content:RemoteExecutionContentV1={has:async()=>false,missing:async(_i,digests)=>{if(repairing&&missingFailures++===0)throw new RemoteExecutionContentErrorV1(14,"missing");return [...digests];},read:async()=>undefined,stream:async()=>undefined,write:async()=>{if(repairing&&writeFailures++===0)throw new RemoteExecutionContentErrorV1(14,"write");},readActionResult:async()=>undefined,writeActionResult:async()=>{}};
 await runRemoteOperationV1({root:".",memoRoot:".",environment:{},platform:"linux-x64",id:"leases status",arguments:{},target:{kind:"worker",name:"worker"},budget:{seconds:30,memoryMegabytes:512},language:"en",ports:{replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:""}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>"",peers:async()=>["worker"]},openSession:async()=>({endpoint:"http://scheduler.invalid",content,instance:"",token:undefined,executionToken:undefined,workspace:undefined}),execute:async call=>{executions++;repairing=true;expect(await call.repair!([],new AbortController().signal)).toBeDefined();return{kind:"declined",reason:"no-idle-machine",detail:"fixture"};},sleep:async()=>{}}});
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

test("a fleet upload refusal shows the physical CAS reserve and free space",async()=>{
 using db=new Database(":memory:");
 const fact=db.query("select printf('%.2f GiB',?) as free, printf('%g GiB',?) as reserve").get(capacity.freeGib,capacity.reserveGib) as {free:string;reserve:string};
 const en=casTextV1("capRefusedDetail","en",capacity),de=casTextV1("capRefusedDetail","de",capacity);
 const content=httpRemoteExecutionContentV1({endpoint:"http://store.invalid",retries:0,fetch:(async (_target,options)=>{
  if(options?.method==="POST"){const asked=JSON.parse(new TextDecoder().decode(options.body as Uint8Array)) as {end:boolean;hashes:string[]};return Response.json({version:1,missing:asked.end?[]:asked.hashes});}
  return new Response("Insufficient storage: "+en+" / "+de,{status:capacity.httpStatus});
 }) as typeof fetch});
 let executed=0;
 const result=await runRemoteOperationV1({root:".",memoRoot:".",environment:{},platform:"linux-x64",id:"leases status",arguments:{},target:{kind:"worker",name:"worker"},budget:{seconds:30,memoryMegabytes:512},language:"en",ports:{
  replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:""}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>"",peers:async()=>["worker"]},
  openSession:async()=>({endpoint:"http://scheduler.invalid",content,instance:"",token:undefined,executionToken:undefined,workspace:undefined}),
  execute:async()=>{executed++;return{kind:"declined",reason:"no-idle-machine",detail:"fixture"};}
 }});
 expect(executed).toBe(0);
 expect(result.kind).toBe("fault");
 if(result.kind!=="fault")throw Error("Expected an upload refusal");
 const oracle=new Ajv({strict:false}).compile(operationSchema.definitions.Fault);
 expect(oracle(result.fault)).toBe(true);
 expect(result.fault.code).toBe(capacity.faultCode);
 expect(result.fault.en).toContain(fact.free);
 expect(result.fault.en).toContain(fact.reserve);
 for(const text of [en,de]){expect(text).toContain(fact.free);expect(text).toContain(fact.reserve);}
});

test("the fleet CLI keeps the verdict on stdout and prints the refused-log notice separately",async()=>{
 const content:RemoteExecutionContentV1={has:async()=>false,missing:async()=>[],read:async()=>undefined,stream:async()=>undefined,write:async()=>{},readActionResult:async()=>undefined,writeActionResult:async()=>{}};
 const answer={version:1,kind:"operation",origin:"worker",operation:"leases status",status:"done",exitCode:0,seconds:1,tail:{stdout:"",stderr:""},result:{}};
 const scratch=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"fleet-log-refusal-"));
 try{
  for(const [language,status,notice] of [
   ["en",413,"The cache rejected the full test log (HTTP 413)."],
   ["de",507,"Der Cache hat das vollständige Testprotokoll abgelehnt (HTTP 507)."],
  ] as const){
   const output:string[]=[],progress:string[]=[];
   const code=await runFleetRunCliV1(".",["run","--on","worker","--platform=linux-x64",`--language=${language}`,"leases","status"],{SEMIO_FLEET_RUN_WIRE:"1"},line=>output.push(line),{
    scratch,registry:join(scratch,"registry"),progress:line=>progress.push(line),ports:{
     replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:""}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>"",peers:async()=>["worker"]},
     openSession:async()=>({endpoint:"http://scheduler.invalid",content,instance:"",token:undefined,executionToken:undefined,workspace:undefined}),
     execute:async()=>({kind:"done",actionResult:{execution_metadata:{auxiliary_metadata:[checkoutTestLogRefusalEntryV1(status)]}},origin:"worker",cached:false}),
     read:async()=>({directory:new Map(),files:new Map(),exitCode:0,stderr:Buffer.alloc(0),stdout:Buffer.from(JSON.stringify(answer))})
   }});
   expect(code).toBe(0);
   expect(output).toHaveLength(1);
   expect(JSON.parse(output[0]!)).toMatchObject({kind:"done",worker:"worker",result:answer});
   expect(progress).toEqual(["worker: "+notice]);
  }
 }finally{rmSync(scratch,{recursive:true,force:true});}
});

test("an HTTP content refusal retains its address in both fleet languages",async()=>{
 const content=httpRemoteExecutionContentV1({endpoint:"http://store.invalid",retries:0,fetch:Object.assign(async()=>new Response(null,{status:refusal.status}),{preconnect:fetch.preconnect})});
 const result=await runRemoteOperationV1({root:".",memoRoot:".",environment:{},id:"leases status",platform:"linux-x64",arguments:{},target:{kind:"worker",name:"worker"},budget:{seconds:30,memoryMegabytes:512},language:"de",ports:{
  replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:""}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>"",peers:async()=>["worker"]},
  openSession:async()=>({endpoint:"http://scheduler.invalid",content,instance:"",token:undefined,executionToken:undefined,workspace:undefined}),
  ship:async()=>{await content.has("",refusal.address.slice(4));throw Error("Expected content refusal");}
 }});
 if(result.kind!=="fault")throw Error("Expected fleet refusal");
 expect(new Ajv({strict:false}).compile(operationSchema.definitions.Fault)(result.fault)).toBe(true);
 expect(result.fault.code).toBe("unavailable");
 expect(result.fault.en).toContain(refusal.en);
 expect(result.fault.de).toContain(refusal.de);
});
