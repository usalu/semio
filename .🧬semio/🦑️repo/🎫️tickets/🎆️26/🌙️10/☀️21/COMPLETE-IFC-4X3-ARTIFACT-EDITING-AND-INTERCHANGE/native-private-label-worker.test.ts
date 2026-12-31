/** 🧪 Virtual dispatcher exercises the actual worker and IFC2X3 owner in one process. */
import {afterAll,expect,test} from "bun:test";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {assertWebIfcIntegrityV1} from "./native-source-webifc-integrity";
import lock from "./ifc-webifc-oracle-lock.json";
import Ajv from "ajv";
import cases from "./native-private-label-worker-cases.json";
import schema from "./native-private-label-worker.schema.json";
import {registerLabelWorkerV1,createLabelSessionV1,labelWorkerOverlayV1} from "./native-private-label-worker";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc");
const target={product:44n,relation:50n,set:49n,property:47n},signal=()=>new AbortController().signal;
registerLabelWorkerV1();
const scope=globalThis as any,messages:any[]=[],oldPost=scope.postMessage,oldOn=scope.onmessage;scope.postMessage=(row:any)=>messages.push(row);
await import(root+"/edition-worker.ts");
afterAll(()=>{scope.postMessage=oldPost;scope.onmessage=oldOn});
const send=async(data:any)=>{messages.length=0;await scope.onmessage({data});const response=messages.filter(x=>x.kind!=="progress").at(-1);if(!response)throw Error("missing");return response};
test("worker records the accepted change before acknowledgement and replays exact export",async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 const source=await Bun.file(fixture).text(),blob=new Blob([source]),open=await send({kind:"open",edition:"IFC2X3",source:blob,preview:false,replay:[]});let revision=open.state.revision,epoch={};
 const commands:any[]=[],order:string[]=[];
 const endpoint={generation:()=>epoch,invoke:async(data:any)=>{const reply=await send(data);if(data.kind==="held-label-apply")order.push("worker-ack");return reply},record:(command:any,state:any)=>{commands.push(command);revision=state.revision;order.push("session-record")},retire:()=>{epoch={}}};
 const session=createLabelSessionV1(endpoint);
 const handle=await session.hold(revision,target,signal());expect(Object.keys(handle)).toEqual([]);
 const material={kind:"setPrivateMaterial",product:44n,relation:51n,material:52n,value:cases.material},m=await send({kind:"edit",revision,edit:material});expect(m.kind).toBe("edited");revision=m.state.revision;commands.push(material);
 const check=await session.recheck(handle,revision,signal());expect(check.value).toBe("REI30");
 const result=await session.apply(handle,revision,cases.draft,signal());expect(result.value).toBe(cases.draft);expect(order).toEqual(["worker-ack","session-record"]);expect(commands.at(-1)).toEqual({kind:"setPrivateLabel",...target,value:cases.draft});
 const out=await send({kind:"export",revision});const expected=source.replace("#52=IFCMATERIAL('concrete_reinforced_in-situ');","#52=IFCMATERIAL('Changed concrete');").replace("IFCLABEL('REI30')","IFCLABEL('REI60')");
 expect(await out.file.text()).toBe(expected);
 const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");for(const name of Object.keys(lock.files))assertWebIfcIntegrityV1(name,await readFile(resolve(pkg,name)));
 const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();try{const id=api.OpenModel(new Uint8Array(await out.file.arrayBuffer()));try{expect(api.GetModelSchema(id)).toBe("IFC2X3");expect(api.GetLine(id,47).NominalValue.value).toBe(cases.draft);expect(api.GetLine(id,52).Name.value).toBe(cases.material)}finally{api.CloseModel(id)}}finally{api.Dispose()}

 const reopened=await send({kind:"open",edition:"IFC2X3",source:blob,preview:false,replay:commands});revision=reopened.state.revision;expect(await (await send({kind:"export",revision})).file.text()).toBe(expected);
});
test("session generation fencing and stale revision reject retained handles",async()=>{
 const source=await Bun.file(fixture).text(),blob=new Blob([source]),opened=await send({kind:"open",edition:"IFC2X3",source:blob,preview:false,replay:[]});let revision=opened.state.revision,epoch={};
 const endpoint={generation:()=>epoch,invoke:send,record:()=>{},retire:()=>{epoch={}}},session=createLabelSessionV1(endpoint);
 const handle=await session.hold(revision,target,signal()),check=await session.recheck(handle,revision,signal());
 const changed=await send({kind:"edit",revision,edit:{kind:"setDescription",id:44n,value:"Later"}});expect(changed.kind).toBe("edited");revision=changed.state.revision;
 await expect(session.apply(handle,check.revision,cases.draft,signal())).rejects.toThrow();
 const second=await session.hold(revision,target,signal());epoch={};await expect(session.recheck(second,revision,signal())).rejects.toThrow();
});

