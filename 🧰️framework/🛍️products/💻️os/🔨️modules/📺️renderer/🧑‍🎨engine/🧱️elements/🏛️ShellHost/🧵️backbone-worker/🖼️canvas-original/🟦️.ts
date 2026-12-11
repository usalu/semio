import { decodeBackboneWorkerResponse,encodeBackboneWorkerRequest,type BackboneWorkerResponse } from "@semio-tech/framework/backbone";
import type { CanvasOriginalPort,CanvasOriginalRequest,CanvasOriginalSelector } from "../../../📐️Canvas2dHost/📦️original-port/🟦️.ts";

type Reply=Extract<BackboneWorkerResponse,{kind:"canvas-original-reply"}>;
let sequence=0;
/** 🛂️ Binds canvas reads to one existing document worker owner and never opens a parallel socket. */
export function workerCanvasOriginalPort(worker:Worker,scope:{readonly spaceId:string;readonly documentId:string;readonly clientInstanceId:string},isCurrent:()=>boolean):CanvasOriginalPort {
 return {isCurrent,open:async(selector:CanvasOriginalSelector,signal:AbortSignal):Promise<CanvasOriginalRequest>=>{
  if(!isCurrent()||signal.aborted)throw Error("canvas-original.stale-owner");
  const operationId=`canvas-${Date.now()}-${++sequence}`;let closed=false;let waiting:((reply:Reply)=>void)|null=null;let failure:((reason:Error)=>void)|null=null;
  const base={...scope,operationId};
  const send=(request:Parameters<typeof encodeBackboneWorkerRequest>[0])=>worker.postMessage({wire:encodeBackboneWorkerRequest(request)});
  const finish=()=>{if(closed)return;closed=true;worker.removeEventListener("message",receive);signal.removeEventListener("abort",abort);if(isCurrent())send({kind:"canvas-original-cancel",...base});failure?.(Error("canvas-original.cancelled"));waiting=null;failure=null;};
  const abort=()=>finish();
  const receive=(event:MessageEvent)=>{let response:BackboneWorkerResponse;try{response=event.data && "wire" in event.data?decodeBackboneWorkerResponse(event.data.wire):event.data}catch{return}if(response.kind!=="canvas-original-reply"||response.documentId!==scope.documentId||response.clientInstanceId!==scope.clientInstanceId||response.operationId!==operationId)return;if(!isCurrent()){finish();return}if(response.status==="failed"||response.status==="closed"){failure?.(Error("canvas-original.unavailable"));finish();return}const resolve=waiting;waiting=null;failure=null;resolve?.(response);};
  const round=(request:Parameters<typeof encodeBackboneWorkerRequest>[0])=>new Promise<Reply>((resolve,reject)=>{if(closed||!isCurrent()||signal.aborted||waiting){reject(Error("canvas-original.closed-or-busy"));return}waiting=resolve;failure=reject;try{send(request)}catch(error){waiting=null;failure=null;reject(error)}});
  worker.addEventListener("message",receive);signal.addEventListener("abort",abort,{once:true});
  try {const opened=await round({kind:"canvas-original-open",...base,linkId:selector.linkId});if(opened.status!=="opened"||opened.hash===undefined||opened.length===undefined)throw Error("canvas-original.invalid-open");return {hash:opened.hash,length:opened.length,read:async(offset,length,readSignal)=>{if(readSignal.aborted)throw Error("canvas-original.cancelled");const page=await round({kind:"canvas-original-read",...base,offset,length});if(page.status!=="page"||page.offset!==offset||!page.bytes)throw Error("canvas-original.invalid-page");return Uint8Array.from(page.bytes)},cancel:finish};}catch(error){finish();throw error;}
 }};
}
