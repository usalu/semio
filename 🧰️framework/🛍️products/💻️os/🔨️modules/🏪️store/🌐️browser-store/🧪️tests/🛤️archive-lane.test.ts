import {expect,test} from "bun:test";
import {createBrowserStoreV1,memoryRecordStoreV1,persistOnFirstSaveV1} from "../🟦️.ts";
import {ARCHIVE_REFUSAL_HEADER_V1,createBrowserArchiveLaneV1} from "../🛤️archive-lane/🟦️.ts";

const put=(text:string,epoch?:number)=>({method:"PUT" as const,body:new TextEncoder().encode(text),...epoch===undefined?{}:{epoch}});
const tick=()=>new Promise(resolve=>setTimeout(resolve,20));

test("an archive is absent, then written by the claiming tab, then read back; a tab without a claim writes nothing",async()=>{
 const store=await createBrowserStoreV1(memoryRecordStoreV1()),lane=createBrowserArchiveLaneV1(async()=>store),epoch=await store.claim("a");
 expect((await lane.request("a")).status).toBe(204);
 const refused=await lane.request("a",put("viewer"));
 expect([refused.status,refused.headers.get(ARCHIVE_REFUSAL_HEADER_V1)]).toEqual([423,"follower"]);
 expect((await lane.request("a",put("one",epoch))).ok).toBe(true);
 expect(new TextDecoder().decode(await (await lane.request("a")).arrayBuffer())).toBe("one");
});

test("a lane hears of writes of another tab, and a stale one is refused instead of overwriting",async()=>{
 const records=memoryRecordStoreV1(),listeners:((event:{data:unknown})=>void)[]=[],open=new AbortController(),heard:string[]=[];
 const writer=await createBrowserStoreV1(records,{channel:{postMessage:message=>{for(const listener of listeners)listener({data:message});},addEventListener:()=>{},close:()=>{}}});
 const reader=await createBrowserStoreV1(records,{channel:{postMessage:()=>{},addEventListener:(_type,listener)=>{listeners.push(listener);},close:()=>{}}});
 const first=createBrowserArchiveLaneV1(async()=>writer),second=createBrowserArchiveLaneV1(async()=>reader),epoch=await writer.claim("a");
 second.watch("a",()=>heard.push("second"),open.signal);await tick();
 await first.request("a",put("one",epoch));await tick();
 expect(heard).toEqual(["second"]);
 await second.request("a");await first.request("a",put("two",epoch));
 const refused=await second.request("a",put("stale",epoch));
 expect([refused.status,refused.headers.get(ARCHIVE_REFUSAL_HEADER_V1)]).toEqual([409,"conflict"]);
 open.abort();
});

test("a browser that will not open its storage answers why",async()=>{
 const lane=createBrowserArchiveLaneV1(async()=>{throw new DOMException("no","SecurityError");}),refused=await lane.request("a");
 expect([refused.ok,refused.headers.get(ARCHIVE_REFUSAL_HEADER_V1)]).toEqual([false,"unavailable"]);
});

test("the browser is asked to keep the drawings at the first save only",async()=>{
 const store=await createBrowserStoreV1(memoryRecordStoreV1(),{channel:{postMessage:message=>deliver?.({data:message}),addEventListener:(_type,listener)=>{deliver=listener;},close:()=>{}}}),asked:string[]=[];
 var deliver:((event:{data:unknown})=>void)|undefined;
 persistOnFirstSaveV1(store,{persisted:async()=>false,persist:async()=>{asked.push("persist");return true;}},state=>asked.push(state));
 await store.create("a","A");await tick();
 expect(asked).toEqual([]);
 await store.write("a",new Uint8Array([1]),null);await store.write("a",new Uint8Array([2]),1);await tick();
 expect(asked).toEqual(["persist","persisted"]);
});

test("the copy before the current one can be taken, and there is none for a drawing saved once",async()=>{
 const store=await createBrowserStoreV1(memoryRecordStoreV1());
 await store.create("a","A");await store.write("a",new Uint8Array([1]),null);
 expect(await store.previous("a")).toBe(null);
 await store.write("a",new Uint8Array([2]),1);
 expect([...(await store.previous("a"))!]).toEqual([1]);
});
