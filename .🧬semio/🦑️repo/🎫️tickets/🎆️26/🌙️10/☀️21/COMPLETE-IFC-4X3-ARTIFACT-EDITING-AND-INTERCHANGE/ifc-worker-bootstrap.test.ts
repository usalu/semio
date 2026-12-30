import { expect,test } from "bun:test";
import { resolve } from "node:path";
import Ajv from "ajv/dist/2020";
import cases from "./ifc-worker-bootstrap-cases.json";
import schema from "./ifc-worker-bootstrap.schema.json";

const prototype = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const { detectIfcEditionAsync } = await import(resolve(process.env.IFC_BOOTSTRAP_PROTOTYPE ?? prototype,"edition.ts"));
const prefix = "ISO-10303-21;\n";
const header = (edition: string) => "HEADER;\nFILE_DESCRIPTION((''),'2;1');\nFILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('" + edition + "'));\nENDSEC;\n";
const good = prefix + header("IFC4X3_ADD2");
const end = "DATA;\nENDSEC;\nEND-ISO-10303-21;\n";
const sources: Record<string,Blob> = {
 IFC4X3_ADD2: new Blob([good,end]),
 IFC4: new Blob([prefix,header("IFC4"),end]),
 IFC2X3: new Blob([prefix,header("IFC2X3"),end]),
 malformed: new Blob(["no STEP"]),
 unsupported: new Blob([prefix,header("IFC99"),end]),
 long: new Blob([prefix,"/*","a".repeat(90_000),"*/\n",header("IFC4X3_ADD2"),end]),
 largeBody: new Blob([good,"/*","a".repeat(90_000),"*/\n",end]),
 badUtf8: new Blob([prefix,new Uint8Array([0xff]),header("IFC4X3_ADD2"),end]),
 splitUtf8: new Blob([good,"/*","a".repeat(16_384-good.length-3),"Ü","*/\n",end]),
};

test("Bootstrap scenarios conform to the edition-neutral schema",()=>{
 expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true);
});

for (const vector of cases) test(vector.startup + " " + vector.source + " " + vector.expected,async()=>{
 const controller = new AbortController();
 const saved = globalThis.Worker;
 const data = sources[vector.source]!;
 const requests: string[] = [];
 let reads = 0, workers = 0, terminated = 0;
 const source = {
  size: data.size,
  slice(start:number,end:number) {
   reads++;
   expect(start).toBe(0);
   expect(end).toBeLessThanOrEqual(16_384);
   const slice = data.slice(start,end);
   if(vector.startup === "cancel-fallback") return {arrayBuffer: async()=>{controller.abort(new Error("cancel"));return slice.arrayBuffer();}};
   return slice;
  },
 } as Blob;
 class Fake {
  onmessage: ((event: {data: unknown})=>void) | null = null;
  onerror: ((event: {message: string})=>void) | null = null;
  onmessageerror: (()=>void) | null = null;
  constructor() {
   workers++;
   if(["constructor","cancel-fallback"].includes(vector.startup)) throw Error("not constructible");
  }
  terminate(){terminated++;}
  postMessage(message:{kind:string; source?: Blob}) {
   requests.push(message.kind);
   if(vector.startup === "post-throws") throw Error("clone-error");
   const emit = this.onmessage;
   const fail = this.onerror;
   queueMicrotask(()=>{
    if(message.kind==="detect-ready"){
     expect("source" in message).toBe(false);
     if(vector.startup==="error"){fail?.({message:"startup-failed"});return;}
     if(vector.startup==="messageerror"){this.onmessageerror?.();return;}
     if(vector.startup==="unexpected-message"){emit?.({data:{kind:"detected",edition:"IFC4X3_ADD2"}});return;}
     if(vector.startup==="cancel-not-ready"){controller.abort(new Error("cancel"));fail?.({message:"late-failure"});emit?.({data:{kind:"detect-ready"}});return;}
     emit?.({data:{kind:"detect-ready"}});
     return;
    }
    expect(message.source).toBe(source);
    if(vector.startup==="post-ready-error"){fail?.({message:"worker-error"});return;}
    if(vector.startup==="progress-throws"){emit?.({data:{kind:"progress",phase:"edition-detect",completed:5,total:6}});return;}
    emit?.({data:{kind:"detected",edition:"IFC4X3_ADD2"}});
   });
  }
 }
 if(vector.startup==="cancel-before-start") controller.abort(new Error("cancel"));
 try{
  globalThis.Worker=(vector.startup==="missing"?undefined:Fake) as unknown as typeof Worker;
  let outcome: unknown;
  try { outcome=await detectIfcEditionAsync(source,{signal:controller.signal,progress:()=>{
   if(vector.startup==="progress-throws") throw Error("caller-error");
  }}); }
  catch(failure){const error=failure as Error & {reason?:string};outcome=error.reason ?? (error.message.includes("worker response")?"protocol-error":error.message.includes("could not transfer")?"transport-error":error.message);}
  expect(outcome).toBe(vector.expected);
  expect(reads).toBe(vector.reads);
  const localStart=["constructor","missing","cancel-fallback","cancel-before-start"].includes(vector.startup);
  expect(terminated).toBe(localStart?0:1);
  expect(workers).toBe(["missing","cancel-before-start"].includes(vector.startup)?0:1);
  expect(requests[0]).toBe(localStart?undefined:"detect-ready");
  if(["ready","post-ready-error","progress-throws"].includes(vector.startup)) expect(requests).toEqual(["detect-ready","detect"]);
 } finally { globalThis.Worker=saved; }
});
