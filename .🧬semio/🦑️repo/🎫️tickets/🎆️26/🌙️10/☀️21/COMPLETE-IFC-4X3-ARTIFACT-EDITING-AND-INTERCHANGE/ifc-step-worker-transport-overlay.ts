/** 🧵 Isolated raw IFC4.3 preview transport; application adoption is separate. */
import assert from "node:assert/strict";
const once=(source:string,old:string,next:string)=>{assert.equal(source.split(old).length,2,old);return source.replace(old,()=>next)};

export function editionSource(source:string):string {
 source=once(source,'import type { IfcExchangeDiagnostic, IfcTriangleMesh } from "../🚪️io/geometry.ts";',
  'import type { IfcExchangeDiagnostic, IfcExchangeOutcome, IfcTriangleMesh } from "../🚪️io/geometry.ts";\nimport type { IfcSnapshot } from "../🧬️schema/📸️snapshot/🟦️.ts";');
 source=once(source,'import { IfcUtf8Error, type IfcIoControl } from "../🚪️io/control.ts";',
  'import { IfcStepError, IfcUtf8Error, type IfcIoControl } from "../🚪️io/control.ts";');
 source=once(source,'  | { kind: "detect-ready" }\n  | { kind: "detect"; source: Blob }',
  '  | { kind: "detect-ready" }\n  | { kind: "ifc4x3-preview"; source: string }\n  | { kind: "detect"; source: Blob }');
 source=once(source,'  | { kind: "detected"; edition: IfcEdition }',
  '  | { kind: "ifc4x3-preview"; snapshot: IfcSnapshot; geometry: IfcExchangeOutcome<IfcTriangleMesh[]> }\n  | { kind: "ifc4x3-error"; message: string; code?: string; offset?: number }\n  | { kind: "detected"; edition: IfcEdition }');
 const anchor='async function detectIfcEditionWorker(source:Blob,control:IfcIoControl):Promise<IfcEdition>{';
 const helper=`/** 🧵 Read a private raw IFC4.3 snapshot and preview in a fresh versioned worker. */
export async function readIfc4x3WorkerPreview(source:string,control:Pick<IfcIoControl,"signal"|"progress">={}):Promise<{snapshot:IfcSnapshot;geometry:IfcExchangeOutcome<IfcTriangleMesh[]>}> {
 if(typeof source!=="string")throw new TypeError("IFC STEP text is required");
 control.signal?.throwIfAborted();
 const url=new URL("./edition-worker.js",import.meta.url);
 if(typeof IFC_WORKER_VERSION==="string")url.searchParams.set("v",IFC_WORKER_VERSION);
 let worker:Worker;
 try{worker=new Worker(url,{type:"module"});}
 catch(failure){throw new IfcWorkerUnavailableError(failure instanceof Error?failure.message:String(failure));}
 return new Promise((resolve,reject)=>{
  let done=false,ready=false;
  const dispose=()=>{control.signal?.removeEventListener("abort",cancel);worker.onmessage=null;worker.onerror=null;worker.onmessageerror=null;worker.terminate();};
  const fail=(failure:unknown)=>{if(done)return;done=true;dispose();reject(failure);};
  const cancel=()=>fail(control.signal?.reason);
  control.signal?.addEventListener("abort",cancel,{once:true});
  worker.onmessage=({data}:MessageEvent<EditionMessage>)=>{
   if(done)return;
   if(!data||typeof data!=="object"){fail(new Error("Invalid IFC preview worker response"));return;}
   if(!ready){
    if(data.kind!=="detect-ready"){fail(new Error("Invalid IFC preview worker response"));return;}
    ready=true;
    try{control.signal?.throwIfAborted();worker.postMessage({kind:"ifc4x3-preview",source} satisfies EditionRequest);}catch(failure){fail(failure);}
    return;
   }
   if(data.kind==="progress"){
    if(typeof data.phase!=="string"||!Number.isFinite(data.completed)||!Number.isFinite(data.total)||data.completed<0||data.total<0){fail(new Error("Invalid IFC preview worker response"));return;}
    try{control.progress?.(data);control.signal?.throwIfAborted();}catch(failure){fail(failure);}return;
   }
   if(data.kind==="ifc4x3-error"){
    if(typeof data.message!=="string"){fail(new Error("Invalid IFC preview worker response"));return;}
    if(typeof data.code==="string"&&typeof data.offset==="number"&&Number.isSafeInteger(data.offset)&&data.offset>=0){
     const error=new IfcStepError(data.code,"",data.offset);error.message=data.message;fail(error);
    }else fail(new Error(data.message));
    return;
   }
   if(data.kind==="error"){fail(new Error(typeof data.message==="string"?data.message:"Invalid IFC preview worker response"));return;}
   if(data.kind!=="ifc4x3-preview"||!data.snapshot||data.snapshot.schema!=="stdio.ifc"||!data.snapshot.header||!Array.isArray(data.snapshot.entities)||!data.geometry||!["lossless","geometry","partial","unsupported"].includes(data.geometry.fidelity)||!Array.isArray(data.geometry.diagnostics)||(data.geometry.artifact!==undefined&&!Array.isArray(data.geometry.artifact))){fail(new Error("Invalid IFC preview worker response"));return;}
   try{control.signal?.throwIfAborted();}catch(failure){fail(failure);return;}
   done=true;dispose();resolve({snapshot:data.snapshot,geometry:data.geometry});
  };
  worker.onerror=event=>fail(ready?new Error(event.message||"IFC preview worker failed"):new IfcWorkerUnavailableError(event.message||"IFC preview worker failed to start"));
  worker.onmessageerror=()=>fail(ready?new Error("IFC preview worker could not transfer the model"):new IfcWorkerUnavailableError("IFC preview worker could not start"));
  try{control.signal?.throwIfAborted();}catch(failure){fail(failure);return;}
  try{worker.postMessage({kind:"detect-ready"} satisfies EditionRequest);}catch(failure){fail(new IfcWorkerUnavailableError(failure instanceof Error?failure.message:String(failure)));}
 });
}

`;
 return once(source,anchor,helper+anchor);
}

export function workerSource(source:string):string {
 source=once(source,'import {planIdentifierForks,type ForkPlan} from "./earlier-fork-source-plan.ts";',
  'import {planIdentifierForks,type ForkPlan} from "./earlier-fork-source-plan.ts";\nimport {readIfc4x3StepWorkerPreview} from "../🚪️io/geometry.ts";\nimport {IfcStepError} from "../🚪️io/control.ts";');
 return once(source,'    if (data.kind === "open") return await open(data);',
  `    if(data.kind==="ifc4x3-preview"){
      try{
        const result=await readIfc4x3StepWorkerPreview(data.source);
        worker.postMessage({kind:"ifc4x3-preview",...result});
      }catch(failure){
        worker.postMessage({kind:"ifc4x3-error",message:failure instanceof Error?failure.message:String(failure),
          ...(failure instanceof IfcStepError?{code:failure.code,offset:failure.offset}:{})});
      }
      return;
    }
    if (data.kind === "open") return await open(data);`);
}
