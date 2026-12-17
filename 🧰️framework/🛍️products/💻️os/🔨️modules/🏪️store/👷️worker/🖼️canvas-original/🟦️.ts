import type { ServerFrame } from "@semio-tech/framework-replication";
import type { BackboneWorkerRequest } from "../../../../🟦️";
import { artifactState, post, type ArtifactState } from "../🧾️document-state/🟦️.ts";
import { sendWireFrame } from "../🛰️hub-relay/🟦️.ts";

type CanvasRequest=Extract<BackboneWorkerRequest,{kind:"canvas-original-open"|"canvas-original-read"|"canvas-original-cancel"}>;
export type OriginalReadReceipt = { kind:"progress"; verified:number; total:number } | { kind:"opened"; length:number; hash:readonly number[] } | { kind:"page"; offset:number; bytes:readonly number[] } | { kind:"closed" } | { kind:"missing"; linkKnown:boolean } | { kind:"failed"; code:string };
export type OriginalReadSink = (receipt:OriginalReadReceipt)=>void;
type Owner={client:string;operation:string;request:number;socket:WebSocket;pending:{offset:number;length:number}|null;sink?:OriginalReadSink;closing:boolean;closed:boolean};
const owners=new WeakMap<ArtifactState,Owner>();let next=1;
function reply(state:ArtifactState,owner:Owner,status:"opened"|"page"|"closed"|"failed",fields:{hash?:string;length?:number;offset?:number;bytes?:readonly number[]}={}):void {post({kind:"canvas-original-reply",documentId:state.config.documentId,clientInstanceId:owner.client,operationId:owner.operation,status,...fields});}
/** 🛂️ Admits a canvas original only on the current document actor and committed frontier. */
export function canvasOriginalRequest(message:CanvasRequest,sink?:OriginalReadSink):void {
 const state=artifactState(message.documentId,message.spaceId);if(!state || state.openClientInstanceId!==message.clientInstanceId){sink?.({kind:"failed",code:"Unavailable"});return;}
 const active=owners.get(state);
 if(message.kind==="canvas-original-open"){
  const valid=typeof message.operationId==="string"&&message.operationId.length>0&&message.operationId.length<=128&&typeof message.linkId==="string"&&new TextEncoder().encode(message.linkId).length>0&&new TextEncoder().encode(message.linkId).length<=256;
  if(active || !valid || !state.frontier || !state.hubActorReady || state.status.remote.kind!=="live" || !state.socket || state.socket.readyState!==WebSocket.OPEN || next>Number.MAX_SAFE_INTEGER){if(sink)sink({kind:"failed",code:"Unavailable"});else post({kind:"canvas-original-reply",documentId:message.documentId,clientInstanceId:message.clientInstanceId,operationId:message.operationId,status:"failed"});return;}
  const owner:Owner={client:message.clientInstanceId,operation:message.operationId,request:next++,socket:state.socket,pending:null,sink,closing:false,closed:false};owners.set(state,owner);sendWireFrame(state,{OriginalOpen:{request_id:owner.request,link_id:message.linkId,frontier:state.frontier}},"command");return;
 }
 if(!active || active.client!==message.clientInstanceId || active.operation!==message.operationId || active.socket!==state.socket){sink?.({kind:"failed",code:"Unavailable"});return;}
 if(message.kind==="canvas-original-cancel"){if(active.closed){owners.delete(state);if(active.sink)active.sink({kind:"closed"});else reply(state,active,"closed");}else if(!active.closing){active.closing=true;sendWireFrame(state,{OriginalCancel:{request_id:active.request}},"command");}return;}
 if(active.pending || !Number.isSafeInteger(message.offset) || message.offset<0 || !Number.isInteger(message.length) || message.length<1 || message.length>16384 || !Number.isSafeInteger(message.offset+message.length)){if(active.sink)active.sink({kind:"failed",code:"InvalidRequest"});else reply(state,active,"failed");active.closing=true;sendWireFrame(state,{OriginalCancel:{request_id:active.request}},"command");return;}
 active.pending={offset:message.offset,length:message.length};sendWireFrame(state,{OriginalRead:{request_id:active.request,offset:message.offset,length:message.length}},"command");
}
/** 📬️ Correlates a bounded response to the exact live socket owner. */
export function canvasOriginalFrame(state:ArtifactState,frame:ServerFrame):boolean {
 if(typeof frame==="string")return false;let id:number|undefined;
 if("OriginalOpened" in frame)id=frame.OriginalOpened.request_id;else if("OriginalPage" in frame)id=frame.OriginalPage.request_id;else if("OriginalProgress" in frame)id=frame.OriginalProgress.request_id;else if("OriginalClosed" in frame)id=frame.OriginalClosed.request_id;else if("OriginalMissing" in frame)id=frame.OriginalMissing.request_id;else if("OriginalError" in frame)id=frame.OriginalError.request_id;else return false;
 const owner=owners.get(state);if(!owner || owner.request!==id || owner.socket!==state.socket)return true;
 if("OriginalProgress" in frame){if(!owner.closing)owner.sink?.({kind:"progress",verified:frame.OriginalProgress.verified_bytes,total:frame.OriginalProgress.total_bytes});return true;}
 if("OriginalOpened" in frame){const v=frame.OriginalOpened;if(owner.closing)return true;if(owner.sink){owner.sink({kind:"opened",length:v.length,hash:v.hash});return true;}reply(state,owner,"opened",{length:v.length,hash:"blake3:"+v.hash.map(b=>b.toString(16).padStart(2,"0")).join("")});return true;}
 if("OriginalPage" in frame){const v=frame.OriginalPage;if(owner.closing)return true;if(!owner.pending || owner.pending.offset!==v.offset || owner.pending.length!==v.bytes.length){if(owner.sink)owner.sink({kind:"failed",code:"Corrupt"});else reply(state,owner,"failed");owner.closing=true;sendWireFrame(state,{OriginalCancel:{request_id:owner.request}},"command");return true;}owner.pending=null;if(owner.sink){owner.sink({kind:"page",offset:v.offset,bytes:v.bytes});return true;}reply(state,owner,"page",{offset:v.offset,bytes:v.bytes});return true;}
 if("OriginalClosed" in frame){owner.closed=true;if(owner.closing){owners.delete(state);if(owner.sink)owner.sink({kind:"closed"});else reply(state,owner,"closed");}return true;}
 owners.delete(state);if(owner.sink){if("OriginalMissing" in frame)owner.sink({kind:"missing",linkKnown:frame.OriginalMissing.link_known});else if("OriginalError" in frame)owner.sink({kind:"failed",code:frame.OriginalError.code});}else reply(state,owner,"failed");return true;
}
/** 🔌️ Socket loss invalidates its active original and wakes the waiting mounted port. */
export function disconnectCanvasOriginal(state:ArtifactState,socket:WebSocket):void {const owner=owners.get(state);if(owner?.socket===socket){owners.delete(state);if(owner.sink)owner.sink({kind:"failed",code:"Unavailable"});else reply(state,owner,"failed");}}
