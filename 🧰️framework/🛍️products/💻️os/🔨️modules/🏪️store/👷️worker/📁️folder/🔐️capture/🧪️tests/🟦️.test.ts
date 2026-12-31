import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {newArtifactState} from "../../../♻️artifact-lifecycle/🟦️.ts";
import {setWorkerPostTestSink} from "../../../🧾️document-state/🟦️.ts";
import {afterFolderCaptureRetirementV1,createFolderArchiveCustodyV1,trackSealingEdit} from "../../✍️write/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️.json" with {type:"json"};

test("closing during a pending seal retires before refusing preparation",async()=>{
 const binding={kind:"folder",dataClass:"persistedLocalOnly",path:"/tmp/retirement-seal"} as const;
 const channel=new BroadcastChannel(`capture-seal-${crypto.randomUUID()}`);
 const state=newArtifactState({documentId:"d",schema:"test.document",actor:"a",bindings:[binding],watchExternal:false} as never,"capture-seal",channel,"client");
 let finish!:(rows:never[])=>void;const seal=new Promise<never[]>(resolve=>{finish=resolve;});const events:string[]=[];const db=new Database(":memory:");
 setWorkerPostTestSink(()=>{});
 try{
  expect(new Ajv().validate(schema,fixture)).toBe(true);
  trackSealingEdit(state,seal);const owner=createFolderArchiveCustodyV1(state);
  const pending=owner.prepare("auto").then(()=>{throw Error("closed capture was admitted")},()=>{events.push("prepare-refused")});
  afterFolderCaptureRetirementV1(state,()=>events.push("retired"));
  state.closed=true;state.docAbort.abort();events.push("closed");
  expect(events).toEqual(["closed"]);finish([]);events.push("seal-finished");await pending;
  expect(events).toEqual(fixture.events);
  expect(db.query<{count:number},[string]>("select count(*) count from json_each(?) where value='retired'").get(JSON.stringify(events))!.count).toBe(fixture.retirements);
 }finally{finish([]);state.closed=true;channel.close();setWorkerPostTestSink(null);db.close();}
});

test("exclusive captures retire in order and the matching submitted archive is written",async()=>{
 const binding={kind:"folder",dataClass:"persistedLocalOnly",path:"/tmp/exclusive-capture"} as const;
 const channel=new BroadcastChannel(`capture-exclusive-${crypto.randomUUID()}`);
 const state=newArtifactState({documentId:"d",schema:"test.document",actor:"a",bindings:[binding],watchExternal:false} as never,"capture-exclusive",channel,"client");
 const priorFetch=globalThis.fetch;const methods:string[]=[];
 setWorkerPostTestSink(()=>{});
 globalThis.fetch=async (_input,init)=>{methods.push(init?.method??"GET");return new Response(null,{status:init?.method==="PUT"?200:404});};
 try{
  const owner=createFolderArchiveCustodyV1(state),first=await owner.prepare("auto");
  await expect(owner.prepare("auto")).rejects.toThrow("busy");
  let admitted=false;const next=owner.prepare("manual").then(permit=>{admitted=true;return permit});
  await Promise.resolve();expect(admitted).toBe(false);
  expect(await owner.cancel(first)).toBe(true);const permit=await next;
  const {encodeDocumentArchiveBytes}=await import("../../../../../../🟦️.ts");
  const bytes=encodeDocumentArchiveBytes({parent_pack:new Uint8Array(),parent_spr:[],members:[]});
  expect(await owner.submit(permit,binding,bytes)).toEqual({kind:"released"});
  expect(methods).toEqual(["GET","PUT"]);expect(state.folderCaptureUnsettled).toBe(false);
 }finally{state.closed=true;state.docAbort.abort();channel.close();globalThis.fetch=priorFetch;setWorkerPostTestSink(null);}
});

test("only the original permit can release custody and close retires it",async()=>{
 const binding={kind:"folder",dataClass:"persistedLocalOnly",path:"/tmp/capture-close"} as const;
 const channel=new BroadcastChannel(`capture-close-${crypto.randomUUID()}`);
 const state=newArtifactState({documentId:"d",schema:"test.document",actor:"a",bindings:[binding],watchExternal:false} as never,"capture-close",channel,"client");
 setWorkerPostTestSink(()=>{});
 try{
  const owner=createFolderArchiveCustodyV1(state),permit=await owner.prepare("auto");
  expect(await owner.cancel("wrong")).toBe(false);
  const abort=new AbortController(),waiting=owner.prepare("manual",abort.signal);
  abort.abort();await expect(waiting).rejects.toThrow();
  let retired=0;afterFolderCaptureRetirementV1(state,()=>retired++);
  state.closed=true;state.docAbort.abort();
  expect(retired).toBe(1);expect(state.folderCaptureUnsettled).toBe(false);
  expect(await owner.cancel(permit)).toBe(false);
 }finally{state.closed=true;state.docAbort.abort();channel.close();setWorkerPostTestSink(null);}
});
