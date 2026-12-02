import {Worker} from "node:worker_threads";
import {join} from "node:path";

/** 🪓️ The shutdown deadline of a process: a thread that is started with the process and, once told by `arm`, ends the process with SIGKILL after the given milliseconds if it is still alive. The in-process bound of a stop is a timer on the main thread and cannot fire while that thread is held; this one can. A runtime without worker threads returns a no-op (the launcher and the supervisor of the machine still end the child). Armed twice, the first deadline stands.
 * @see ./🧵️thread/🟦️.ts */
export function startSidecarDeadlineV1(pid:number=process.pid):Readonly<{arm(milliseconds:number):void}>{
 let worker:Worker|undefined,armed=false;
 try{worker=new Worker(join(import.meta.dir,"🧵️thread","🟦️.ts"),{workerData:{pid}});worker.on("error",()=>undefined);worker.unref();}catch{worker=undefined;}
 return Object.freeze({arm(milliseconds:number){if(armed)return;armed=true;try{worker?.postMessage(Math.max(0,Math.floor(milliseconds)));}catch{}}});
}
