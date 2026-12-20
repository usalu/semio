import { decodeOriginalServer, encodeOriginalClient, type OriginalClient, type OriginalServer } from "@semio-tech/framework-replication";
import type { BackboneWorkerRequest } from "../../../../🟦️";
import { artifactState, post, type ArtifactState } from "../🧾️document-state/🟦️.ts";

type CanvasRequest=Extract<BackboneWorkerRequest,{kind:"canvas-original-open"|"canvas-original-read"|"canvas-original-cancel"}>;
export type OriginalReadReceipt = { kind:"progress"; verified:number; total:number } | { kind:"opened"; length:number; hash:readonly number[] } | { kind:"page"; offset:number; bytes:readonly number[] } | { kind:"closed" } | { kind:"missing"; linkKnown:boolean } | { kind:"failed"; code:string };
export type OriginalReadSink = (receipt:OriginalReadReceipt)=>void;
type Owner={client:string;operation:string;request:number;socket:WebSocket;pending:{offset:number;length:number}|null;sink?:OriginalReadSink;closing:boolean;closed:boolean;failed:boolean};
type Queued={message:Extract<CanvasRequest,{kind:"canvas-original-open"}>;sink?:OriginalReadSink;socket:WebSocket;frontier:string};
const owners=new WeakMap<ArtifactState,Owner>();const queued=new WeakMap<ArtifactState,Queued>();let next=1;
function reply(state:ArtifactState,owner:Owner,status:"opened"|"page"|"closed"|"failed"|"progress",fields:{hash?:string;length?:number;offset?:number;bytes?:readonly number[];verified?:number;total?:number}={}):void {post({kind:"canvas-original-reply",documentId:state.config.documentId,clientInstanceId:owner.client,operationId:owner.operation,status,...fields});}
function deny(state:ArtifactState,client:string,operation:string,sink:OriginalReadSink|undefined,code:string):void {if(sink)sink({kind:"failed",code});else post({kind:"canvas-original-reply",documentId:state.config.documentId,clientInstanceId:client,operationId:operation,status:"failed"});}
function deliverClosed(state:ArtifactState,owner:Owner):void {if(owner.failed){if(!owner.sink)reply(state,owner,"failed");}else if(owner.sink)owner.sink({kind:"closed"});else reply(state,owner,"closed");}
function send(state:ArtifactState,owner:Owner,frame:OriginalClient):boolean {try{const text=encodeOriginalClient(frame);if(!text||state.socket!==owner.socket||owner.socket.readyState!==WebSocket.OPEN)throw Error("original socket unavailable");owner.socket.send(text);return true;}catch{if(!owner.failed&&owner.sink)owner.sink({kind:"failed",code:"Unavailable"});owner.closing=true;owner.failed=true;try{owner.socket.close();}catch{}return false;}}
function startQueued(state:ArtifactState):void {const wait=queued.get(state);if(!wait)return;queued.delete(state);if(state.socket!==wait.socket||state.socket?.readyState!==WebSocket.OPEN||!state.hubActorReady||state.status.remote.kind!=="live"||state.openClientInstanceId!==wait.message.clientInstanceId){deny(state,wait.message.clientInstanceId,wait.message.operationId,wait.sink,"Unavailable");return;}if(!state.frontier||JSON.stringify(state.frontier)!==wait.frontier){deny(state,wait.message.clientInstanceId,wait.message.operationId,wait.sink,"StaleFrontier");return;}canvasOriginalRequest(wait.message,wait.sink);}
function fail(state:ArtifactState,owner:Owner,code:string):void {if(owner.closing)return;owner.failed=true;owner.closing=true;if(owner.sink)owner.sink({kind:"failed",code});send(state,owner,{OriginalCancel:{request_id:owner.request}});}
/** 🛂️ Admits a canvas original only on the current document actor and committed frontier. */
export function canvasOriginalRequest(message:CanvasRequest,sink?:OriginalReadSink):void {
 const state=artifactState(message.documentId,message.spaceId);if(!state || state.openClientInstanceId!==message.clientInstanceId){sink?.({kind:"failed",code:"Unavailable"});return;}
 const active=owners.get(state);
 if(message.kind==="canvas-original-open"){
  const valid=typeof message.operationId==="string"&&message.operationId.length>0&&message.operationId.length<=128&&typeof message.linkId==="string"&&new TextEncoder().encode(message.linkId).length>0&&new TextEncoder().encode(message.linkId).length<=256;
  if(active&&valid&&state.frontier&&!active.closing&&!active.closed&&!queued.has(state)&&Boolean(active.sink)!==Boolean(sink)&&active.client===message.clientInstanceId&&active.operation!==message.operationId&&active.socket===state.socket){queued.set(state,{message,sink,socket:active.socket,frontier:JSON.stringify(state.frontier)});return;}
  if(active || !valid || !state.frontier || !state.hubActorReady || state.status.remote.kind!=="live" || !state.socket || state.socket.readyState!==WebSocket.OPEN || next>Number.MAX_SAFE_INTEGER){if(sink)sink({kind:"failed",code:"Unavailable"});else post({kind:"canvas-original-reply",documentId:message.documentId,clientInstanceId:message.clientInstanceId,operationId:message.operationId,status:"failed"});return;}
  const owner:Owner={client:message.clientInstanceId,operation:message.operationId,request:next++,socket:state.socket,pending:null,sink,closing:false,closed:false,failed:false};owners.set(state,owner);send(state,owner,{OriginalOpen:{request_id:owner.request,link_id:message.linkId,frontier:state.frontier}});return;
 }
 const wait=queued.get(state);if(wait&&wait.message.clientInstanceId===message.clientInstanceId&&wait.message.operationId===message.operationId&&wait.sink===sink){if(message.kind==="canvas-original-cancel"){queued.delete(state);if(sink)sink({kind:"closed"});else post({kind:"canvas-original-reply",documentId:message.documentId,clientInstanceId:message.clientInstanceId,operationId:message.operationId,status:"closed"});}else deny(state,message.clientInstanceId,message.operationId,sink,"Unavailable");return;}
 if(!active || active.sink!==sink || active.client!==message.clientInstanceId || active.operation!==message.operationId || active.socket!==state.socket){sink?.({kind:"failed",code:"Unavailable"});return;}
 if(message.kind==="canvas-original-cancel"){if(active.closed){owners.delete(state);deliverClosed(state,active);startQueued(state);}else if(!active.closing){active.closing=true;send(state,active,{OriginalCancel:{request_id:active.request}});}return;}
 if(active.closing||active.closed)return;
 if(active.pending || !Number.isSafeInteger(message.offset) || message.offset<0 || !Number.isInteger(message.length) || message.length<1 || message.length>16384 || !Number.isSafeInteger(message.offset+message.length)){fail(state,active,"InvalidRequest");return;}
 active.pending={offset:message.offset,length:message.length};send(state,active,{OriginalRead:{request_id:active.request,offset:message.offset,length:message.length}});
}
/** 📬️ Correlates a bounded response to the exact live socket owner. */
export function canvasOriginalFrame(state:ArtifactState,frame:OriginalServer):boolean {
 let id:number|undefined;
 if("OriginalOpened" in frame)id=frame.OriginalOpened.request_id;else if("OriginalPage" in frame)id=frame.OriginalPage.request_id;else if("OriginalProgress" in frame)id=frame.OriginalProgress.request_id;else if("OriginalClosed" in frame)id=frame.OriginalClosed.request_id;else if("OriginalMissing" in frame)id=frame.OriginalMissing.request_id;else if("OriginalError" in frame)id=frame.OriginalError.request_id;else return false;
 const owner=owners.get(state);if(!owner || owner.request!==id || owner.socket!==state.socket)return true;
 if("OriginalProgress" in frame){const {verified_bytes:verified,total_bytes:total}=frame.OriginalProgress;if(!owner.closing&&Number.isSafeInteger(verified)&&Number.isSafeInteger(total)&&verified>=0&&verified<=total){if(owner.sink)owner.sink({kind:"progress",verified,total});else reply(state,owner,"progress",{verified,total});}return true;}
 if("OriginalOpened" in frame){const v=frame.OriginalOpened;if(owner.closing)return true;if(owner.sink){owner.sink({kind:"opened",length:v.length,hash:v.hash});return true;}reply(state,owner,"opened",{length:v.length,hash:"blake3:"+v.hash.map(b=>b.toString(16).padStart(2,"0")).join("")});return true;}
 if("OriginalPage" in frame){const v=frame.OriginalPage;if(owner.closing)return true;if(!owner.pending || owner.pending.offset!==v.offset || owner.pending.length!==v.bytes.length){fail(state,owner,"Corrupt");return true;}owner.pending=null;if(owner.sink){owner.sink({kind:"page",offset:v.offset,bytes:v.bytes});return true;}reply(state,owner,"page",{offset:v.offset,bytes:v.bytes});return true;}
 if("OriginalClosed" in frame){owner.closed=true;if(owner.pending&&!owner.closing){owners.delete(state);deny(state,owner.client,owner.operation,owner.sink,"Unavailable");startQueued(state);return true;}if(owner.closing){owners.delete(state);deliverClosed(state,owner);startQueued(state);}return true;}
 owners.delete(state);if(owner.failed){if(!owner.sink)reply(state,owner,"failed");}else if(owner.sink){if("OriginalMissing" in frame)owner.sink({kind:"missing",linkKnown:frame.OriginalMissing.link_known});else if("OriginalError" in frame)owner.sink({kind:"failed",code:frame.OriginalError.code});}else reply(state,owner,"failed");startQueued(state);return true;
}
/** 🔌️ Socket loss invalidates its active original and wakes the waiting mounted port. */
export function disconnectCanvasOriginal(state:ArtifactState,socket:WebSocket):void {const owner=owners.get(state);if(owner?.socket===socket){owners.delete(state);if(!owner.failed||!owner.sink)deny(state,owner.client,owner.operation,owner.sink,"Unavailable");const wait=queued.get(state);if(wait){queued.delete(state);deny(state,wait.message.clientInstanceId,wait.message.operationId,wait.sink,"Unavailable");}}}

/** 📩️ Decodes original-read replies only from the active document socket. */
export function canvasOriginalText(state: ArtifactState, socket: WebSocket, text: string): boolean {
 if (state.socket !== socket) return false;
 const frame = decodeOriginalServer(text);
 return frame ? canvasOriginalFrame(state, frame) : false;
}
