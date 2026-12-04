import {Worker} from "node:worker_threads";
import {join} from "node:path";
import type {selectedNativeSourceV1} from "./🟦️.ts";

type InputV1=Parameters<typeof selectedNativeSourceV1>[0];
type ResultV1=ReturnType<typeof selectedNativeSourceV1>;

/** 🧵️ Measures a held native selection off the parent event loop, retaining the caller-owned manifest descriptor until the worker has exited. */
export async function selectedNativeSourceWorkerV1(input:InputV1,signal?:AbortSignal,entry=join(import.meta.dir,"🧵️worker.ts")):Promise<ResultV1>{
 signal?.throwIfAborted();
 const worker=new Worker(entry,{workerData:input});
 return await new Promise<ResultV1>((resolve,reject)=>{
  let value:unknown,received=false,error:unknown;
  const abort=()=>{error=signal?.reason??Error("Native source measurement aborted");void worker.terminate();};
  signal?.addEventListener("abort",abort,{once:true});
  if(signal?.aborted)abort();
  worker.on("message",message=>{if(received){error=Error("Multiple native source results");void worker.terminate();}else{received=true;value=message;}});
  worker.on("error",failure=>{error=failure;});
  worker.on("exit",code=>{
   signal?.removeEventListener("abort",abort);
   if(error||code!==0||!received){reject(error??Error("Native source worker failed"));return;}
   const row=value as Partial<ResultV1>|null;
   if(!row||row.version!==1||row.algorithm!=="sha256-path-content-v1"||typeof row.digest!=="string"||!/^[a-f0-9]{64}$/u.test(row.digest)||!Number.isSafeInteger(row.files)||row.files!<1||Object.keys(row).length!==4){reject(Error("Invalid native source worker result"));return;}
   resolve(row as ResultV1);
  });
 });
}
