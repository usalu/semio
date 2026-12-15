/** 🔌️ How a probe of the store root ended: `ok` (listed), `missing` (no directory, nothing mounted), `denied` (the system refuses the listing), `waiting-for-consent` (the root answers a `stat` but the listing never returns: the operating system holds every open of the volume until a consent prompt is answered, as macOS does for a network volume that a service has not been allowed to read) or `stalled` (not even the `stat` returns: a hard mount whose server does not answer). */
export type StoreAccessV1="ok"|"missing"|"denied"|"waiting-for-consent"|"stalled";

import schema from "../🧬️schema/🔣️.json" with {type:"json"};

type Pending={statted:boolean;done:Promise<StoreAccessV1>};
type Slot={worker:Worker;pending?:Pending;resolve?:(access:StoreAccessV1)=>void};

/** 🔌️ The code of the probe thread: the contract of a probe worker for `probeStoreAccessV1`, whose `workerSource` replaces it in tests (a worker that answers `statted` and then never again stands for a volume that waits for consent). */
export const storeAccessWorkerSourceV1=`import {opendirSync,statSync} from "node:fs";
const failure=error=>error&&(error.code==="EPERM"||error.code==="EACCES")?"denied":"missing";
self.onmessage=event=>{
 const root=event.data;
 try{if(!statSync(root).isDirectory()){self.postMessage("missing");return;}}catch(error){self.postMessage(failure(error));return;}
 self.postMessage("statted");
 try{
  const directory=opendirSync(root,{bufferSize:1});
  try{directory.readSync();}finally{directory.closeSync();}
  self.postMessage("ok");
 }catch(error){self.postMessage(failure(error));}
};`;

const slots=new Map<string,Slot>(),urls=new Map<string,string>();

/** 🧵️ The number of probe threads this process holds right now: at most `maximumIdleProbeWorkers` idle ones plus one per root whose probe is still blocked.
 * @see ../🧬️schema/🔣️.json `Policy` */
export const storeAccessWorkersV1=():number=>slots.size;

/** 🧵️ Ends the least recently used idle probe threads until one more fits under the bound: a thread whose probe is still blocked is never ended, because the next caller of that root must share it instead of starting another one, so a process with a single store keeps its single thread and a process that probes many distinct roots (a test that opens a fresh store per case) no longer leaks one thread, one event loop and one blob URL per root. */
function makeRoom():void{
 const {maximumIdleProbeWorkers}=schema.definitions.Policy.const;
 for(const [root,slot] of slots){
  if(slots.size<maximumIdleProbeWorkers)return;
  if(slot.pending!==undefined)continue;
  slots.delete(root);slot.worker.terminate();
 }
}

function slotOf(root:string,code:string):Slot{
 const existing=slots.get(root);
 if(existing!==undefined){slots.delete(root);slots.set(root,existing);return existing;}
 makeRoom();
 let url=urls.get(code);
 if(url===undefined){url=URL.createObjectURL(new Blob([code],{type:"text/javascript"}));urls.set(code,url);}
 const worker=new Worker(url) as Worker&Readonly<{unref():void}>,slot:Slot={worker};
 worker.unref();
 worker.onmessage=event=>{
  if(event.data==="statted"){if(slot.pending!==undefined)slot.pending.statted=true;return;}
  const finish=slot.resolve;slot.pending=undefined;slot.resolve=undefined;finish?.(event.data as StoreAccessV1);
 };
 worker.onerror=()=>{const finish=slot.resolve;slot.pending=undefined;slot.resolve=undefined;if(slots.get(root)===slot)slots.delete(root);worker.terminate();finish?.("stalled");};
 slots.set(root,slot);
 return slot;
}

/** 🔌️ Probes whether the store root can really be opened, from a worker thread that makes synchronous calls: a `stat` alone answers for a volume whose opens block, and a blocking call in the shared worker pool of the process would starve every other file operation, while here only the probe thread waits. One long-lived probe thread per root serves every call, and at most one probe is in flight (a blocked one is shared by every caller until it ends), and a probe that has not ended after `deadlineMilliseconds` is reported as `waiting-for-consent` (the `stat` answered) or `stalled` (it did not); the blocked thread is the only thing left behind.
 * @see ../🟦️.ts `storeGateV1` the gate that every synchronous touch of the store asks */
export async function probeStoreAccessV1(root:string,deadlineMilliseconds:number,workerSource:string=storeAccessWorkerSourceV1):Promise<StoreAccessV1>{
 const slot=slotOf(root,workerSource);
 if(slot.pending===undefined){
  const pending:Pending={statted:false,done:new Promise<StoreAccessV1>(finish=>{slot.resolve=finish;})};
  slot.pending=pending;slot.worker.postMessage(root);
 }
 const probe=slot.pending!;
 let timer:ReturnType<typeof setTimeout>|undefined;
 try{return await Promise.race([probe.done,new Promise<StoreAccessV1>(finish=>{timer=setTimeout(()=>{finish(probe.statted?"waiting-for-consent":"stalled");},deadlineMilliseconds);timer.unref?.();})]);}
 finally{clearTimeout(timer);}
}
