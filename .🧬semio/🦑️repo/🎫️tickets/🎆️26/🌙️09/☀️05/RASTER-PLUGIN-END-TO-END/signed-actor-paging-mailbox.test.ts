import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import Ajv from "ajv";
import schema from "./signed-actor-paging.schema.json";
const {encodeBackboneWorkerRequest,decodeBackboneWorkerRequest}=await import(resolve(process.cwd(),"🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts"));
const validate=new Ajv({strict:true}).compile(schema);
const port=(message:unknown):any=>decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(message as never));
const pagePort=(message:unknown):any=>{const frame=port(message);if(!validate(frame))throw Error("mock page schema");return frame};
import {BrowserActorActionMailboxV1} from "@semio-tech/framework/browser-bundle/action-handoff/requests";
import {BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION} from "@semio-tech/framework/browser-bundle/action-handoff";
import {CandidatePagedCommand,type Owner} from "./signed-actor-paging-candidate";

const base={scope:{spaceId:"space-a",documentId:"doc-a"},verifiedSurfaceId:"raster-editor",appChannelVersion:BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION,activationGeneration:"1",instanceId:0,surfaceRevision:1};
const invocation=(commandId:string)=>({address:{owner:{app:{pluginId:"raster",appId:"s.raster.raster@1/*#editor"}},commandId},arguments:{}});
const view={};
const done=(request:any)=>({kind:"browser-actor-action-result",scope:request.scope,verifiedSurfaceId:request.verifiedSurfaceId,appChannelVersion:request.appChannelVersion,activationGeneration:request.activationGeneration,instanceId:request.instanceId,surfaceRevision:request.surfaceRevision,actionSequence:request.actionSequence,outcome:"guest-applied",mutationCount:0,commit:null,hostEffects:[],historyPatches:[]});
const pause=()=>new Promise<void>(resolve=>setTimeout(resolve,0));

test("actual mailbox keeps a later Undo behind the mock paging transport until Finish",async()=>{
 const bytes=Uint8Array.from({length:351470},(_,i)=>(i*31+17)&255),hash=createHash("sha256").update(bytes).digest("hex"),sent:number[]=[];
 let release!:()=>void;const gate=new Promise<void>(resolve=>{release=resolve});let worker:Promise<void>|undefined;
 const receiver=new CandidatePagedCommand();let mailbox:BrowserActorActionMailboxV1;
 mailbox=new BrowserActorActionMailboxV1(request=>{
  request=port({...request,clientInstanceId:"11111111-1111-4111-8111-111111111111"});
  sent.push(request.actionSequence);
  if(request.actionSequence!==1){mailbox.settle(done(request));return}
  worker=(async()=>{
   const owner:Owner={scope:request.scope,verifiedSurfaceId:request.verifiedSurfaceId,appChannelVersion:request.appChannelVersion,activationGeneration:request.activationGeneration,instanceId:request.instanceId,surfaceRevision:request.surfaceRevision,actionSequence:request.actionSequence,clientInstanceId:"11111111-1111-4111-8111-111111111111"};
   const begin=pagePort({kind:"begin",owner,totalBytes:bytes.length});receiver.begin(begin.owner,begin.totalBytes);const head=pagePort({kind:"page",owner,offset:0,bytes:Array.from(bytes.subarray(0,4096))});receiver.page(head.owner,head.offset,head.bytes);await gate;
   for(let p=4096;p<bytes.length;p+=4096){const page=pagePort({kind:"page",owner,offset:p,bytes:Array.from(bytes.subarray(p,p+4096))});receiver.page(page.owner,page.offset,page.bytes);}
   const finish=pagePort({kind:"finish",owner,sha256:hash});expect(receiver.finish(finish.owner,finish.sha256)).toEqual(bytes);expect(mailbox.settle(done(request))).toBe(true);
  })();
 },1000);
 const first=mailbox.dispatchCommand(base,invocation("paste") as never,view as never),second=mailbox.dispatchCommand(base,invocation("undo") as never,view as never);
 await pause();expect(sent).toEqual([1]);expect(mailbox.pending()).toBe(2);release();await first;await second;await worker;
 expect(sent).toEqual([1,2]);expect(mailbox.pending()).toBe(0);
});

test("actual mailbox timeout currently advances FIFO without notifying a pending page owner",async()=>{
 const sent:number[]=[];let mailbox:BrowserActorActionMailboxV1,owner:Owner|undefined;const receiver=new CandidatePagedCommand();
 mailbox=new BrowserActorActionMailboxV1(request=>{sent.push(request.actionSequence);if(request.actionSequence===1){owner={...request,clientInstanceId:"11111111-1111-4111-8111-111111111111"};receiver.begin(owner,8192);receiver.page(owner,0,Array(4096).fill(1));}else mailbox.settle(done(request));},20);
 const first=mailbox.dispatchCommand(base,invocation("paste") as never,view as never),rejection=expect(first).rejects.toThrow("completion unconfirmed"),second=mailbox.dispatchCommand(base,invocation("undo") as never,view as never);
 await rejection;await second;expect(sent).toEqual([1,2]);expect(receiver.pendingBytes()).toBe(4096);receiver.abort(owner!);expect(receiver.pendingBytes()).toBe(0);
});
