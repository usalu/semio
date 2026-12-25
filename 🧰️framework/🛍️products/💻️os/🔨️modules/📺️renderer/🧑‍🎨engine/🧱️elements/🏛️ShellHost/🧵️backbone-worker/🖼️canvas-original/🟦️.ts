import { decodeBackboneWorkerResponse,encodeBackboneWorkerRequest,type BackboneWorkerResponse } from "@semio-tech/framework/backbone";
import type { CanvasOriginalPort,CanvasOriginalRequest,CanvasOriginalSelector } from "../../../📐️Canvas2dHost/📦️original-port/🟦️.ts";

type Reply=Extract<BackboneWorkerResponse,{kind:"canvas-original-reply"}>;
let sequence=0;
/** 🚏️ Opens one port holds behind its active read. */
const CANVAS_ORIGINAL_QUEUE=3;
/** 🛂️ Binds canvas reads to one existing document worker owner and never opens a parallel socket. */
export function workerCanvasOriginalPort(worker:Worker,scope:{readonly spaceId:string;readonly documentId:string;readonly clientInstanceId:string},current:()=>boolean):CanvasOriginalPort {
 type Wait={resolve:(value:Reply)=>void;reject:(reason:Error)=>void;kind:"open"|"read";signal:AbortSignal;abort:()=>void};
 type Owner={id:string;signal:AbortSignal;abort:()=>void;wait:Wait|null;retiring:boolean;timer:ReturnType<typeof setTimeout>|null;verified:number;total:number|null};
 type Pending={selector:CanvasOriginalSelector;signal:AbortSignal;resolve:(value:CanvasOriginalRequest)=>void;reject:(reason:Error)=>void;abort:()=>void};
 let active:Owner|null=null,invalid=false;const queued:Pending[]=[];
 const isCurrent=()=>!invalid&&current();
 const send=(request:Parameters<typeof encodeBackboneWorkerRequest>[0])=>worker.postMessage({wire:encodeBackboneWorkerRequest(request)});
 const base=(owner:Owner)=>({...scope,operationId:owner.id});
 const clearTimer=(owner:Owner)=>{if(owner.timer!==null)clearTimeout(owner.timer);owner.timer=null;};
 const removeWait=(owner:Owner)=>{const wait=owner.wait;owner.wait=null;if(wait)wait.signal.removeEventListener("abort",wait.abort);return wait;};
 const revoke=(reason:Error)=>{if(invalid)return;invalid=true;const owner=active;active=null;if(owner){clearTimer(owner);owner.signal.removeEventListener("abort",owner.abort);removeWait(owner)?.reject(reason);}for(const item of queued.splice(0)){item.signal.removeEventListener("abort",item.abort);item.reject(Error("canvas-original.stale-owner"));}worker.removeEventListener("message",receive);worker.removeEventListener("error",workerFailed);worker.removeEventListener("messageerror",workerFailed);};
 const retire=(owner:Owner,reason:Error)=>{if(active!==owner||owner.retiring)return;clearTimer(owner);removeWait(owner)?.reject(reason);owner.retiring=true;try{send({kind:"canvas-original-cancel",...base(owner)});}catch{revoke(Error("canvas-original.unavailable"));return;}owner.timer=setTimeout(()=>revoke(Error("canvas-original.unavailable")),30000);};
 const arm=(owner:Owner)=>{clearTimer(owner);owner.timer=setTimeout(()=>retire(owner,Error("canvas-original.timeout")),30000);};
 const settled=(owner:Owner)=>{if(active!==owner)return;clearTimer(owner);owner.signal.removeEventListener("abort",owner.abort);removeWait(owner)?.reject(Error("canvas-original.unavailable"));active=null;worker.removeEventListener("message",receive);worker.removeEventListener("error",workerFailed);worker.removeEventListener("messageerror",workerFailed);pump();};
 const receive=(event:MessageEvent)=>{let response:BackboneWorkerResponse;try{response=event.data&&"wire" in event.data?decodeBackboneWorkerResponse(event.data.wire):event.data;}catch{return;}const owner=active;if(!owner||response.kind!=="canvas-original-reply"||response.documentId!==scope.documentId||response.clientInstanceId!==scope.clientInstanceId||response.operationId!==owner.id)return;
  if(response.status==="closed"||response.status==="failed"){settled(owner);return;}
  if(owner.retiring)return;if(!isCurrent()){retire(owner,Error("canvas-original.stale-owner"));return;}
  if(response.status==="progress"){const {verified,total}=response;if(owner.wait?.kind==="open"&&Number.isSafeInteger(verified)&&Number.isSafeInteger(total)&&verified!>owner.verified&&verified!<=total!&&(owner.total===null||owner.total===total)){owner.verified=verified!;owner.total=total!;arm(owner);}return;}
  const wait=removeWait(owner);if(!wait)return;clearTimer(owner);wait.resolve(response);
 };
 const workerFailed=()=>revoke(Error("canvas-original.unavailable"));
 const round=(owner:Owner,kind:"open"|"read",signal:AbortSignal,request:Parameters<typeof encodeBackboneWorkerRequest>[0])=>new Promise<Reply>((resolve,reject)=>{if(active!==owner||owner.retiring||owner.wait||!isCurrent()||signal.aborted){reject(Error("canvas-original.closed-or-busy"));return;}const abort=()=>retire(owner,Error("canvas-original.cancelled"));owner.wait={resolve,reject,kind,signal,abort};signal.addEventListener("abort",abort,{once:true});arm(owner);try{send(request);}catch{retire(owner,Error("canvas-original.unavailable"));}});
 const pump=():void=>{if(active)return;const item=queued.shift();if(!item)return;item.signal.removeEventListener("abort",item.abort);if(!isCurrent()||item.signal.aborted){item.reject(Error("canvas-original.stale-owner"));pump();return;}const owner:Owner={id:`canvas-${Date.now()}-${++sequence}`,signal:item.signal,abort:()=>{},wait:null,retiring:false,timer:null,verified:0,total:null};owner.abort=()=>retire(owner,Error("canvas-original.cancelled"));worker.addEventListener("message",receive);worker.addEventListener("error",workerFailed);worker.addEventListener("messageerror",workerFailed);active=owner;item.signal.addEventListener("abort",owner.abort,{once:true});
  void round(owner,"open",item.signal,{kind:"canvas-original-open",...base(owner),linkId:item.selector.linkId}).then(opened=>{if(opened.status!=="opened"||opened.hash===undefined||opened.length===undefined){retire(owner,Error("canvas-original.invalid-open"));item.reject(Error("canvas-original.invalid-open"));return;}item.resolve({hash:opened.hash,length:opened.length,read:async(offset,length,signal)=>{const page=await round(owner,"read",signal,{kind:"canvas-original-read",...base(owner),offset,length});if(page.status!=="page"||page.offset!==offset||!page.bytes){retire(owner,Error("canvas-original.invalid-page"));throw Error("canvas-original.invalid-page");}return Uint8Array.from(page.bytes);},cancel:()=>retire(owner,Error("canvas-original.cancelled"))});},error=>item.reject(error));
 };
 return {isCurrent,open:(selector,signal)=>new Promise<CanvasOriginalRequest>((resolve,reject)=>{if(!isCurrent()||signal.aborted){reject(Error("canvas-original.stale-owner"));return;}if(queued.length>=CANVAS_ORIGINAL_QUEUE){reject(Error("canvas-original.busy"));return;}const item:Pending={selector,signal,resolve,reject,abort:()=>{}};item.abort=()=>{const at=queued.indexOf(item);if(at<0)return;queued.splice(at,1);reject(Error("canvas-original.cancelled"));};queued.push(item);signal.addEventListener("abort",item.abort,{once:true});pump();})};
}
