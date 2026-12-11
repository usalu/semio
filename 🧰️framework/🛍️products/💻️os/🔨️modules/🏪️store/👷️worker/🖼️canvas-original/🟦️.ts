import type { ServerFrame } from "@semio-tech/framework-replication";
import type { BackboneWorkerRequest } from "../../../../🟦️";
import { artifactState, post, type ArtifactState } from "../🧾️document-state/🟦️.ts";
import { sendWireFrame } from "../🛰️hub-relay/🟦️.ts";

type CanvasRequest=Extract<BackboneWorkerRequest,{kind:"canvas-original-open"|"canvas-original-read"|"canvas-original-cancel"}>;
type Owner={client:string;operation:string;request:number;socket:WebSocket;pending:{offset:number;length:number}|null};
const owners=new WeakMap<ArtifactState,Owner>();let next=1;
function reply(state:ArtifactState,owner:Owner,status:"opened"|"page"|"closed"|"failed",fields:{hash?:string;length?:number;offset?:number;bytes?:readonly number[]}={}):void {post({kind:"canvas-original-reply",documentId:state.config.documentId,clientInstanceId:owner.client,operationId:owner.operation,status,...fields});}
/** 🛂️ Admits a canvas original only on the current document actor and committed frontier. */
export function canvasOriginalRequest(message:CanvasRequest):void {
 const state=artifactState(message.documentId,message.spaceId);if(!state || state.openClientInstanceId!==message.clientInstanceId)return;
 const active=owners.get(state);
 if(message.kind==="canvas-original-open"){
  const valid=typeof message.operationId==="string"&&message.operationId.length>0&&message.operationId.length<=128&&typeof message.linkId==="string"&&new TextEncoder().encode(message.linkId).length>0&&new TextEncoder().encode(message.linkId).length<=256;
  if(active || !valid || !state.frontier || !state.hubActorReady || state.status.remote.kind!=="live" || !state.socket || state.socket.readyState!==WebSocket.OPEN || next>Number.MAX_SAFE_INTEGER){post({kind:"canvas-original-reply",documentId:message.documentId,clientInstanceId:message.clientInstanceId,operationId:message.operationId,status:"failed"});return;}
  const owner:Owner={client:message.clientInstanceId,operation:message.operationId,request:next++,socket:state.socket,pending:null};owners.set(state,owner);sendWireFrame(state,{OriginalOpen:{request_id:owner.request,link_id:message.linkId,frontier:state.frontier}},"command");return;
 }
 if(!active || active.client!==message.clientInstanceId || active.operation!==message.operationId || active.socket!==state.socket)return;
 if(message.kind==="canvas-original-cancel"){sendWireFrame(state,{OriginalCancel:{request_id:active.request}},"command");owners.delete(state);reply(state,active,"closed");return;}
 if(active.pending || !Number.isSafeInteger(message.offset) || message.offset<0 || !Number.isInteger(message.length) || message.length<1 || message.length>16384 || !Number.isSafeInteger(message.offset+message.length)){reply(state,active,"failed");sendWireFrame(state,{OriginalCancel:{request_id:active.request}},"command");owners.delete(state);return;}
 active.pending={offset:message.offset,length:message.length};sendWireFrame(state,{OriginalRead:{request_id:active.request,offset:message.offset,length:message.length}},"command");
}
/** 📬️ Correlates a bounded response to the exact live socket owner. */
export function canvasOriginalFrame(state:ArtifactState,frame:ServerFrame):boolean {
 if(typeof frame==="string")return false;let id:number|undefined;
 if("OriginalOpened" in frame)id=frame.OriginalOpened.request_id;else if("OriginalPage" in frame)id=frame.OriginalPage.request_id;else if("OriginalProgress" in frame)id=frame.OriginalProgress.request_id;else if("OriginalClosed" in frame)id=frame.OriginalClosed.request_id;else if("OriginalMissing" in frame)id=frame.OriginalMissing.request_id;else if("OriginalError" in frame)id=frame.OriginalError.request_id;else return false;
 const owner=owners.get(state);if(!owner || owner.request!==id || owner.socket!==state.socket)return true;
 if("OriginalProgress" in frame)return true;
 if("OriginalOpened" in frame){const v=frame.OriginalOpened;reply(state,owner,"opened",{length:v.length,hash:"blake3:"+v.hash.map(b=>b.toString(16).padStart(2,"0")).join("")});return true;}
 if("OriginalPage" in frame){const v=frame.OriginalPage;if(!owner.pending || owner.pending.offset!==v.offset || owner.pending.length!==v.bytes.length){reply(state,owner,"failed");sendWireFrame(state,{OriginalCancel:{request_id:owner.request}},"command");owners.delete(state);return true;}owner.pending=null;reply(state,owner,"page",{offset:v.offset,bytes:v.bytes});return true;}
 owners.delete(state);reply(state,owner,"failed");return true;
}
/** 🔌️ Socket loss invalidates its active original and wakes the waiting mounted port. */
export function disconnectCanvasOriginal(state:ArtifactState,socket:WebSocket):void {const owner=owners.get(state);if(owner?.socket===socket){owners.delete(state);reply(state,owner,"failed");}}
