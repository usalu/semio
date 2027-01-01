/** 🧪 Exercises the actual standalone worker with the platform message-thread adapter. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {Worker} from "node:worker_threads";
import {makeFixture} from "./ifc-earlier-private-label-fixture.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

test.if(!!process.env.IFC_POC_TEST_DIR)("built IFC worker retains exact native and earlier-edition message flows",async()=>{
 const root=resolve(process.env.IFC_POC_TEST_DIR!);
 await readPinnedStandaloneIfcSite(root,process.env.IFC_POC_TEST_MANIFEST!);
 const worker=new Worker(new URL("./ifc-deferred-edition-thread.ts",import.meta.url),{
  workerData:{workerUrl:pathToFileURL(resolve(root,"edition-worker.js")).href},
 });
 const send=(input:unknown,expected:string|readonly string[])=>new Promise<Record<string,any>>((done,fail)=>{
  const timer=setTimeout(()=>finish(new Error("worker message timeout: "+expected)),10000);
  const finish=(error?:Error,value?:Record<string,any>)=>{
   clearTimeout(timer);
   worker.off("error",finish);worker.off("message",accept);
   if(error)fail(error);else done(value!);
  };
  const accept=(reply:Record<string,any>)=>{
   if(typeof expected==="string"?reply.kind===expected:expected.includes(reply.kind))return finish(undefined,reply);
   if(reply.kind==="error"||reply.kind.endsWith("-error"))return finish(Error(String(reply.message??reply.detail)));
   if(reply.kind==="ifc4x3-header")worker.postMessage({kind:"ifc4x3-ack",sequence:-1});
   if(reply.kind==="ifc4x3-batch")worker.postMessage({kind:"ifc4x3-ack",sequence:reply.sequence});
  };
  worker.on("error",finish);worker.on("message",accept);worker.postMessage(input);
 });
 try{
  expect((await send({kind:"detect-ready"},"detect-ready")).kind).toBe("detect-ready");
  const source=await Bun.file(resolve(root,"wall.ifc")).text();
  expect((await send({kind:"detect",source:new Blob([source])},"detected")).edition).toBe("IFC4X3_ADD2");
  const native=await send({kind:"ifc4x3-preview",source},"ifc4x3-complete");
  expect(native.geometry.artifact.length).toBeGreaterThan(0);
  for(const edition of ["IFC4","IFC2X3"] as const){
   const text=await makeFixture(edition);
   const request={kind:"open",edition,source:new Blob([text]),preview:true,replay:[]};
   const opened=await send(request,"opened");
   expect(opened.preview.entities.length).toBeGreaterThan(0);
   const exported=await send({kind:"export",revision:opened.state.revision},"exported");
   expect(await exported.file.text()).toBe(text);
   const id=edition==="IFC4"?30n:17n;
   const sourceLine=text.split("\n").find(line=>line.startsWith("#"+id+"="))!;
   const field=/^(#\d+\s*=\s*IFC[A-Z0-9]+\('[^']*',(?:\$|#\d+),)(?:'[^']*'|\$),/u;
   const updated=sourceLine.replace(field,"$1'Native worker name',");
   expect(updated).not.toBe(sourceLine);
   const edited=await send({kind:"edit",revision:opened.state.revision,edit:{kind:"set",id,value:"Native worker name"}},"edited");
   const changed=await send({kind:"export",revision:edited.state.revision},"exported");
   expect(await changed.file.text()).toBe(text.replace(sourceLine,updated));
   const undone=await send({kind:"edit",revision:edited.state.revision,edit:{kind:"undo"}},"edited");
   const restored=await send({kind:"export",revision:undone.state.revision},"exported");
   expect(await restored.file.text()).toBe(text);
   expect(undone.state.canRedo).toBe(true);
   const invalid=await send({kind:"edit",revision:undone.state.revision,edit:{kind:"unrecognized"}},["error","edited"]);
   expect(invalid.kind).toBe("error");
   expect(invalid.message).toBe("ifc.worker.edit-kind");
   const unchanged=await send({kind:"export",revision:undone.state.revision},"exported");
   expect(await unchanged.file.text()).toBe(text);
   const redone=await send({kind:"edit",revision:undone.state.revision,edit:{kind:"redo"}},"edited");
   const replayed=await send({kind:"export",revision:redone.state.revision},"exported");
   expect(await replayed.file.text()).toBe(text.replace(sourceLine,updated));
  }
 }finally{await worker.terminate();}
},30000);
