import { expect, test } from "bun:test";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../🟦️.ts";
import { withBrowserCustodyV1 } from "../🔒️custody/🟦️.ts";
import { createBrowserTabV1 } from "../🤝️handover/🟦️.ts";
import { browserLibraryV1 } from "../📚️library/🟦️.ts";
import fixture from "./delete-lock.json" with { type: "json" };

const locks = () => {
 const held = new Map<string, symbol>(); let steals = 0;
 return {
  request: async (name: string, options: { ifAvailable?: boolean; steal?: boolean }, callback: (lock: unknown) => Promise<unknown>) => {
   if(held.has(name) && !options.steal)return callback(null);
   if(held.has(name) && options.steal)steals++;
   const token=Symbol(name);held.set(name,token);
   try{return await callback({name,mode:"exclusive"});}finally{if(held.get(name)===token)held.delete(name);}
  },
  query:async()=>({held:[]}), steals:()=>steals, held,
 };
};
const channels = () => {
 const listeners = new Set<(event:{data:unknown})=>void>();
 return () => {
  let own:((event:{data:unknown})=>void)|undefined;
  return {postMessage(data:unknown){for(const listener of listeners)if(listener!==own)queueMicrotask(()=>listener({data}));},addEventListener(_:string,listener:(event:{data:unknown})=>void){own=listener;listeners.add(listener);},close(){if(own)listeners.delete(own);}};
 };
};
const hooks = { handOver: async () => true, handedOver() {}, lost() {} };
for(const row of fixture)test(row.name,async()=>{
 const store=await createBrowserStoreV1(memoryRecordStoreV1()),manager=locks();
 await withBrowserCustodyV1(manager as never,"a",async permit=>{const {generation}=await store.reserveCustody("a",permit);await store.createReserved("a","A","",undefined,generation,permit);});
 const channel=channels();
 const one=createBrowserTabV1({store,locks:manager as never,channel:channel(),hooks,hearMs:1000,tab:"writer"}),two=createBrowserTabV1({store,locks:row.mode==="missing"?undefined:row.mode==="lock-error"?{...manager,request:async()=>{throw new DOMException("denied","SecurityError");}} as never:manager as never,channel:channel(),hooks,hearMs:1000,tab:"library"});
 let calls=0;
 if(row.mode==="writer"){
  expect((await one.claim("a")).role).toBe("editor");
  expect(await two.protect("a",async()=>{calls++;})).toBe(row.result);expect(calls).toBe(0);one.release("a");
 }else if(row.mode==="deleting"){
  let release!:()=>void,entered!:()=>void;const wait=new Promise<void>(resolve=>{release=resolve;}),started=new Promise<void>(resolve=>{entered=resolve;});
  const work=two.protect("a",async()=>{calls++;entered();await wait;});await started;
  expect((await one.claim("a")).role).toBe("viewer");
  expect((await one.takeOver("a")).role).toBe("busy");expect(manager.steals()).toBe(0);
  release();expect(await work).toBe(row.result);expect((await one.claim("a")).role).toBe("editor");one.release("a");
 }else if(row.mode==="missing"||row.mode==="lock-error")expect(await two.protect("a",async()=>{calls++;})).toBe(row.result);
 else {await expect(two.protect("a",async()=>{calls++;throw Error("failed");})).rejects.toThrow("failed");expect((await one.claim("a")).role).toBe("editor");one.release("a");}
 if(row.mode==="missing"||row.mode==="lock-error")expect(calls).toBe(0);
 await Promise.resolve();await Promise.resolve();
 expect(manager.held.size).toBe(0);store.close();
});

test("purge keeps the owner lock until blob custody is released",async()=>{
 const store=await createBrowserStoreV1(memoryRecordStoreV1()),manager=locks();
 const channel=channels(),one=createBrowserTabV1({store,locks:manager as never,channel:channel(),hooks}),two=createBrowserTabV1({store,locks:manager as never,channel:channel(),hooks});
 let release!:()=>void,entered!:()=>void;const wait=new Promise<void>(resolve=>{release=resolve;}),started=new Promise<void>(resolve=>{entered=resolve;});
 const blobs={get:async()=>undefined,pin:async()=>{},hold:async()=>[],acknowledge:async()=>{entered();await wait;return {released:0,retained:0};}};
 const shelf=browserLibraryV1(store,blobs,()=>"a",manager as never),id=await shelf.create("A","drawing");
 await shelf.remove(id);
 const purge=two.protect(id,()=>shelf.purge(id));await started;
 expect((await one.claim(id)).role).toBe("viewer");
 release();expect(await purge).toBe("done");
 expect((await store.custodyRecoveryPage(undefined,64)).items).toEqual([]);
 await expect(one.claim(id)).rejects.toMatchObject({reason:"conflict"});
 await Promise.resolve();await Promise.resolve();expect(manager.held.size).toBe(0);store.close();
});

test("an active guarded mutation answers takeover as busy",async()=>{
 const store=await createBrowserStoreV1(memoryRecordStoreV1()),manager=locks(),listeners:((event:{data:unknown})=>void)[]=[];
 const makeChannel=()=>{let own:(event:{data:unknown})=>void=()=>{};return {postMessage(data:unknown){for(const listener of listeners)if(listener!==own)queueMicrotask(()=>listener({data}));},addEventListener(_:string,listener:(event:{data:unknown})=>void){own=listener;listeners.push(listener);},close(){}};};
 const one=createBrowserTabV1({store,locks:manager as never,channel:makeChannel(),hooks,hearMs:1000,tab:"writer"}),two=createBrowserTabV1({store,locks:manager as never,channel:makeChannel(),hooks,hearMs:1000,tab:"library"});
 let release!:()=>void,entered!:()=>void;const wait=new Promise<void>(resolve=>{release=resolve;}),started=new Promise<void>(resolve=>{entered=resolve;});
 const work=two.protect("a",async()=>{entered();await wait;});await started;
 expect((await one.takeOver("a")).role).toBe("busy");expect(manager.steals()).toBe(0);
 release();expect(await work).toBe("done");store.close();
});
