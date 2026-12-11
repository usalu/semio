import {beforeEach,describe,expect,it,vi} from "vitest";
import fixture from "../🔣️.json";
const h=vi.hoisted(()=>({state:null as any,sent:[] as any[],replies:[] as any[]}));
vi.mock("../../🧾️document-state/🟦️.ts",()=>({artifactState:()=>h.state,post:(value:unknown)=>h.replies.push(value)}));
vi.mock("../../🛰️hub-relay/🟦️.ts",()=>({sendWireFrame:(_state:unknown,frame:unknown)=>h.sent.push(frame)}));
import {canvasOriginalRequest,canvasOriginalFrame,disconnectCanvasOriginal} from "../🟦️.ts";
describe("canvas original Store routing",()=>{
 beforeEach(()=>{h.sent=[];h.replies=[];h.state={config:{documentId:fixture.documentId},openClientInstanceId:fixture.clientInstanceId,frontier:{document_id:fixture.documentId},hubActorReady:true,status:{remote:{kind:"live"}},socket:{readyState:WebSocket.OPEN}}});
 it("binds frontier, correlates pages and fails on socket loss",()=>{const base={documentId:fixture.documentId,spaceId:fixture.spaceId,clientInstanceId:fixture.clientInstanceId,operationId:fixture.operationId};canvasOriginalRequest({...base,kind:"canvas-original-open",linkId:fixture.linkId});const request_id=h.sent[0].OriginalOpen.request_id;expect(h.sent[0].OriginalOpen.frontier).toBe(h.state.frontier);canvasOriginalFrame(h.state,{OriginalOpened:{request_id,length:fixture.length,hash:Array(32).fill(fixture.hashByte)}});canvasOriginalRequest({...base,kind:"canvas-original-read",offset:0,length:fixture.length});canvasOriginalFrame(h.state,{OriginalPage:{request_id,offset:0,bytes:fixture.bytes}});expect(h.replies[1].bytes).toEqual(fixture.bytes);disconnectCanvasOriginal(h.state,h.state.socket);expect(h.replies.at(-1).status).toBe("failed")});
});
