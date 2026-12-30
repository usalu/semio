import {expect,test} from "bun:test";
import Ajv from "ajv";
import deadlineVectors from "./deadline-vectors.json" with {type:"json"};
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {offloadCheckoutTestV1} from "../../🔌️client/🟦️.ts";
import {OFFLOAD_POLICY_V1,offloadQueueWaitMillisecondsV1} from "../../../📐️policy/🟦️.ts";
import {rustFleetPortV1} from "../../../../../🦀️rust-change/🚦️gate/🟦️.ts";
import type {OffloadSessionV1} from "../../../🟦️.ts";

const replica=(peers:readonly string[])=>({origin:"g1-server",cut:async()=>({"g1-server":{segment:1,bytes:1}}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>"a".repeat(64),peers:async()=>peers}) as never;
const session:OffloadSessionV1={endpoint:"http://x",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined};
const scratch=(run:(directory:string)=>Promise<void>)=>async()=>{const directory=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"checkout-queued-")));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const built=async()=>({digest:{hash:"b".repeat(64),size:1},release:async()=>undefined,repair:async()=>undefined}) as never;
const offload=OFFLOAD_POLICY_V1.property;

test("a queued gate asks the scheduler to queue it and waits the adaptive queue wait instead of the 8 s immediate window; an unqueued file keeps if-idle",scratch(async directory=>{
 const seen:{value:string;queue:number|undefined;waiting:number|undefined;execute:number;deadline:number}[]=[];
 const ask=(queue:boolean)=>offloadCheckoutTestV1({root:directory,memoRoot:directory,environment:{},file:"lib/a.ts",overlay:{value:{entries:[{path:"lib/a.ts",op:"write",base:"a".repeat(64),after:"a".repeat(64)}],gate:{kind:"cargo",paths:["Cargo.toml"]}},bytes:new Map()},budgetSeconds:60,language:"en",queue,ports:{replica:replica(["g1-m09"]),openSession:async()=>session,ship:(async(input:{platform:readonly {name:string;value:string}[]})=>{seen.push({value:input.platform.find(row=>row.name===offload.offload)!.value,queue:undefined,waiting:undefined,execute:0,deadline:0});return built();}) as never,execute:(async(input:{queueMilliseconds?:number;waitingMilliseconds?:number;executeMilliseconds:number;deadlineMilliseconds:number})=>{const row=seen[seen.length-1]!;seen[seen.length-1]={...row,queue:input.queueMilliseconds,waiting:input.waitingMilliseconds,execute:input.executeMilliseconds,deadline:input.deadlineMilliseconds};return {kind:"declined",reason:"queue-timeout",detail:"connect"};}) as never}});
 expect(await ask(false)).toMatchObject({kind:"local",reason:"queue-timeout"});
 const plain=seen.splice(0)[0]!;
 expect(await ask(true)).toMatchObject({kind:"local",reason:"queue-timeout"});
 const queued=seen[0]!,wait=offloadQueueWaitMillisecondsV1(undefined);
 expect(plain).toMatchObject({value:offload.offloadValue,queue:undefined});
 expect(queued).toMatchObject({value:offload.queueValue,queue:wait});
 const valid=new Ajv().compile({type:"object",required:["queued","unqueued"],properties:{queued:{type:"object",required:["hasWait"],properties:{hasWait:{const:true}}},unqueued:{type:"object",required:["hasWait"],properties:{hasWait:{const:false}}}}});
 expect(valid(deadlineVectors)).toBe(true);
 expect(plain.waiting!==undefined).toBe(deadlineVectors.unqueued.hasWait);expect(queued.waiting!==undefined).toBe(deadlineVectors.queued.hasWait);expect(queued.waiting).toBe(wait);
 expect(queued.execute-plain.execute).toBe(wait);expect(queued.deadline-plain.deadline).toBe(wait);
 expect(wait).toBeGreaterThan(OFFLOAD_POLICY_V1.timeouts.queueMilliseconds);
}));

test("the Rust gate fleet port asks the offload for a queued run, so a busy fleet queues its groups like units",scratch(async directory=>{
 const asked:{queue?:boolean}[]=[];
 const port=rustFleetPortV1(directory,{},{directories:new Map([["a","a"]]),byDirectory:new Map(),dependencies:new Map(),reverse:new Map(),workspaces:new Map(),owners:new Map()} as never,{offload:(async(input:{queue?:boolean})=>{asked.push(input);return {kind:"local",reason:"queue-timeout",detail:"connect"};}) as never});
 const outcome=await port({group:{id:0,crates:["a"],jobs:1,workspace:"Cargo.toml"},phase:"check",changeset:{stage:{version:1,id:"s",lane:"L",title:"t",bases:{},deletes:[]},entries:[],bytes:new Map()} as never,language:"en"});
 expect(outcome).toEqual({kind:"unavailable",reason:"queue-timeout",detail:"connect"});
 expect(asked[0]!.queue).toBe(true);
}));
