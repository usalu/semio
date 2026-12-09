import {Worker} from "node:worker_threads";
import {join} from "node:path";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

export type CargoFingerprintInputV1 = readonly [root:string,cwd:string,args:readonly string[],environment:NodeJS.ProcessEnv];

/** 🧵️ Measures Cargo source without occupying the scheduler event loop, and drains the worker before releasing the held source. */
export async function cargoFingerprintInWorkerV1(root:string,cwd:string,args:readonly string[],environment:NodeJS.ProcessEnv,signal?:AbortSignal):Promise<string>{
 signal?.throwIfAborted();
 const workerData:CargoFingerprintInputV1=[root,cwd,args,{...environment}];
 const worker=new Worker(join(import.meta.dir,"👷️worker.ts"),{workerData});
 return new Promise((resolve,reject)=>{
  let value:unknown,received=false,failure:unknown;
  const abort=()=>{failure=signal?.reason;void worker.terminate().catch(()=>undefined);};
  worker.on("message",result=>{
   if(received){failure=refuseBuildV1("failed","invocation.cargo-source-worker-sent-several-fingerprints");void worker.terminate().catch(()=>undefined);return;}
   received=true;value=result;
  });
  worker.once("error",error=>{failure=error;});
  worker.once("exit",code=>{
   signal?.removeEventListener("abort",abort);
   if(signal?.aborted||failure!==undefined||code!==0){reject(signal?.reason??failure??refuseBuildV1("failed","invocation.cargo-source-worker-ended-with-exit",{code:String(code)}));return;}
   if(typeof value!=="string"||!/^(?:[a-f0-9]{64}|unresolved:[a-f0-9-]{36})$/u.test(value)){reject(refuseBuildV1("invalid","invocation.cargo-source-worker-returned-an-invalid-fingerprint"));return;}
   resolve(value);
  });
  signal?.addEventListener("abort",abort,{once:true});
  if(signal?.aborted)abort();
 });
}
