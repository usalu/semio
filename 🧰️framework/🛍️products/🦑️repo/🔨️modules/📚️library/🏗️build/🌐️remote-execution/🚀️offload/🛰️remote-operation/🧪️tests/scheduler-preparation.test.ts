import {expect,test} from "bun:test";
import Ajv from "ajv";
import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {startClusterV1} from "../../../🧪️tests/🧰️cluster/🟦️.ts";
import {httpRemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import {encodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import {offloadPreparationOfStatusV1,schedulerPreparationDetailV1} from "../../🩺️failure/🟦️.ts";
import {executeOffloadV1} from "../../🔌️client/🟦️.ts";
import {runFleetRunCliV1} from "../⌨️command/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./scheduler-preparation.json" with {type:"json"};

test("a named fleet task attributes a CAS preparation outage to the scheduler in both languages",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"prep-"));
 const digest={hash:"a".repeat(64),size_bytes:1};
 const reads:string[]=[];
 const content=httpRemoteExecutionContentV1({endpoint:"http://store.invalid",retries:0,fetch:(async url=>{
  reads.push(String(url));
  return new Response(null,{status:fixture.httpStatus});
 }) as typeof fetch});
 const cluster=await startClusterV1({root,server:{content}});
 const validFault=new Ajv({strict:false}).compile(schema.definitions.Fault);
 try{
  const snapshot=await cluster.execute(digest);
  expect(snapshot.stages).toEqual(fixture.stages);
  expect(snapshot.response.status.code).toBe(fixture.rpcCode);
  expect(snapshot.response.status.details).toHaveLength(1);
  expect<string|undefined>(offloadPreparationOfStatusV1(snapshot.response.status)?.phase).toBe(fixture.phase);

  for(const [language,expected] of Object.entries(fixture.languages)){
   for(const wire of [false,true]){
    const output:string[]=[],progress:string[]=[],stages:string[]=[];
    const code=await runFleetRunCliV1(root,["run","--on",fixture.worker,"--platform=linux-x64","--language="+language,"leases","status"],wire?{SEMIO_FLEET_RUN_WIRE:"1"}:{},line=>output.push(line),{
     scratch:root,registry:join(root,"registry"),progress:line=>progress.push(line),ports:{
      replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:""}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>"",peers:async()=>[fixture.worker]},
      openSession:async()=>({endpoint:cluster.server.grpcUrl,content,instance:"main",token:undefined,executionToken:undefined,workspace:undefined}),
      ship:async()=>({digest,files:1,bytes:1,uploaded:0,repair:async()=>undefined,release:async()=>{}}),
      execute:call=>executeOffloadV1({...call,onStage:stage=>{stages.push(stage);call.onStage?.(stage);}})
     }
    });
    expect(code).toBe(2);
    expect(stages).toEqual(fixture.stages);
    expect(progress).toEqual([expected.progress]);
    expect(output).toHaveLength(1);
    expect(output[0]).not.toContain(fixture.worker);
    if(wire){
     const result=JSON.parse(output[0]!);
     expect(result).toMatchObject({version:1,operation:fixture.operation,kind:"fault",fault:{code:fixture.phase}});
     expect(result.worker).toBeUndefined();
     expect(validFault(result.fault)).toBe(true);
     expect(result.fault[language]).toStartWith(expected.fault);
    }else expect(output[0]).toStartWith(expected.fault);
    expect(output[0]).toContain("Content store answered "+fixture.httpStatus);
   }
  }
  expect(reads.length).toBeGreaterThan(0);
  expect(reads.every(url=>url.includes(digest.hash))).toBe(true);
  const counters=cluster.server.scheduler.cumulative().scheduler!;
  expect(counters.failed).toBeGreaterThan(0);
  expect(counters.submitted).toBe(0);
  expect(counters.assigned).toBe(0);
  expect(counters.offloadRejected).toBe(0);
  expect(counters.refused).toBe(0);
 }finally{await cluster.stop();rmSync(root,{recursive:true,force:true});}
});

test("a worker policy status or an unrelated ErrorInfo cannot assert scheduler preparation",()=>{
 const marker=schedulerPreparationDetailV1("scheduler-preparation");
 const message="Preparing the action failed: CAS failure";
 expect(offloadPreparationOfStatusV1({code:fixture.rpcCode,message})).toBeUndefined();
 expect(offloadPreparationOfStatusV1({code:9,message,details:[marker]})).toBeUndefined();
 const value=encodeProtobufV1(REAPI_V1.errorInfo,{reason:"SCHEDULER_PREPARATION",domain:"unrelated.service"});
 expect(offloadPreparationOfStatusV1({code:fixture.rpcCode,message,details:[{...marker,value}]})).toBeUndefined();
});
