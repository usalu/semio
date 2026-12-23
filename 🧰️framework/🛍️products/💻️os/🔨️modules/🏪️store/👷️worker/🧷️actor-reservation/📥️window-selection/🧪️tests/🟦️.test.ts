import {createShardCommandIngressPages} from "@semio-tech/framework-actor/shard-client";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "../../../../../🔌️plugin/🪟️window/🫧️transient/📃️text-selection/🔣️.json";
import controlSchema from "../🧬️control/🔣️.json";
import actionSchema from "../../../../../🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json";
import {parseBrowserActorActionResultV1} from "@semio-tech/framework/browser-bundle/action-handoff";
import {WorkerWindowSelectionReceiverV1,confirmWindowSelectionAckV1} from "../🟦️.ts";

const payload={version:1,kind:"window-transient-text-selection",activationGeneration:"2",actionSequence:"3",operationId:"17",operationGeneration:"9",instanceId:0,documentGeneration:"6",windowId:"writer-2",windowKindId:"writer",generationBefore:"19",generationAfter:"20",selection:{start:"3",end:"9",splice:"7"}};
const request={kind:"browser-actor-action",scope:{spaceId:"s",documentId:"d"},verifiedSurfaceId:"v",appChannelVersion:27,activationGeneration:"2",instanceId:0,surfaceRevision:1,actionSequence:3,payload:{kind:"app-command",bytes:[1]},windowSelectionReceipt:{version:1}} as const;
const address={appId:"editor",windowKindId:"writer",windowId:"writer-2",actionId:"textSelect"};
const page=(body=payload)=>({lane:19,token:{receiver:0,operation:17n,generation:9n,sequence:2,attempt:1},payload:new TextEncoder().encode(JSON.stringify(body)),acknowledgement:{kind:"message",payload:{source:{tag:"shell",val:0},payload:[1]}}}) as any;
test("selection receiver binds negotiated child, action, original start, window and settled ACK",async()=>{
 const check=new Ajv({strict:false}).compile(schema);expect(check(payload)).toBe(true);const child={} as any,foreign={} as any;let live=true,allowed=true;const lease={browserActorWindowSelectionNegotiated:(_child:object,app:string,kind:string,action:string)=>allowed&&_child===child&&app===address.appId&&kind===address.windowKindId&&action===address.actionId};
 const owner=new WorkerWindowSelectionReceiverV1(lease as any,c=>live&&c===child);expect(owner.issue(child,request,address)).toBe(true);expect(owner.offer(child,page())).toBe(true);expect(owner.pending(child)).toBeNull();expect(owner.bindStarted(child,{operationId:"18",generation:"9"})).toBe(false);expect(owner.bindStarted(foreign,{operationId:"17",generation:"9"})).toBe(false);expect(owner.bindStarted(child,{operationId:"17",generation:"9"})).toBe(true);
 expect(owner.offer(child,page({...payload,windowId:"other"}))).toBe(false);expect(owner.offer(child,page({...payload,actionSequence:"4"}))).toBe(false);expect(owner.offer(foreign,page())).toBe(false);expect(owner.offer(child,page())).toBe(true);expect(owner.offer(child,page())).toBe(true);
 expect(await owner.settle(child,page(),async()=>false)).toBeNull();expect(owner.pending(child)).not.toBeNull();expect(await owner.settle(child,page(),async()=>true)).toEqual(payload);expect(owner.pending(child)).toBeNull();owner.close();expect(owner.offer(child,page())).toBe(false);
});

test("selection control confirms only exact native request, poll and release",async()=>{
 const phases:string[]=[];const turn=async(event:any)=>{phases.push(event.val.phase);return {commandIngress:{windowSelectionAck:{...event.val,result:1}}}};
 expect(await confirmWindowSelectionAckV1(page(),payload as any,()=>true,turn)).toBe(true);expect(phases).toEqual(["request","poll","release"]);
 expect(await confirmWindowSelectionAckV1(page(),payload as any,()=>true,async(event:any)=>({commandIngress:{windowSelectionAck:{...event.val,operation:18n,result:1}}}))).toBe(false);
 expect(await confirmWindowSelectionAckV1(page(),payload as any,()=>true,async(event:any)=>({commandIngress:{windowSelectionAck:{...event.val,result:2}}}))).toBe(false);
 expect(await confirmWindowSelectionAckV1(page(),payload as any,()=>false,turn)).toBe(false);
});

test("selection result is bounded and requires its accepted start",()=>{
 const result={kind:"browser-actor-action-result",scope:request.scope,verifiedSurfaceId:"v",appChannelVersion:27,activationGeneration:"2",instanceId:0,surfaceRevision:1,actionSequence:3,outcome:"guest-applied",mutationCount:0,commit:null,hostEffects:[],historyPatches:[],started:{operationId:"17",generation:"9"},windowSelectionReceipt:Array.from(page().payload)};
 const schema={...actionSchema,$ref:"#/definitions/result"};const check=new Ajv({strict:false}).compile(schema);expect(check(result)).toBe(true);expect(parseBrowserActorActionResultV1(result).windowSelectionReceipt).toEqual(result.windowSelectionReceipt);
 const missing={...result,started:undefined};delete (missing as any).started;expect(check(missing)).toBe(false);expect(()=>parseBrowserActorActionResultV1(missing)).toThrow();
});

test("control schema closes fields and bounds every decimal",()=>{const check=new Ajv({strict:false}).compile(controlSchema);const c={instance:0,activationGeneration:"2",actionSequence:"3",operation:"17",operationGeneration:"9",pageGeneration:"9",sequence:2,attempt:1,requestId:"3",phase:"request"};expect(check(c)).toBe(true);expect(check({...c,extra:1})).toBe(false);expect(check({...c,operation:"18446744073709551616"})).toBe(false);expect(check({...c,attempt:0})).toBe(false)});

test("selection demand is frozen on every action command page",()=>{const input={owner:0n,generation:2n,commandIndex:0,commandCount:1,instance:0,seq:3n,command:new Uint8Array(4097).fill(1)};expect(createShardCommandIngressPages(input).map(p=>p.cursor.metadata)).toEqual([0,0]);expect(createShardCommandIngressPages({...input,windowSelectionReceipt:true}).map(p=>p.cursor.metadata)).toEqual([2,2]);expect(()=>createShardCommandIngressPages({...input,windowSelectionReceipt:true,command:new Uint8Array([4])})).toThrow()});
