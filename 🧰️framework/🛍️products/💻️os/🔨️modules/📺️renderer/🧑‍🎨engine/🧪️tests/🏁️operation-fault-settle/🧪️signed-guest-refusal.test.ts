const bunTestModule = "bun:test";
const { expect, test } = await (process.versions.bun ? import(/* @vite-ignore */ bunTestModule) : import("vitest"));
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import {BrowserActorActionMailboxV1} from "@semio-tech/framework/browser-bundle/action-handoff/requests";
import {syncShellLabelLocale} from "../../🧱️elements/🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import {dispatchDirectBrowserActorAction} from "../../🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const base=JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧪️tests/🧫️fixtures/🔣️.json", "utf8"));
const schema=JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json", "utf8"));
const {kind,payload,actionSequence,...owner}=base.request;

async function exercise(reason:string,origin="gesture",propagate=false,forged=false){
 let sent:any;const notices:string[]=[];const mailbox=new BrowserActorActionMailboxV1(request=>{sent=request});
 const action=dispatchDirectBrowserActorAction({
  dispatchDirectBrowserActorCommand:async()=>{
   if(forged)throw new Error(reason);
   const promise=mailbox.dispatchCommand(owner,base.actionInvocation,base.commandViewState);
   const result={...base.rejected,scope:sent.scope,verifiedSurfaceId:sent.verifiedSurfaceId,appChannelVersion:sent.appChannelVersion,activationGeneration:sent.activationGeneration,instanceId:sent.instanceId,surfaceRevision:sent.surfaceRevision,actionSequence:sent.actionSequence,reason};
   expect(new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/result"})(result)).toBe(true);
   expect(mailbox.settle({...result,activationGeneration:"42"})).toBe(false);
   expect(mailbox.settle({...result,actionSequence:result.actionSequence+1})).toBe(false);
   expect(mailbox.settle(result)).toBe(true);
   return promise;
  },
  uiTerminologyRef:{current:"native"},directBrowserActor:{},targetSession:{pluginId:"x",instanceId:1,app:{id:"editor",windowKinds:[],faultNotices:[{code:"sample.frame.invalid",label:{native:{en:"Frame invalid",de:"Rahmen ungültig"},reuse:{en:"Frame invalid",de:"Rahmen ungültig"}}}]},viewState:{}},dispatchViewState:{},action:{controllerId:"c",action:"paintStroke",commandAddress:base.actionInvocation.address},dispatchExtraInstances:[],dispatchWindowId:undefined,inputSeq:1,inputOrigin:origin,applied:()=>({kind:"applied"}),refuse:(reason:string,detail:string)=>({kind:"refused",reason,detail}),refusalReasonForError:(error:Error)=>({reason:/queue full/.test(error.message)?"queue-full":"dispatch-failed",detail:error.message}),core:{showTransientNotice(text:string){notices.push(text)}},propagateFailure:propagate,
 } as never);
 try{return {outcome:await action,notices}}finally{mailbox.close("done")}
}

test("signed actor guest faults retain exact owner, classification and notice policy",async()=>{
 syncShellLabelLocale("en");
 const guest=await exercise(fixture.signedGuest.reason);
 expect(guest.outcome).toEqual({kind:"refused",reason:"dispatch-failed",detail:fixture.signedGuest.detail});expect(guest.notices).toHaveLength(0);
 for(const row of fixture.origins)expect((await exercise(fixture.signedGuest.reason,row.origin)).notices).toEqual(row.notice?["Frame invalid"]:[]);
 syncShellLabelLocale("de");expect((await exercise(fixture.signedGuest.reason,"user")).notices).toEqual(["Rahmen ungültig"]);syncShellLabelLocale("en");
 expect((await exercise(fixture.signedGuest.reason,"gesture",true)).outcome).toEqual({kind:"refused",reason:"dispatch-failed",detail:fixture.signedGuest.detail});
 const forged=await exercise(fixture.signedGuest.reason,"user",false,true);expect(forged.outcome.detail).toBe(fixture.signedGuest.reason);expect(forged.notices).toHaveLength(0);
 expect((await exercise(fixture.signedGuest.transport,"gesture",false,true)).outcome.reason).toBe("queue-full");
 expect((await exercise(fixture.signedGuest.transport)).outcome.reason).toBe("queue-full");
});

test("signed actor Paint2D task waits for its exact terminal and cancels its admitted generation", async () => {
 const {cancelOperationTaskV1,operationTasksSnapshotV1}=await import("../../🧱️elements/🏛️ShellHost/🏁️operation-settle/🧵️tasks/🟦️.ts");
 let sent:any; let cancelled:any; let finished=false; const mailbox=new BrowserActorActionMailboxV1(request=>{sent=request});
 const action=dispatchDirectBrowserActorAction({
  dispatchDirectBrowserActorCommand:async(_actor:unknown,_invocation:unknown,_view:unknown,_seq:unknown,observe:boolean)=>{
   const promise=mailbox.dispatchCommand(owner,base.actionInvocation,base.commandViewState,observe);
   expect(mailbox.settle({...base.acknowledged,scope:sent.scope,verifiedSurfaceId:sent.verifiedSurfaceId,appChannelVersion:sent.appChannelVersion,activationGeneration:sent.activationGeneration,instanceId:sent.instanceId,surfaceRevision:sent.surfaceRevision,actionSequence:sent.actionSequence,commit:null,started:{operationId:"17",generation:"4"}})).toBe(true);
   return promise;
  },
  uiTerminologyRef:{current:"native"},directBrowserActor:{retained:{actions:mailbox}},targetSession:{pluginId:"x",instanceId:1,app:{id:"editor",windowKinds:[]},viewState:{}},dispatchViewState:{},action:{controllerId:"c",action:"paintStroke",commandAddress:base.actionInvocation.address},dispatchExtraInstances:[],dispatchWindowId:undefined,inputSeq:1,inputOrigin:"user",applied:(commit:unknown)=>({kind:"applied",commit}),refuse:(reason:string)=>({kind:"refused",reason}),refusalReasonForError:(error:Error)=>({reason:"dispatch-failed",detail:error.message}),core:{showTransientNotice(){}},propagateFailure:false,
  operationLifecycle:{lifecycle:{taskTitle:"Paint image",started(){}},current:()=>true,cancel:async(operation:unknown)=>{cancelled=operation;return {kind:"applied"}}},
 } as never).then(value=>{finished=true;return value});
 try {
  await new Promise(resolve=>setTimeout(resolve,350));
  const task=operationTasksSnapshotV1().find(row=>row.title==="Paint image");
  expect(task).toBeDefined(); expect(task!.actionId).toBe("paintStroke"); expect(finished).toBe(false); expect(cancelOperationTaskV1(task!.id)).toBe(true);
  await Promise.resolve(); expect(cancelled).toMatchObject({operationId:"17",generation:"4",operation:17n,generationValue:4n});
  const terminal={kind:"browser-actor-operation-completion",scope:sent.scope,verifiedSurfaceId:sent.verifiedSurfaceId,appChannelVersion:sent.appChannelVersion,activationGeneration:sent.activationGeneration,instanceId:sent.instanceId,surfaceRevision:sent.surfaceRevision,actionSequence:sent.actionSequence,started:{operationId:"17",generation:"4"}};
  expect(mailbox.acceptOperationCompletion({...terminal,started:{operationId:"17",generation:"5"}})).toBe(false);
  expect(finished).toBe(false); expect(mailbox.acceptOperationCompletion(terminal)).toBe(true);
  expect(await action).toEqual({kind:"applied",commit:undefined});
  expect(operationTasksSnapshotV1().some(row=>row.id===task!.id)).toBe(false);
 } finally { mailbox.close("done"); }
});

test("signed actor completion cannot apply after its effect owner retires", async () => {
 let sent:any; let current=true; const mailbox=new BrowserActorActionMailboxV1(request=>{sent=request});
 const action=dispatchDirectBrowserActorAction({
  dispatchDirectBrowserActorCommand:async(_actor:unknown,_invocation:unknown,_view:unknown,_seq:unknown,observe:boolean)=>{
   const promise=mailbox.dispatchCommand(owner,base.actionInvocation,base.commandViewState,observe);
   expect(mailbox.settle({...base.acknowledged,scope:sent.scope,verifiedSurfaceId:sent.verifiedSurfaceId,appChannelVersion:sent.appChannelVersion,activationGeneration:sent.activationGeneration,instanceId:sent.instanceId,surfaceRevision:sent.surfaceRevision,actionSequence:sent.actionSequence,commit:null,started:{operationId:"17",generation:"4"}})).toBe(true);
   return promise;
  },
  uiTerminologyRef:{current:"native"},directBrowserActor:{retained:{actions:mailbox}},targetSession:{pluginId:"x",instanceId:1,app:{id:"editor",windowKinds:[]},viewState:{}},dispatchViewState:{},action:{controllerId:"c",action:"paintStroke",commandAddress:base.actionInvocation.address},dispatchExtraInstances:[],dispatchWindowId:undefined,inputSeq:1,inputOrigin:"user",applied:()=>({kind:"applied"}),refuse:(reason:string)=>({kind:"refused",reason}),refusalReasonForError:(error:Error)=>({reason:"dispatch-failed",detail:error.message}),core:{showTransientNotice(){}},propagateFailure:false,
  operationLifecycle:{lifecycle:{taskTitle:"Retired paint",started(){}},current:()=>current,cancel:async()=>({kind:"applied"})},
 } as never);
 try {
  await new Promise(resolve=>setTimeout(resolve,0)); current=false;
  expect(mailbox.acceptOperationCompletion({kind:"browser-actor-operation-completion",scope:sent.scope,verifiedSurfaceId:sent.verifiedSurfaceId,appChannelVersion:sent.appChannelVersion,activationGeneration:sent.activationGeneration,instanceId:sent.instanceId,surfaceRevision:sent.surfaceRevision,actionSequence:sent.actionSequence,started:{operationId:"17",generation:"4"}})).toBe(true);
  expect(await action).toEqual({kind:"refused",reason:"owner-mismatch"});
 } finally { mailbox.close("done"); }
});
