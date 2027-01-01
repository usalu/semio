/** 🧰 Runs the built dedicated-worker message entry in a platform worker thread. */
import {parentPort,workerData} from "node:worker_threads";
const scope=globalThis as typeof globalThis & {
 WorkerGlobalScope:typeof WorkerGlobalScope;
 postMessage:(value:unknown)=>void;
 onmessage:(event:{data:unknown})=>void;
};
class DedicatedWorkerEnvironment {
 static [Symbol.hasInstance](target:unknown){return target===scope;}
}
scope.WorkerGlobalScope=DedicatedWorkerEnvironment as unknown as typeof WorkerGlobalScope;
scope.postMessage=value=>parentPort!.postMessage(value);
await import(workerData.workerUrl);
parentPort!.on("message",data=>scope.onmessage({data}));
