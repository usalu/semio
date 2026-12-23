/** 📸️ The native snapshot of a checkout: which files are native inputs and their hashes, computed in a worker thread. A caller awaits `refresh`; `latest` is the last snapshot for a synchronous reader.
 * @see ./🧵️thread/🟦️.ts @see ./🧪️tests/🟦️.ts */
import {join} from "node:path";
import {Worker} from "node:worker_threads";
import {READY_NATIVE_INPUT_POLICY_V1 as policy,type ReadyNativeInputsV1} from "../🟦️.ts";
import type {ReadyNativeAnswerV1,ReadyNativeProgressV1,ReadyNativeRequestV1} from "./🧵️thread/🟦️.ts";

/** 📦️ The native inputs of one look and the hash of every one of them (and of every extra path) that is a readable regular file. */
export type ReadyNativeSnapshotV1=Readonly<{inputs:ReadyNativeInputsV1;hashes:ReadonlyMap<string,string>}>;

/** 🔭️ A snapshot reader of the checkout at `root`. Every `refresh` resolves with a look that started after the call (calls during a running look share the next one); a look longer than `progressMilliseconds` says where it is in English and German; `signal` ends the thread and rejects what waits. */
export function createReadyNativeScanV1(input:Readonly<{root:string;signal?:AbortSignal;say?(line:string):void}>):Readonly<{refresh(extra:readonly string[]):Promise<ReadyNativeSnapshotV1>;latest():ReadyNativeSnapshotV1|undefined}>{
 let thread:Worker|undefined,latest:ReadyNativeSnapshotV1|undefined,running:Promise<ReadyNativeSnapshotV1>|undefined,queued:Promise<ReadyNativeSnapshotV1>|undefined,sequence=0;
 const drop=():void=>{const gone=thread;thread=undefined;void gone?.terminate();};
 const look=(extra:readonly string[]):Promise<ReadyNativeSnapshotV1>=>new Promise((resolve,reject)=>{
  if(input.signal?.aborted)return reject(input.signal.reason);
  const worker=thread??=new Worker(join(import.meta.dir,"🧵️thread","🟦️.ts")),id=++sequence;
  let at:ReadyNativeProgressV1={phase:"listing",done:0,total:0};
  const notice=setInterval(()=>{
   const fill=(text:string)=>text.replace(/\{(\w+)\}/gu,(_all,name:string)=>String(at[name as keyof ReadyNativeProgressV1]));
   input.say?.(`${fill(policy.texts.scanning[at.phase].en)} / ${fill(policy.texts.scanning[at.phase].de)}`);
  },policy.progressMilliseconds);
  const settle=():void=>{clearInterval(notice);worker.off("message",answer);worker.off("error",fail);worker.off("exit",ended);input.signal?.removeEventListener("abort",abort);worker.unref();};
  const fail=(error:Error):void=>{settle();drop();reject(error);};
  const ended=():void=>fail(new Error("the native snapshot thread ended"));
  const abort=():void=>fail(input.signal!.reason as Error);
  const answer=(message:ReadyNativeAnswerV1):void=>{
   if(message.id!==id)return;
   if(message.progress!==undefined){at=message.progress;return;}
   if(message.snapshot===undefined)return fail(new Error(message.failure));
   settle();
   resolve(latest=Object.freeze({inputs:message.snapshot.inputs,hashes:new Map(message.snapshot.hashes)}));
  };
  worker.on("message",answer);worker.on("error",fail);worker.on("exit",ended);input.signal?.addEventListener("abort",abort,{once:true});
  worker.ref();worker.postMessage({id,root:input.root,extra} satisfies ReadyNativeRequestV1);
 });
 const refresh=(extra:readonly string[]):Promise<ReadyNativeSnapshotV1>=>{
  if(running===undefined)return running=look(extra).finally(()=>{running=undefined;});
  return queued??=running.then(()=>undefined,()=>undefined).then(()=>{queued=undefined;return refresh(extra);});
 };
 return Object.freeze({refresh,latest:()=>latest});
}
