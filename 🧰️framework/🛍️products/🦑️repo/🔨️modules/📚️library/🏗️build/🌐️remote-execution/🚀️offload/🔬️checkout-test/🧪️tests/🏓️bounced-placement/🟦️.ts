/** 🏓️ Contract: a test file the scheduler keeps handing back to the queue (its stage returns from EXECUTING to QUEUED) is given up after `wait.maximumRequeues` bounces and runs here, and a fleet that had no headroom a moment ago is not asked again by the next test file for `wait.saturatedSeconds`, however many commands ask.
 * @see ../../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {offloadCheckoutTestV1} from "../../🔌️client/🟦️.ts";
import {checkoutTestGateV1,checkoutTestSaturatedV1,recordCheckoutTestSaturationV1} from "../../🚦️gate/🟦️.ts";
import {CHECKOUT_TEST_POLICY_V1} from "../../📐️policy/🟦️.ts";
import type {OffloadSessionV1} from "../../../🟦️.ts";
import {executeOffloadV1,type OffloadStageV1} from "../../../🔌️client/🟦️.ts";
import {startGrpcServerV1} from "../../../../📡️wire/🚪️grpc/🟦️.ts";
import {encodeProtobufV1,REAPI_V1} from "../../../../📡️wire/📦️protobuf/🟦️.ts";
import {remoteExecutionOperationV1} from "../../../../🖥️server/🟦️.ts";

const replica=(peers:readonly string[])=>({origin:"g1-server",cut:async()=>({"g1-server":{segment:1,bytes:1}}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>"a".repeat(64),peers:async()=>peers}) as never;
const session:OffloadSessionV1={endpoint:"http://x",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined};
const built=async()=>({digest:{hash:"b".repeat(64),size:1},release:async()=>undefined,repair:async()=>undefined}) as never;
const scratch=(run:(directory:string)=>Promise<void>)=>async()=>{const directory=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"checkout-bounce-")));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};

test("a file handed back to the queue more often than the policy allows runs here at once instead of waiting out its running budget",scratch(async directory=>{
 const limit=CHECKOUT_TEST_POLICY_V1.wait.maximumRequeues,stages:OffloadStageV1[]=[];
 let aborted=false;
 const execute=(async(input:{signal:AbortSignal;onStage:(stage:OffloadStageV1)=>void})=>{
  input.signal.addEventListener("abort",()=>{aborted=true;},{once:true});
  for(let round=0;round<limit+3&&!input.signal.aborted;round++){input.onStage("QUEUED");if(input.signal.aborted)break;input.onStage("EXECUTING");}
  input.onStage("QUEUED");
  return input.signal.aborted?{kind:"declined",reason:"cancelled",detail:""}:{kind:"declined",reason:"queue-timeout",detail:"never aborted"};
 }) as never;
 const outcome=await offloadCheckoutTestV1({root:directory,memoRoot:directory,environment:{},file:"lib/a.test.ts",budgetSeconds:1000,language:"en",retryMilliseconds:0,onStage:stage=>stages.push(stage),ports:{replica:replica(["g1-m09"]),openSession:async()=>session,ship:built as never,execute}});
 expect(outcome).toMatchObject({kind:"local",reason:"no-idle-machine"});
 expect((outcome as {detail?:string}).detail,"without a stated reason the text invents none").toContain("no machine stated a reason");
 expect(aborted).toBe(true);
 expect(stages.filter(stage=>stage==="EXECUTING").length).toBe(limit+1);
}));

test("the text of a bounced file names every machine that refused it with its last reason, in both languages",scratch(async directory=>{
 const refused=(worker:string,predicate:string)=>({stage:"refused",predicate,momentary:true,worker});
 const execute=(async(input:{signal:AbortSignal;onStage:(stage:OffloadStageV1,refusals:readonly unknown[])=>void})=>{
  const seen=[[],[refused("g1-m17","memory")],[refused("g1-m17","implementation-behind"),refused("g1-m08","replica-behind")]];
  for(let round=0;!input.signal.aborted&&round<20;round++){input.onStage("QUEUED",seen[Math.min(round,2)]!);if(!input.signal.aborted)input.onStage("EXECUTING",[]);}
  return {kind:"declined",reason:"cancelled",detail:""};
 }) as never;
 const outcome=await offloadCheckoutTestV1({root:directory,memoRoot:directory,environment:{},file:"lib/a.test.ts",budgetSeconds:1000,language:"en",retryMilliseconds:0,ports:{replica:replica(["g1-m09"]),openSession:async()=>session,ship:built as never,execute}});
 const detail=(outcome as {detail?:string}).detail;
 expect(detail).toContain("last reason per machine: g1-m17 implementation-behind, g1-m08 replica-behind");
 expect(detail).toContain("letzter Grund je Rechner: g1-m17 implementation-behind, g1-m08 replica-behind");
}));

test("the client hands every stage over together with the reasons the scheduler stated on the wire",async()=>{
 const action={hash:"b".repeat(64),size:1},refusal={stage:"refused",predicate:"implementation-behind",momentary:true,worker:"g1-m17"} as const,heard:[OffloadStageV1,readonly string[]][]=[];
 const row=(stage:"QUEUED"|"EXECUTING"|"COMPLETED",more:object={})=>remoteExecutionOperationV1({name:"operations/test",instance:"main",action,stage,...more} as never);
 const server=await startGrpcServerV1({host:"127.0.0.1",port:0,handlers:{"build.bazel.remote.execution.v2.Execution/Execute":async function*(){yield row("QUEUED");yield row("EXECUTING");yield row("QUEUED",{refusals:[refusal]});yield row("COMPLETED",{outcome:{status:{code:0,message:""},actionResult:encodeProtobufV1(REAPI_V1.actionResult,{exit_code:0}),cached:false,worker:"g1-m09"}});}}});
 try{
  await executeOffloadV1({endpoint:server.url,token:undefined,instance:"main",action:{hash:action.hash,size_bytes:1},onStage:(stage,refusals)=>heard.push([stage,(refusals??[]).map(value=>`${value.worker} ${value.predicate}`)])});
 }finally{await server.stop();}
 expect(heard.slice(0,3)).toEqual([["QUEUED",[]],["EXECUTING",[]],["QUEUED",["g1-m17 implementation-behind"]]]);
});

test("a file that is placed once and runs is not interrupted by the requeue limit",scratch(async directory=>{
 let aborted=false;
 const execute=(async(input:{signal:AbortSignal;onStage:(stage:OffloadStageV1)=>void})=>{
  input.signal.addEventListener("abort",()=>{aborted=true;},{once:true});
  input.onStage("QUEUED");input.onStage("EXECUTING");
  return {kind:"declined",reason:"queue-timeout",detail:"ended"};
 }) as never;
 await offloadCheckoutTestV1({root:directory,memoRoot:directory,environment:{},file:"lib/a.test.ts",budgetSeconds:10,language:"en",retryMilliseconds:0,ports:{replica:replica(["g1-m09"]),openSession:async()=>session,ship:built as never,execute}});
 expect(aborted).toBe(false);
}));

test("a saturated fleet keeps every file here for the declared seconds and is asked again afterwards",scratch(async directory=>{
 const rule=CHECKOUT_TEST_POLICY_V1.wait,now=1_000_000;
 expect(checkoutTestSaturatedV1(directory,now)).toBe(false);
 recordCheckoutTestSaturationV1(directory,now);
 expect(checkoutTestSaturatedV1(directory,now+rule.saturatedSeconds*1000-1)).toBe(true);
 expect(checkoutTestSaturatedV1(directory,now+rule.saturatedSeconds*1000)).toBe(false);
 expect(checkoutTestSaturatedV1(directory,now-1)).toBe(false);
 let asked=0;
 const gate=(saturated:boolean)=>checkoutTestGateV1({mode:"always",host:async()=>"wait",idle:async()=>{asked++;return 3;},saturated:()=>saturated});
 expect(await gate(true)).toEqual({offload:false,reason:"fleet-saturated"});
 expect(asked).toBe(0);
 expect(await gate(false)).toMatchObject({offload:true});
 expect(await checkoutTestGateV1({mode:"never",host:async()=>"admit",idle:async()=>1,saturated:()=>true})).toEqual({offload:false,reason:"never"});
}));
