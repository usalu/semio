/** 🧵 Presents the ordinary IFC worker as a browser-style test transport. */
import {Worker as Thread} from "node:worker_threads";
import {pathToFileURL} from "node:url";
import {resolve} from "node:path";

export class LabelWorkerThread {
 onmessage?: (event: {data:unknown})=>void;
 onerror?: (error:Error)=>void;
 onmessageerror?: (error:Error)=>void;
 readonly #thread:Thread;

 constructor(sourceRoot:string){
  this.#thread=new Thread(new URL("./ifc-deferred-edition-thread.ts",import.meta.url),{
   workerData:{workerUrl:pathToFileURL(resolve(sourceRoot,"edition-worker.ts")).href},
  });
  this.#thread.on("message",data=>this.onmessage?.({data}));
  this.#thread.on("error",error=>this.onerror?.(error));
  this.#thread.on("messageerror",error=>this.onmessageerror?.(error));
 }

 postMessage(value:unknown,transfer?:Parameters<Thread["postMessage"]>[1]):void {
  this.#thread.postMessage(value,transfer);
 }

 terminate():void {
  void this.#thread.terminate();
 }
}
