import {test,expect,describe,it, mock} from "bun:test";
import {shardClientTestDependenciesV1} from "@semio-tech/framework-actor/shard-client";
import {createSpawnedJobDriver} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts";
import {createShardClientSettlementTestKit} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧪️shardclient-reserved-response-settlement/🧰️settlement-test-kit/🟦️.ts";
test("issued client activation binds every job request and rejects forged or retired leases",async()=>{
 const kit=createShardClientSettlementTestKit({test,expect,describe,it,vi:mock} as never,shardClientTestDependenciesV1(),{directory:import.meta.dir,url:import.meta.url});
 const {client,workers}=kit.harness(1);await kit.activateActor(client,workers,"a");const activation=client.captureActorActivation("a"),worker=workers[0]!;
 for(const kind of ["startJob","stepJob","cancelJob"] as const){
  const request=kind==="startJob"?client.startJob(activation,1n,"kind",new Uint8Array()):kind==="stepJob"?client.stepJob(activation,1n,{fuel:1n,deadlineMs:1}):client.cancelJob(activation,1n);
  const message=worker.sent.at(-1) as any;expect(message.kind).toBe(kind);expect(message.actorId).toBe("a");expect(message.activationGeneration).toBe(activation.activationGeneration);
  worker.deliver({kind:"result",requestId:message.requestId,ok:true,value:kind==="stepJob"?{status:"running"}:undefined} as never);await request;
 }
 await expect(client.cancelJob({actorId:"a",activationGeneration:activation.activationGeneration,assertActive:()=>{}} as never,1n)).rejects.toThrow("activation-mismatch");
 client.dispose("a");await kit.activateActor(client,workers,"a");const replacement=client.captureActorActivation("a");expect(replacement.activationGeneration).not.toBe(activation.activationGeneration);const count=worker.sent.length;await expect(client.cancelJob(activation,1n)).rejects.toThrow();expect(worker.sent.length).toBe(count);client.disposeAll();
});

test("renderer routes cancellation through its exact submitting activation",async()=>{
 const kit=createShardClientSettlementTestKit({test,expect,describe,it,vi:mock} as never,shardClientTestDependenciesV1(),{directory:import.meta.dir,url:import.meta.url});
 const {client,workers}=kit.harness(1);await kit.activateActor(client,workers,"actor");const activation=client.captureActorActivation("actor"),worker=workers[0]!;const errors:unknown[]=[];
 const scope={pluginId:"p",shardClient:client,state:{disposing:false},closingInstances:new Set(),actorIdByInstance:new Map([[1,"actor"]]),documentBindings:new Map(),turnOutcomes:{push:(value:unknown)=>errors.push(value)},unsolicitedHostEffects:{publish:()=>{}}};
 const driver=createSpawnedJobDriver(scope as never,{requireActorId:()=>"actor",submitTurn:()=>{}} as never,{} as never,{drainTypedOperations:async()=>{}});
 driver.routeHostEffects(1,[{tag:"spawn-job",val:{job:4n,kind:"fixture",input:[]}}] as never,undefined,"command",activation);
 const wait=async(kind:string,after:number)=>{for(let n=0;n<100;n++){const found=worker.sent.slice(after).findIndex((v:any)=>v.kind===kind);if(found>=0)return after+found;await new Promise(r=>setTimeout(r,0))}throw Error("missing "+kind)};
 let index=await wait("startJob",0),message=worker.sent[index] as any;expect(message.activationGeneration).toBe(activation.activationGeneration);worker.deliver({kind:"result",requestId:message.requestId,ok:true,value:undefined} as never);
 index=await wait("stepJob",index+1);driver.routeHostEffects(1,[{tag:"cancel-job",val:{job:4n}}] as never,undefined,"command",activation);
 message=worker.sent[index] as any;worker.deliver({kind:"result",requestId:message.requestId,ok:true,value:{status:"running"}} as never);
 index=await wait("cancelJob",index+1);message=worker.sent[index] as any;expect(message.activationGeneration).toBe(activation.activationGeneration);worker.deliver({kind:"result",requestId:message.requestId,ok:true,value:undefined} as never);
 client.dispose("actor");await kit.activateActor(client,workers,"actor");expect(()=>driver.routeHostEffects(1,[{tag:"cancel-job",val:{job:4n}}] as never,undefined,"command",activation)).toThrow();scope.state.disposing=true;client.disposeAll();
});
