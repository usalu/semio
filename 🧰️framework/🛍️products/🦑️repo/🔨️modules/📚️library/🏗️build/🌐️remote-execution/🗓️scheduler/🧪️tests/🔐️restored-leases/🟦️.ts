/** 🔐️ Contract: an operation that a scheduler takes over from the process it replaces has its input lease taken again under the same name, renewed while it lives and ended when it ends, whether it was queued or executing, came back or not, and also when it ended before the lease was taken. */
import {createHash} from "node:crypto";
import {expect,test} from "bun:test";
import {encodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import type {RemoteExecutionDigestV1} from "../../../🟦️.ts";
import {RemoteExecutionSchedulerV1} from "../../🟦️.ts";

const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
const world=(stage:"QUEUED"|"EXECUTING",options:{lose?:"input"|"action";gate?:Promise<void>}={})=>{
 let now=1_000_000;const blobs=new Map<string,Uint8Array>(),leased:{lease:string|undefined;hashes:string[]}[]=[],released:{lease:string;hashes:string[]}[]=[];
 const put=(bytes:Uint8Array):RemoteExecutionDigestV1=>{const digest={hash:sha(bytes),size:bytes.length};blobs.set(digest.hash,bytes);return digest;},wire=(digest:RemoteExecutionDigestV1)=>({hash:digest.hash,size_bytes:digest.size});
 const file=put(new TextEncoder().encode("source")),root=put(encodeProtobufV1(REAPI_V1.directory,{files:[{name:"a",digest:wire(file)}],directories:[]})),command=put(encodeProtobufV1(REAPI_V1.command,{arguments:["/bin/true"],platform:{properties:[]}})),action=put(encodeProtobufV1(REAPI_V1.action,{command_digest:wire(command),input_root_digest:wire(root)})),all=new Set([file,root,command,action].map(digest=>digest.hash));
 if(options.lose!==undefined)blobs.delete(options.lose==="input"?file.hash:action.hash);
 const content={async has(_:string,hash:string){return blobs.has(hash);},async missing(_:string,digests:readonly RemoteExecutionDigestV1[],_signal?:AbortSignal,lease?:string){leased.push({lease,hashes:digests.map(digest=>digest.hash)});return digests.filter(digest=>!blobs.has(digest.hash));},async read(_:string,digest:RemoteExecutionDigestV1){await options.gate;return blobs.get(digest.hash);},async stream(){return undefined;},async write(){},async readActionResult(){return undefined;},async writeActionResult(){},async release(_:string,hashes:readonly string[],lease:string){released.push({lease,hashes:[...hashes]});}} as unknown as RemoteExecutionContentV1;
 const scheduler=new RemoteExecutionSchedulerV1({content,unmatchedSeconds:6000,lingerSeconds:30,leaseSeconds:10,maximumAttempts:3,defaultActionSeconds:60,maximumActionSeconds:6000,maximumQueued:100,heartbeatSeconds:2,pollSeconds:5,loadExpireSeconds:15,refusalCooldownSeconds:2,inputLeaseRenewSeconds:600,resumeGraceSeconds:60,cache:{url:"http://c",relative:false},language:"none",sweepMilliseconds:0,now:()=>now,restore:[{id:"operation-1",instance:"main",action,platform:[],timeoutSeconds:6000,stage,attempt:1,failures:0,offload:false,...stage==="EXECUTING"?{worker:{name:"home",origin:"o-home"},runningMilliseconds:5}:{}}] as never});
 return{scheduler,leased,released,all,beat:async(seconds=0)=>{now+=seconds*1000;scheduler.sweep();await Bun.sleep(5);}};
};

for(const stage of ["QUEUED","EXECUTING"] as const)test(`a restored ${stage} operation takes its lease again once, renews it after the period and ends it with the operation`,async()=>{
 const {scheduler,leased,released,all,beat}=world(stage);
 try{
  await beat();expect(leased.map(row=>row.lease)).toEqual(["input:op-operation-1"]);expect(new Set(leased[0]!.hashes)).toEqual(all);
  await beat();expect(leased).toHaveLength(1);
  await beat(5);expect(released).toEqual([]);
  scheduler.abort("operation-1");
  expect(released.map(row=>row.lease)).toEqual(["input:op-operation-1"]);expect(new Set(released[0]!.hashes)).toEqual(all);
  await beat();expect(leased).toHaveLength(1);
 }finally{scheduler.close();}
});

test("a lease that is taken again is renewed when its period is over",async()=>{
 const {scheduler,leased,beat}=world("QUEUED");
 try{await beat();await beat(599);expect(leased).toHaveLength(1);await beat(2);expect(leased.map(row=>row.lease)).toEqual(["input:op-operation-1","input:op-operation-1"]);}finally{scheduler.close();}
});

test("an operation that ends before or while its lease is taken again leaves none behind",async()=>{
 const before=world("QUEUED");
 try{before.scheduler.abort("operation-1");expect(before.released).toEqual([]);await before.beat();expect(before.released).toHaveLength(1);await before.beat(700);expect(before.leased).toHaveLength(1);}finally{before.scheduler.close();}
 const gate=Promise.withResolvers<void>(),during=world("EXECUTING",{gate:gate.promise});
 try{await during.beat();during.scheduler.abort("operation-1");expect(during.released).toEqual([]);gate.resolve();await Bun.sleep(5);expect(during.leased).toHaveLength(1);expect(during.released).toHaveLength(1);}finally{during.scheduler.close();}
});

for(const lose of ["input","action"] as const)test(`a restored queued operation whose ${lose} the store lost is answered at once instead of waiting for a worker`,async()=>{
 const {scheduler,released,beat}=world("QUEUED",{lose});
 try{expect(scheduler.status().queued).toBe(1);await beat();expect(scheduler.status().queued).toBe(0);expect(released).toHaveLength(lose==="input"?1:0);}finally{scheduler.close();}
});
