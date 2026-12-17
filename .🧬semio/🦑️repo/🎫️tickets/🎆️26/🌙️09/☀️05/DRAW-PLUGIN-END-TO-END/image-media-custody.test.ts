/** 🧾 Exercises exact ordinary-media wire custody through the real exchange. */
import {test,expect} from "bun:test";
import Ajv from "ajv";
import {originalMediaRequest,originalMediaCrossing,readOriginalMediaAck} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-wire.ts";
import {createOriginalMediaExchange} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-exchange.ts";
const cases=await Bun.file(new URL("image-media-custody.json",import.meta.url)).json();
const schema=await Bun.file(new URL("image-media-custody.schema.json",import.meta.url)).json();
const loan={operationId:"0000000000000013",generation:"0000000000000007",instanceId:1,documentId:"drawing",baseRevision:"ab".repeat(32)};
const request=originalMediaRequest({loan,kind:1,maximumFileBytes:8388608},1);
const changed=(a:any,key:string)=>{const copy=structuredClone(a);switch(key){case "owner":copy.owner=2n;break;case "seq":copy.seq=10n;break;case "document":copy.loan.documentId="other";break;case "generation":copy.loan.generation="0000000000000008";break;case "revision":copy.loan.baseRevision="cd".repeat(32);break;case "page":copy.pageIndex=1;break;case "extent":copy.extent++;break;}return copy;};
test("receipts bind the entire loan, owner, sequence, page and extent",()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const crossing=originalMediaCrossing(request,1n,9n,4,{kind:"page",loan,index:0,byteLength:4},new Uint8Array(4));
 const ack={...crossing.identity,result:"accepted"};
 for(const row of cases){const status={tag:"original-media-ack",val:changed(ack,row.change)};if(row.expected==="accepted")expect(readOriginalMediaAck(status,crossing.identity)).toBe("accepted");else expect(()=>readOriginalMediaAck(status,crossing.identity)).toThrow("original-media.foreign-ack");}
 expect(()=>originalMediaCrossing(request,1n,9n,4,{kind:"begin",loan:{...loan,documentId:"other"},byteLength:4,name:"x.png",mediaType:"image/png"})).toThrow("original-media.changed-request");
});
function driver(){let live=true,active=true;const log:string[]=[],attempt=new Map<string,number>();let performed=0,settled=0,credit=0;return {log,get performed(){return performed},get settled(){return settled},stop:()=>{live=false},retire:()=>{active=false},api:{current:()=>live,retired:()=>!active,assertOriginalActivation:()=>{if(!active)throw Error("activation-retired")},serialize:async(f:any)=>f(),turn:async(c:any)=>{if(!c)throw Error("unexpected empty crossing");const phase=c.identity.phase, n=attempt.get(phase)??0;attempt.set(phase,n+1);log.push(phase+":"+n);const cost=phase==="begin"?1026:phase==="page"?c.page.bytes.length:1;if(credit<cost){credit=cost;return {ingress:{tag:"original-media-ack",val:{...c.identity,result:"retry"}}};}credit-=cost;performed+=cost;return {ingress:{tag:"original-media-ack",val:{...c.identity,result:"accepted"}}}},settle:async()=>{settled++},yieldTurn:async()=>{},now:()=>0}};}
test("underfunded turns retry without advancing and exact completion settles",async()=>{
 const d=driver(),ex=createOriginalMediaExchange(request,1n,9n,d.api),owned=()=>d.api.current();
 await ex.cross({kind:"begin",loan,byteLength:4,name:"a.png",mediaType:"image/png"},undefined,owned);
 await ex.cross({kind:"page",loan,index:0,byteLength:4},new Uint8Array([1,2,3,4]),owned);
 await ex.cross({kind:"complete",loan},undefined,owned);
 expect(d.log).toEqual(["begin:0","begin:1","page:0","page:1","complete:0","complete:1"]);expect(d.performed).toBe(1031);expect(d.settled).toBe(3);
 await expect(ex.cross({kind:"begin",loan,byteLength:4,name:"a.png",mediaType:"image/png"},undefined,owned)).rejects.toThrow("original-media.closed");
});
test("supersession prevents data but permits the exact cancel receipt",async()=>{
 const d=driver(),ex=createOriginalMediaExchange(request,1n,9n,d.api),owned=()=>d.api.current();
 await ex.cross({kind:"begin",loan,byteLength:4,name:"a.png",mediaType:"image/png"},undefined,owned);d.stop();
 await expect(ex.cross({kind:"page",loan,index:0,byteLength:4},new Uint8Array(4),owned)).rejects.toThrow("original-media.stale-owner");
 await ex.cross({kind:"cancel",loan},undefined,owned);expect(d.log).toContain("cancel:1");expect(d.log.some(v=>v.startsWith("page:"))).toBe(false);
});
test("stale activation cannot start or publish data",async()=>{
 const d=driver(),ex=createOriginalMediaExchange(request,1n,9n,d.api);d.retire();
 await expect(ex.cross({kind:"begin",loan,byteLength:4,name:"a.png",mediaType:"image/png"},undefined,()=>true)).rejects.toThrow("activation-retired");
 expect(d.log).toEqual([]);await ex.cross({kind:"cancel",loan},undefined,()=>false);expect(d.log).toEqual([]);
});

test("replayed page and swapped action port cannot enter the exchange",async()=>{
 const d=driver(),ex=createOriginalMediaExchange(request,1n,9n,d.api),owned=()=>d.api.current();
 await ex.cross({kind:"begin",loan,byteLength:4,name:"a.jpg",mediaType:"image/jpeg"},undefined,owned);
 const page={kind:"page" as const,loan,index:0,byteLength:4};await ex.cross(page,new Uint8Array(4),owned);
 await expect(ex.cross(page,new Uint8Array(4),owned)).rejects.toThrow("original-media.order");
 const crossing=originalMediaCrossing(request,1n,9n,4,{kind:"complete",loan});
 expect(()=>readOriginalMediaAck({tag:"original-media-ack",val:{...crossing.identity,kind:2,result:"accepted"}},crossing.identity)).toThrow("original-media.foreign-ack");
 await ex.cross({kind:"cancel",loan},undefined,owned);expect(d.settled).toBe(3);
});
test("supersession during a retry stops before another offer",async()=>{
 const d=driver();let changed=false;const base=d.api.turn;d.api.turn=async(c:any)=>{const a=await base(c);if(c.identity.phase==="page"&&!changed){changed=true;d.stop()}return a};
 const ex=createOriginalMediaExchange(request,1n,9n,d.api),owned=()=>d.api.current();
 await ex.cross({kind:"begin",loan,byteLength:4,name:"a.png",mediaType:"image/png"},undefined,owned);
 await expect(ex.cross({kind:"page",loan,index:0,byteLength:4},new Uint8Array(4),owned)).rejects.toThrow("original-media.stale-owner");
 expect(d.log.filter(v=>v.startsWith("page:"))).toEqual(["page:0"]);await ex.cross({kind:"cancel",loan},undefined,owned);
});
