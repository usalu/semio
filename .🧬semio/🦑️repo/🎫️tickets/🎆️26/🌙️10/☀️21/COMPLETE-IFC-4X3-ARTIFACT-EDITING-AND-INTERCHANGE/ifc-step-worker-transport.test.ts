import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {editionSource} from "./ifc-step-worker-transport-overlay.ts";
const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition.ts");
const input=editionSource(readFileSync(path,"utf8")),start=input.indexOf("export async function readIfc4x3WorkerPreview"),end=input.indexOf("async function detectIfcEditionWorker",start);
if(start<0||end<0)throw Error("transport seam missing");
const source=input.slice(start,end).replace('new URL("./edition-worker.js",import.meta.url)','new URL("./edition-worker.js","https://example.test/")').replace("export async function","async function");
const js=new Bun.Transpiler({loader:"ts"}).transformSync(source);
class Unavailable extends Error{}
class StepError extends Error{code:string;offset:number;constructor(code:string,message:string,offset=0){super(`${code} at ${offset}: ${message}`);this.code=code;this.offset=offset}}
const make=(Worker:any)=>new Function("Worker","IfcWorkerUnavailableError","IfcStepError","IFC_WORKER_VERSION",js+";return readIfc4x3WorkerPreview")(Worker,Unavailable,StepError,"pinned");
let current:any,behavior="ok";
const sample={snapshot:{schema:"stdio.ifc",header:{},entities:[{id:2n}]},geometry:{fidelity:"lossless",diagnostics:[],artifact:[]}};
class FakeWorker {
 url:string;onmessage:any;onerror:any;onmessageerror:any;terminated=false;posted:any[]=[];
 constructor(url:URL){if(behavior==="constructor")throw Error("no worker");this.url=String(url);current=this}
 terminate(){this.terminated=true}
 postMessage(message:any){this.posted.push(message);queueMicrotask(()=>{
  if(this.terminated)return;
  if(message.kind==="detect-ready"){
   if(behavior==="startup")this.onerror?.({message:"startup"});
   else this.onmessage?.({data:{kind:"detect-ready"}});
  }else if(message.kind==="ifc4x3-preview"){
   if(behavior==="runtime")this.onerror?.({message:"runtime"});
   else if(behavior==="step")this.onmessage?.({data:{kind:"ifc4x3-error",message:"step.reference at 7: Missing",code:"step.reference",offset:7}});
   else if(behavior==="invalid")this.onmessage?.({data:{kind:"wrong"}});
   else{this.onmessage?.({data:{kind:"progress",phase:"parse",completed:1,total:10}});queueMicrotask(()=>this.onmessage?.({data:structuredClone({kind:"ifc4x3-preview",...sample})}))}
  }
 })}
}
test("versioned worker returns structured-clone snapshot, reports progress and terminates",async()=>{
 behavior="ok";const events:any[]=[],result=await make(FakeWorker)("IFC",{progress:(event:any)=>events.push(event)});
 expect(current.url).toBe("https://example.test/edition-worker.js?v=pinned");expect(current.posted).toEqual([{kind:"detect-ready"},{kind:"ifc4x3-preview",source:"IFC"}]);
 expect(result).toEqual(sample);expect(result.snapshot).not.toBe(sample.snapshot);expect(events.map(e=>e.phase)).toEqual(["parse"]);expect(current.terminated).toBe(true);
});
test("startup fallback is distinct from terminal runtime and malformed messages",async()=>{
 behavior="constructor";await expect(make(FakeWorker)("IFC")).rejects.toBeInstanceOf(Unavailable);
 behavior="startup";await expect(make(FakeWorker)("IFC")).rejects.toBeInstanceOf(Unavailable);expect(current.terminated).toBe(true);
 behavior="runtime";await expect(make(FakeWorker)("IFC")).rejects.toThrow("runtime");expect(current.terminated).toBe(true);
 behavior="invalid";await expect(make(FakeWorker)("IFC")).rejects.toThrow("Invalid IFC preview worker response");
 behavior="step";const failure=await make(FakeWorker)("IFC").catch((error:any)=>error);expect(failure).toBeInstanceOf(StepError);expect([failure.code,failure.offset,failure.message]).toEqual(["step.reference",7,"step.reference at 7: Missing"]);
});
test("abort and observer exceptions terminate with original identity",async()=>{
 behavior="ok";const marker={reason:"observer"};
 await expect(make(FakeWorker)("IFC",{progress:()=>{throw marker}})).rejects.toBe(marker);expect(current.terminated).toBe(true);
 const controller=new AbortController(),reason={reason:"abort"};
 await expect(make(FakeWorker)("IFC",{signal:controller.signal,progress:()=>controller.abort(reason)})).rejects.toBe(reason);expect(current.terminated).toBe(true);
 controller.abort(reason);await expect(make(FakeWorker)("IFC",{signal:controller.signal})).rejects.toBe(reason);
});
