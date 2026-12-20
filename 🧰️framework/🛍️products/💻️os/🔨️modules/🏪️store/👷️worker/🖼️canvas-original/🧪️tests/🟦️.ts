import {beforeEach,describe,expect,it,vi} from "vitest";
import fixture from "../🔣️.json";
const h=vi.hoisted(()=>({state:null as any,sent:[] as any[],replies:[] as any[],refuseSend:false}));
vi.mock("../../🧾️document-state/🟦️.ts",()=>({artifactState:()=>h.state,post:(value:unknown)=>h.replies.push(value)}));
import {canvasOriginalRequest,canvasOriginalFrame,canvasOriginalText,disconnectCanvasOriginal} from "../🟦️.ts";
describe("canvas original Store routing",()=>{
 beforeEach(()=>{h.sent=[];h.replies=[];h.refuseSend=false;h.state={config:{documentId:fixture.documentId},openClientInstanceId:fixture.clientInstanceId,frontier:{document_id:fixture.documentId,head_edit_ordinal:0,head_edit_id:"",last_commit_seq:0,chain_hash:Array(32).fill(0)},hubActorReady:true,status:{remote:{kind:"live"}},socket:{readyState:WebSocket.OPEN,send:(text:string)=>{if(h.refuseSend)throw Error("transport refused");h.sent.push(JSON.parse(text));},close:()=>{}}}});
 it("sends and receives bounded original messages on the exact live socket",()=>{
  const base={documentId:fixture.documentId,spaceId:fixture.spaceId,clientInstanceId:fixture.clientInstanceId,operationId:fixture.operationId};
  canvasOriginalRequest({...base,kind:"canvas-original-open",linkId:fixture.linkId});
  const request_id=h.sent[0].OriginalOpen.request_id;
  const reply=JSON.stringify({OriginalOpened:{request_id,length:fixture.length,hash:Array(32).fill(fixture.hashByte)}});
  expect(canvasOriginalText(h.state,{readyState:WebSocket.OPEN} as WebSocket,reply)).toBe(false);
  expect(canvasOriginalText(h.state,h.state.socket,'{"OriginalOpened":{"request_id":1}}')).toBe(false);
  expect(canvasOriginalText(h.state,h.state.socket,reply)).toBe(true);
  expect(h.replies.at(-1).status).toBe("opened");
 });
 it("binds frontier, correlates pages and fails on socket loss",()=>{const base={documentId:fixture.documentId,spaceId:fixture.spaceId,clientInstanceId:fixture.clientInstanceId,operationId:fixture.operationId};canvasOriginalRequest({...base,kind:"canvas-original-open",linkId:fixture.linkId});const request_id=h.sent[0].OriginalOpen.request_id;expect(h.sent[0].OriginalOpen.frontier).toEqual(h.state.frontier);canvasOriginalFrame(h.state,{OriginalOpened:{request_id,length:fixture.length,hash:Array(32).fill(fixture.hashByte)}});canvasOriginalRequest({...base,kind:"canvas-original-read",offset:0,length:fixture.length});canvasOriginalFrame(h.state,{OriginalPage:{request_id,offset:0,bytes:fixture.bytes}});expect(h.replies[1].bytes).toEqual(fixture.bytes);disconnectCanvasOriginal(h.state,h.state.socket);expect(h.replies.at(-1).status).toBe("failed")});
 it("binds private source receipts to their original sink until Hub confirms close",()=>{
  const base={documentId:fixture.documentId,spaceId:fixture.spaceId,clientInstanceId:fixture.clientInstanceId,operationId:fixture.operationId};
  const owned:any[]=[],foreign:any[]=[];const sink=(value:unknown)=>owned.push(value),other=(value:unknown)=>foreign.push(value);
  canvasOriginalRequest({...base,kind:"canvas-original-open",linkId:fixture.linkId},sink);const request_id=h.sent[0].OriginalOpen.request_id;
  canvasOriginalRequest({...base,kind:"canvas-original-read",offset:0,length:fixture.length},other);
  expect(foreign[0].kind).toBe("failed");expect(h.sent).toHaveLength(1);
  canvasOriginalFrame(h.state,{OriginalProgress:{request_id,verified_bytes:1,total_bytes:fixture.length}});
  canvasOriginalFrame(h.state,{OriginalOpened:{request_id,length:fixture.length,hash:Array(32).fill(fixture.hashByte)}});
  canvasOriginalRequest({...base,kind:"canvas-original-cancel"},sink);
  expect(owned.map(row=>row.kind)).toEqual(["progress","opened"]);
  canvasOriginalFrame(h.state,{OriginalClosed:{request_id}});
  expect(owned.at(-1).kind).toBe("closed");expect(h.replies).toEqual([]);
 });
 it("retains public ownership through cancellation and ignores in-flight frames",()=>{
  const base={documentId:fixture.documentId,spaceId:fixture.spaceId,clientInstanceId:fixture.clientInstanceId,operationId:fixture.operationId};
  canvasOriginalRequest({...base,kind:"canvas-original-open",linkId:fixture.linkId});const request_id=h.sent[0].OriginalOpen.request_id;
  canvasOriginalRequest({...base,kind:"canvas-original-read",offset:0,length:fixture.length});
  canvasOriginalRequest({...base,kind:"canvas-original-cancel"});
  expect(h.replies).toEqual([]);
  canvasOriginalFrame(h.state,{OriginalProgress:{request_id,verified_bytes:1,total_bytes:fixture.length}});
  canvasOriginalFrame(h.state,{OriginalOpened:{request_id,length:fixture.length,hash:Array(32).fill(fixture.hashByte)}});
  canvasOriginalFrame(h.state,{OriginalPage:{request_id,offset:0,bytes:fixture.bytes}});
  canvasOriginalRequest({...base,kind:"canvas-original-read",offset:0,length:fixture.length});
  expect(h.replies).toEqual([]);
  canvasOriginalRequest({...base,operationId:"other",kind:"canvas-original-open",linkId:fixture.linkId});
  expect(h.replies.map(row=>row.status)).toEqual(["failed"]);
  canvasOriginalFrame(h.state,{OriginalClosed:{request_id}});
  expect(h.replies.map(row=>row.status)).toEqual(["failed","closed"]);
  canvasOriginalRequest({...base,operationId:"next",kind:"canvas-original-open",linkId:fixture.linkId});
  expect(h.sent.at(-1).OriginalOpen).toBeDefined();
 });
 it("forwards only bounded Hub progress to the exact public owner",()=>{
  const base={documentId:fixture.documentId,spaceId:fixture.spaceId,clientInstanceId:fixture.clientInstanceId,operationId:fixture.operationId};
  canvasOriginalRequest({...base,kind:"canvas-original-open",linkId:fixture.linkId});const request_id=h.sent[0].OriginalOpen.request_id;
  canvasOriginalFrame(h.state,{OriginalProgress:{request_id:request_id+1,verified_bytes:1,total_bytes:fixture.length}});
  canvasOriginalFrame(h.state,{OriginalProgress:{request_id,verified_bytes:fixture.length+1,total_bytes:fixture.length}});
  expect(h.replies).toEqual([]);
  canvasOriginalFrame(h.state,{OriginalProgress:{request_id,verified_bytes:1,total_bytes:fixture.length}});
  expect(h.replies).toEqual([{kind:"canvas-original-reply",documentId:fixture.documentId,clientInstanceId:fixture.clientInstanceId,operationId:fixture.operationId,status:"progress",verified:1,total:fixture.length}]);
 });
 it("preserves a real cancellation failure",()=>{
  const base={documentId:fixture.documentId,spaceId:fixture.spaceId,clientInstanceId:fixture.clientInstanceId,operationId:fixture.operationId};
  const replies:any[]=[];const sink=(value:unknown)=>replies.push(value);
  canvasOriginalRequest({...base,kind:"canvas-original-open",linkId:fixture.linkId},sink);const request_id=h.sent[0].OriginalOpen.request_id;
  canvasOriginalRequest({...base,kind:"canvas-original-cancel"},sink);
  canvasOriginalFrame(h.state,{OriginalOpened:{request_id,length:fixture.length,hash:Array(32).fill(fixture.hashByte)}});
  canvasOriginalFrame(h.state,{OriginalError:{request_id,code:"Unavailable"}});
  expect(replies).toEqual([{kind:"failed",code:"Unavailable"}]);
 });
 it("retains an automatic terminal until its owner closes",()=>{
  const base={documentId:fixture.documentId,spaceId:fixture.spaceId,clientInstanceId:fixture.clientInstanceId,operationId:fixture.operationId};
  const replies:any[]=[];const sink=(value:unknown)=>replies.push(value);
  canvasOriginalRequest({...base,kind:"canvas-original-open",linkId:fixture.linkId},sink);const request_id=h.sent[0].OriginalOpen.request_id;
  canvasOriginalFrame(h.state,{OriginalOpened:{request_id,length:fixture.length,hash:Array(32).fill(fixture.hashByte)}});
  for(let i=0;i<2;i++){canvasOriginalRequest({...base,kind:"canvas-original-read",offset:0,length:fixture.length},sink);canvasOriginalFrame(h.state,{OriginalPage:{request_id,offset:0,bytes:fixture.bytes}});}
  canvasOriginalFrame(h.state,{OriginalClosed:{request_id}});
  expect(replies.map(row=>row.kind)).toEqual(["opened","page","page"]);
  h.state.socket.readyState=WebSocket.CLOSED;
  const before=h.sent.length;canvasOriginalRequest({...base,kind:"canvas-original-cancel"},sink);
  expect(h.sent).toHaveLength(before);expect(replies.at(-1).kind).toBe("closed");
 });
 it.each(fixture.retirementCases)("keeps the failed $kind loan fenced until its real terminal",({kind,code})=>{
  const base={documentId:fixture.documentId,spaceId:fixture.spaceId,clientInstanceId:fixture.clientInstanceId,operationId:fixture.operationId};
  const replies:any[]=[];const sink=(value:unknown)=>replies.push(value);
  canvasOriginalRequest({...base,kind:"canvas-original-open",linkId:fixture.linkId},sink);const request_id=h.sent[0].OriginalOpen.request_id;
  if(kind==="invalid")canvasOriginalRequest({...base,kind:"canvas-original-read",offset:-1,length:1},sink);
  else{canvasOriginalRequest({...base,kind:"canvas-original-read",offset:0,length:fixture.length},sink);canvasOriginalFrame(h.state,{OriginalPage:{request_id,offset:1,bytes:fixture.bytes}});}
  expect(replies).toEqual([{kind:"failed",code}]);
  canvasOriginalRequest({...base,operationId:"other",kind:"canvas-original-open",linkId:fixture.linkId});expect(h.replies.at(-1).status).toBe("failed");
  canvasOriginalFrame(h.state,{OriginalClosed:{request_id}});expect(replies).toHaveLength(1);
  canvasOriginalRequest({...base,operationId:"next",kind:"canvas-original-open",linkId:fixture.linkId});expect(h.sent.at(-1).OriginalOpen).toBeDefined();
 });
 it("reports a premature server close instead of completing an outstanding page",()=>{
  const base={documentId:fixture.documentId,spaceId:fixture.spaceId,clientInstanceId:fixture.clientInstanceId,operationId:fixture.operationId};
  const replies:any[]=[];const sink=(value:unknown)=>replies.push(value);
  canvasOriginalRequest({...base,kind:"canvas-original-open",linkId:fixture.linkId},sink);const request_id=h.sent[0].OriginalOpen.request_id;
  canvasOriginalFrame(h.state,{OriginalOpened:{request_id,length:fixture.length,hash:Array(32).fill(fixture.hashByte)}});
  canvasOriginalRequest({...base,kind:"canvas-original-read",offset:0,length:fixture.length},sink);
  canvasOriginalFrame(h.state,{OriginalClosed:{request_id}});
  expect(replies.at(-1)).toEqual({kind:"failed",code:"Unavailable"});
 });
 it("recognizes automatic close after two multi-page passes and an empty source",()=>{
  const base={documentId:fixture.documentId,spaceId:fixture.spaceId,clientInstanceId:fixture.clientInstanceId,operationId:fixture.operationId};
  const replies:any[]=[];const sink=(value:unknown)=>replies.push(value);
  canvasOriginalRequest({...base,kind:"canvas-original-open",linkId:fixture.linkId},sink);let request_id=h.sent.at(-1).OriginalOpen.request_id;
  canvasOriginalFrame(h.state,{OriginalOpened:{request_id,length:fixture.length,hash:Array(32).fill(fixture.hashByte)}});
  for(let i=0;i<2;i++)for(const [offset,bytes] of [[0,fixture.bytes.slice(0,1)],[1,fixture.bytes.slice(1)]] as const){canvasOriginalRequest({...base,kind:"canvas-original-read",offset,length:bytes.length},sink);canvasOriginalFrame(h.state,{OriginalPage:{request_id,offset,bytes}});}
  canvasOriginalFrame(h.state,{OriginalClosed:{request_id}});canvasOriginalRequest({...base,kind:"canvas-original-cancel"},sink);expect(replies.at(-1).kind).toBe("closed");
  canvasOriginalRequest({...base,kind:"canvas-original-open",linkId:fixture.linkId},sink);request_id=h.sent.at(-1).OriginalOpen.request_id;
  canvasOriginalFrame(h.state,{OriginalOpened:{request_id,length:0,hash:Array(32).fill(fixture.hashByte)}});canvasOriginalFrame(h.state,{OriginalClosed:{request_id}});canvasOriginalRequest({...base,kind:"canvas-original-cancel"},sink);expect(replies.at(-1).kind).toBe("closed");
 });

 it.each(fixture.retirementCases)("reports a direct canvas $kind failure after terminal settlement",({kind,settlement})=>{
  const base={documentId:fixture.documentId,spaceId:fixture.spaceId,clientInstanceId:fixture.clientInstanceId,operationId:fixture.operationId};
  canvasOriginalRequest({...base,kind:"canvas-original-open",linkId:fixture.linkId});
  const requestId=h.sent[0].OriginalOpen.request_id;
  if(kind==="invalid")canvasOriginalRequest({...base,kind:"canvas-original-read",offset:-1,length:1});
  else{
   canvasOriginalRequest({...base,kind:"canvas-original-read",offset:0,length:fixture.length});
   canvasOriginalFrame(h.state,{OriginalPage:{request_id:requestId,offset:1,bytes:fixture.bytes}});
  }
  expect(h.sent.at(-1)).toEqual({OriginalCancel:{request_id:requestId}});
  expect(h.replies.map(row=>row.status)).toEqual(fixture.directRetirement.beforeSettlement);
  if(settlement==="closed")canvasOriginalFrame(h.state,{OriginalClosed:{request_id:requestId}});
  else disconnectCanvasOriginal(h.state,h.state.socket);
  expect(h.replies.map(row=>row.status)).toEqual(fixture.directRetirement.afterSettlement);
  expect(h.replies.every(row=>row.operationId===base.operationId)).toBe(true);
  canvasOriginalRequest({...base,operationId:"next",kind:"canvas-original-open",linkId:fixture.linkId});
  expect(h.sent.at(-1).OriginalOpen.request_id).toBeGreaterThan(requestId);
 });

 it("notifies a private owner once when its send fails",()=>{
  const base={documentId:fixture.documentId,spaceId:fixture.spaceId,clientInstanceId:fixture.clientInstanceId,operationId:fixture.operationId};
  const receipts:unknown[]=[],sink=(value:unknown)=>receipts.push(value);h.state.socket.close=vi.fn();
  canvasOriginalRequest({...base,kind:"canvas-original-open",linkId:fixture.linkId},sink);
  h.refuseSend=true;canvasOriginalRequest({...base,kind:"canvas-original-read",offset:0,length:1},sink);
  expect(receipts).toEqual([{kind:"failed",code:"Unavailable"}]);disconnectCanvasOriginal(h.state,h.state.socket);
  expect(receipts).toEqual([{kind:"failed",code:"Unavailable"}]);
 });
 it("keeps the previous loan fenced if a read and its cancel cannot be sent",()=>{
  const base={documentId:fixture.documentId,spaceId:fixture.spaceId,clientInstanceId:fixture.clientInstanceId,operationId:fixture.operationId};
  h.state.socket.close=vi.fn();
  canvasOriginalRequest({...base,kind:"canvas-original-open",linkId:fixture.linkId});
  const requestId=h.sent[0].OriginalOpen.request_id;
  h.refuseSend=true;
  canvasOriginalRequest({...base,kind:"canvas-original-read",offset:0,length:fixture.length});
  expect(h.state.socket.close).toHaveBeenCalledOnce();
  expect(h.replies).toEqual([]);
  h.refuseSend=false;
  canvasOriginalRequest({...base,operationId:"blocked",kind:"canvas-original-open",linkId:fixture.linkId});
  expect(h.sent).toHaveLength(1);
  disconnectCanvasOriginal(h.state,h.state.socket);
  expect(h.replies.map(row=>[row.operationId,row.status])).toEqual([["blocked","failed"],[base.operationId,"failed"]]);
  h.state.socket={readyState:WebSocket.OPEN,send:(text:string)=>h.sent.push(JSON.parse(text)),close:()=>{}};
  canvasOriginalRequest({...base,operationId:"next",kind:"canvas-original-open",linkId:fixture.linkId});
  expect(h.sent.at(-1).OriginalOpen.request_id).toBeGreaterThan(requestId);
 });

 it.each(fixture.readHandoffs.filter(row=>row.event==="terminal"))("hands the wire to the other consumer only after the $active reader settles",({active,wireOpens,receipt})=>{
  const base={documentId:fixture.documentId,spaceId:fixture.spaceId,clientInstanceId:fixture.clientInstanceId};
  const canvas={...base,operationId:"canvas"};
  const signed={...base,operationId:"signed"};
  const receipts:unknown[]=[];const sink=(value:unknown)=>receipts.push(value);
  const first=active==="canvas"?canvas:signed, second=active==="canvas"?signed:canvas;
  const firstSink=active==="canvas"?undefined:sink, secondSink=active==="canvas"?sink:undefined;
  canvasOriginalRequest({...first,kind:"canvas-original-open",linkId:fixture.linkId},firstSink);
  const firstId=h.sent[0].OriginalOpen.request_id;
  canvasOriginalRequest({...second,kind:"canvas-original-open",linkId:"second-image"},secondSink);
  expect(h.sent).toHaveLength(1);
  expect(h.replies).toEqual([]);
  expect(receipts).toEqual([]);
  canvasOriginalRequest({...first,kind:"canvas-original-cancel"},firstSink);
  expect(h.sent.at(-1)).toEqual({OriginalCancel:{request_id:firstId}});
  canvasOriginalFrame(h.state,{OriginalClosed:{request_id:firstId}});
  const secondId=h.sent.at(-1).OriginalOpen.request_id;
  expect(secondId).toBeGreaterThan(firstId);
  expect(h.sent.at(-1).OriginalOpen.link_id).toBe("second-image");
  canvasOriginalFrame(h.state,{OriginalOpened:{request_id:secondId,length:fixture.length,hash:Array(32).fill(fixture.hashByte)}});
  if(secondSink)expect(receipts.at(-1)).toMatchObject({kind:receipt});
  else expect(h.replies.at(-1)).toMatchObject({operationId:"canvas",status:receipt});
  expect(h.sent.filter(frame=>frame.OriginalOpen)).toHaveLength(wireOpens);
 });
 it.each(fixture.readHandoffs.filter(row=>row.event!=="terminal"))("settles a queued signed reader on $event without sending its open",({event:action,wireOpens,receipt,code})=>{
  const base={documentId:fixture.documentId,spaceId:fixture.spaceId,clientInstanceId:fixture.clientInstanceId};
  const first={...base,operationId:"canvas"}, second={...base,operationId:"signed"};
  const receipts:unknown[]=[];const sink=(value:unknown)=>receipts.push(value);
  canvasOriginalRequest({...first,kind:"canvas-original-open",linkId:fixture.linkId});
  const firstId=h.sent[0].OriginalOpen.request_id;
  canvasOriginalRequest({...second,kind:"canvas-original-open",linkId:"second-image"},sink);
  if(action==="cancel"){
   canvasOriginalRequest({...second,kind:"canvas-original-cancel"},sink);
   expect(h.sent).toHaveLength(1);
  }else if(action==="frontier")h.state.frontier={...h.state.frontier,last_commit_seq:1};
  if(action==="disconnect"){
   disconnectCanvasOriginal(h.state,h.state.socket);
   expect(h.sent).toHaveLength(1);
  }else{
   canvasOriginalRequest({...first,kind:"canvas-original-cancel"});
   canvasOriginalFrame(h.state,{OriginalClosed:{request_id:firstId}});
   expect(h.sent).toHaveLength(2);
  }
  expect(receipts).toEqual([code?{kind:receipt,code}:{kind:receipt}]);
  expect(h.sent.filter(frame=>frame.OriginalOpen)).toHaveLength(wireOpens);
 });

});
