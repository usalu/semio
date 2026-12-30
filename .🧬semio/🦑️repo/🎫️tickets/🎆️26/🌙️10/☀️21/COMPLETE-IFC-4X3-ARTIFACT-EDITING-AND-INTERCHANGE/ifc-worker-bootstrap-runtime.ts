class IfcWorkerStartupError extends Error {}
/** 🚫 The IFC worker could not start and a supported bounded fallback was unavailable. */
export class IfcWorkerUnavailableError extends Error {
 readonly reason = "unavailable";
 constructor(detail:string){super(detail);this.name="IfcWorkerUnavailableError";}
}
/** 🧭 Classify errors from the shared Part 21 edition reader. */
export function ifcEditionFailureReason(failure:unknown):IfcEditionDetectReason {
 const detail=failure instanceof Error?failure.message:String(failure);
 return failure instanceof IfcUtf8Error?"encoding":detail==="part21: work limit"?"work-limit":detail==="Unsupported or ambiguous FILE_SCHEMA"?"unsupported":"malformed";
}
/** 🧵 Probe the source Blob in the existing disposable worker. */
export async function detectIfcEditionAsync(source:Blob,control:IfcIoControl):Promise<IfcEdition>{
 control.signal?.throwIfAborted();
 try{return await detectIfcEditionWorker(source,control);}
 catch(failure){
  if(!(failure instanceof IfcWorkerStartupError))throw failure;
  control.signal?.throwIfAborted();
  let progressFailed=false,progressFailure:unknown;
  try {
   const edition=await probeIfcEdition(source,detectIfcEdition,{signal:control.signal,maxPrefix:16384,progress:(completed,total)=>{
    try{control.progress?.({phase:"edition-detect",completed,total});}catch(error){progressFailed=true;progressFailure=error;throw error;}
   }});
   control.signal?.throwIfAborted();
   if(edition!=="IFC4X3_ADD2")throw new IfcWorkerUnavailableError("IFC worker required for this edition");
   return edition;
  }catch(error){
   if(control.signal?.aborted)throw control.signal.reason;
   if(progressFailed&&error===progressFailure)throw error;
   if(error instanceof IfcWorkerUnavailableError)throw error;
   throw new IfcEditionDetectError(ifcEditionFailureReason(error),error instanceof Error?error.message:String(error));
  }
 }
}
async function detectIfcEditionWorker(source:Blob,control:IfcIoControl):Promise<IfcEdition>{
 control.signal?.throwIfAborted();
 const url=new URL("./edition-worker.js",import.meta.url);
 if(typeof IFC_WORKER_VERSION==="string")url.searchParams.set("v",IFC_WORKER_VERSION);
 let worker:Worker;
 try { worker=new Worker(url,{type:"module"}); }
 catch(failure){throw new IfcWorkerStartupError(failure instanceof Error?failure.message:String(failure));}
 return new Promise((resolve,reject)=>{
  let done=false,ready=false;
  const dispose=()=>{control.signal?.removeEventListener("abort",cancel);worker.onmessage=null;worker.onerror=null;worker.onmessageerror=null;worker.terminate();};
  const fail=(failure:unknown)=>{if(done)return;done=true;dispose();reject(failure);};
  const cancel=()=>fail(control.signal?.reason);
  control.signal?.addEventListener("abort",cancel,{once:true});
  worker.onmessage=({data}:MessageEvent<EditionMessage>)=>{
   if(done)return;
   if(!data || typeof data!=="object"){fail(new Error("Invalid IFC edition worker response"));return;}
   if(!ready){
    if(data.kind!=="detect-ready"){fail(new Error("Invalid IFC edition worker response"));return;}
    ready=true;
    try{control.signal?.throwIfAborted();worker.postMessage({kind:"detect",source} satisfies EditionRequest);}catch(failure){fail(failure);}
    return;
   }
   if(data.kind==="progress"){try{control.progress?.(data);}catch(failure){fail(failure);}return;}
   if(data.kind==="detect-error"){fail(new IfcEditionDetectError(data.reason,data.detail));return;}
   if(data.kind==="error"){fail(new Error(data.message));return;}
   if(data.kind!=="detected"){fail(new Error("Invalid IFC edition worker response"));return;}
   done=true;dispose();resolve(data.edition);
  };
  worker.onerror=event=>fail(ready?new Error(event.message||"IFC edition worker failed"):new IfcWorkerStartupError(event.message||"IFC edition worker failed to start"));
  worker.onmessageerror=()=>fail(new Error("IFC edition worker could not transfer the source"));
  try{control.signal?.throwIfAborted();worker.postMessage({kind:"detect-ready"} satisfies EditionRequest);}catch(failure){fail(failure);}
 });
}