test("reopening the actual virtual worker invalidates an old worker-owned token",async()=>{
 const source=await Bun.file(fixture).text(),blob=new Blob([source]),first=await send({kind:"open",edition:"IFC2X3",source:blob,preview:false,replay:[]});
 const held=await send({kind:"held-label-hold",requestId:"old",revision:first.state.revision,...target});expect(held.kind).toBe("held-label-held");
 const next=await send({kind:"open",edition:"IFC2X3",source:blob,preview:false,replay:[]});
 const reply=await send({kind:"held-label-recheck",requestId:"new",revision:next.state.revision,token:held.token});expect(reply.kind).toBe("error");
});
test("a synthetic late acknowledgement after replacement cannot publish",async()=>{
 let epoch={},recorded=0,retired=0,resolveApply!:(v:any)=>void,entered!:(v:void)=>void;
 const started=new Promise<void>(r=>entered=r),pending=new Promise<any>(r=>resolveApply=r);
 const endpoint={generation:()=>epoch,invoke:async(data:any)=>{
  if(data.kind==="held-label-hold")return {kind:"held-label-held",requestId:data.requestId,revision:data.revision,token:"aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa",...target};
  if(data.kind==="held-label-recheck")return {kind:"held-label-checked",requestId:data.requestId,revision:data.revision,...target,raw:"IFCLABEL(\u0027REI30\u0027)",type:"IFCLABEL",unit:"absent",value:"REI30"};
  entered();return pending;
 },record:()=>{recorded++},retire:()=>{retired++;epoch={}}};
 const session=createLabelSessionV1(endpoint),handle=await session.hold("r1",target,signal());await session.recheck(handle,"r1",signal());const applying=session.apply(handle,"r1",cases.draft,signal());
 await started;epoch={};resolveApply({kind:"held-label-edited",requestId:"held-3"});await expect(applying).rejects.toThrow();
 expect(recorded).toBe(0);expect(retired).toBe(1);
});

test("worker overlay preserves accepted-change recording before its reply",async()=>{
 const raw=await Bun.file(root+"/edition-worker.ts").text(),next=labelWorkerOverlayV1(raw),start=next.indexOf("const applied=await owner.applyHeldPrivateLabelV1"),record=next.indexOf("editor.record(applied)",start),post=next.indexOf('worker.postMessage({kind:"held-label-edited"',start);
 expect(start).toBeGreaterThan(0);expect(record).toBeGreaterThan(start);expect(post).toBeGreaterThan(record);expect(()=>labelWorkerOverlayV1(raw+" ")).toThrow();
});
test("apply requires a fresh check and malformed correlation retires the endpoint",async()=>{
 let retired=0,writes=0,epoch={};
 const endpoint={generation:()=>epoch,invoke:async(data:any)=>{
  if(data.kind==="held-label-hold")return {kind:"held-label-held",requestId:data.requestId,revision:data.revision,token:"aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa",...target};
  if(data.kind==="held-label-recheck")return {kind:"held-label-checked",requestId:"foreign",revision:data.revision,...target,raw:"x",type:"IFCLABEL",unit:"absent",value:"REI30"};
  writes++;return {};
 },record:()=>{},retire:()=>{retired++;epoch={}}};
 const session=createLabelSessionV1(endpoint),handle=await session.hold("r1",target,signal());
 await expect(session.apply(handle,"r1",cases.draft,signal())).rejects.toThrow("recheck");expect(writes).toBe(0);
 await expect(session.recheck(handle,"r1",signal())).rejects.toThrow();expect(retired).toBe(1);
});
