import {MessageChannel,Worker} from "node:worker_threads";
import {join} from "node:path";
import type {NativeSourceFileReaderV1} from "../../../../../📥️source/🔬️observation/🟦️.ts";
import type {selectedNativeSourceV1} from "./🟦️.ts";
import {observationPathsV1} from "./🟦️observation.ts";
import { refuseBuildV1 } from "../../../../../📖️texts/🟦️.ts";

type InputV1=Parameters<typeof selectedNativeSourceV1>[0];
type ResultV1=ReturnType<typeof selectedNativeSourceV1>;

/** 🧵️ Retains the caller's held descriptor until the selection worker and any issued observation have exited. */
export async function selectedNativeSourceWorkerV1(input:InputV1,signal?:AbortSignal,entry=join(import.meta.dir,"🧵️worker.ts"),observe?:NativeSourceFileReaderV1):Promise<ResultV1>{
 signal?.throwIfAborted();
 const control=new AbortController(),channel=observe&&new MessageChannel();
 const worker=new Worker(entry,channel?{workerData:{...input,observation:channel.port2},transferList:[channel.port2]}:{workerData:input});
 return await new Promise<ResultV1>((resolve,reject)=>{
  let value:unknown,received=false,replied=false,error:unknown,pending:Promise<void>|undefined;
  const stop=(reason:unknown)=>{error??=reason;control.abort(reason);void worker.terminate();};
  const abort=()=>stop(signal?.reason??refuseBuildV1("failed","remote-execution.native-source-measurement-aborted"));
  signal?.addEventListener("abort",abort,{once:true});
  if(signal?.aborted)abort();
  channel?.port1.on("message",(message:unknown)=>{
   const paths=observationPathsV1(message);
   if(pending||!paths){stop(refuseBuildV1("invalid","remote-execution.invalid-held-source-observation-request"));return;}
   pending=Promise.resolve().then(async()=>{
    const files=await observe!(input.root,paths,control.signal);
    control.signal.throwIfAborted();
    channel.port1.postMessage(files);replied=true;
   }).catch(stop);
  });
  worker.on("message",message=>{
   if(received||pending&&!replied)stop(refuseBuildV1("invalid","remote-execution.unexpected-held-source-terminal-result"));
   else{received=true;value=message;}
  });
  worker.on("error",failure=>{error??=failure;});
  worker.on("exit",async code=>{
   if(error||code!==0||!received)control.abort(error??refuseBuildV1("failed","remote-execution.native-source-worker-failed"));
   channel?.port1.close();
   await pending;
   signal?.removeEventListener("abort",abort);
   if(error||code!==0||!received){reject(error??refuseBuildV1("failed","remote-execution.native-source-worker-failed"));return;}
   const row=value as Partial<ResultV1>|null;
   if(!row||row.version!==1||row.algorithm!=="sha256-path-content-v1"||typeof row.digest!=="string"||!/^[a-f0-9]{64}$/u.test(row.digest)||!Number.isSafeInteger(row.files)||row.files!<1||Object.keys(row).length!==4){reject(refuseBuildV1("invalid","remote-execution.invalid-native-source-worker-result"));return;}
   resolve(row as ResultV1);
  });
 });
}
