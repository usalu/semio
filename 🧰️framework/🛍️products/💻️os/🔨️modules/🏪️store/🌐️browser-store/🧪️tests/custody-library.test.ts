import {expect,test} from "bun:test";
import {createBrowserStoreV1,memoryRecordStoreV1} from "../🟦️.ts";
import {browserLibraryV1,type BrowserBlobsV1,type BrowserBlobV1} from "../📚️library/🟦️.ts";
import {withActiveBrowserCustodyV1} from "../🔒️custody/🧱️active/🟦️.ts";

test("same-id copies never release the published winner holder",async()=>{
 const names=new Set<string>();const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>{if(names.has(name))return run(null);names.add(name);try{return await run({name,mode:"exclusive"});}finally{names.delete(name);}}} as unknown as Pick<LockManager,"request">;
 const records=memoryRecordStoreV1(),store=await createBrowserStoreV1(records),holders=new Map<string,Set<string>>(),data=new Map<string,BrowserBlobV1>();
 let unblock!:()=>void,entered!:()=>void;const blocked=new Promise<void>(resolve=>{unblock=resolve;}),seen=new Promise<void>(resolve=>{entered=resolve;});let pause=false;
 const blobs:BrowserBlobsV1={get:async hash=>data.get(hash),pin:async(holder,parts)=>{for(const part of parts){data.set(part.hash,part);(holders.get(part.hash)??holders.set(part.hash,new Set()).get(part.hash)!).add(holder);}},hold:async(holder,hashes)=>{for(const hash of hashes)if(data.has(hash))(holders.get(hash)??holders.set(hash,new Set()).get(hash)!).add(holder);if(pause){pause=false;entered();await blocked;}return hashes.filter(hash=>!data.has(hash));},acknowledge:async holder=>{for(const [hash,owners] of holders){owners.delete(holder);if(!owners.size){holders.delete(hash);data.delete(hash);}}return {released:1,retained:0};}};
 const source=browserLibraryV1(store,blobs,()=>"source",locks),a=browserLibraryV1(store,blobs,()=>"same",locks),b=browserLibraryV1(store,blobs,()=>"same",locks),bytes=new Uint8Array([5]);
 await source.create("Source","s.draw");
 await withActiveBrowserCustodyV1(store,locks,"source",async scope=>{await blobs.pin(scope.holder,[{hash:"image",mediaType:"image/png",encoding:"identity",bytes:new Uint8Array([1])}]);expect((await store.write("source",bytes,null,{references:["image"],custody:scope.custody})).ok).toBe(true);});
 expect(await store.prove("source",bytes)).toBe(true);const selected={kind:"proven" as const,...(await store.proven("source"))!};pause=true;const first=a.copyVersion("source","Copy",selected);await seen;const second=b.copyVersion("source","Copy",selected);await expect(second).rejects.toThrow();unblock();expect(await first).toBe("same");
 await source.remove("source");await source.purge("source");expect(data.has("image")).toBe(true);expect((await store.read("same"))?.bytes).toEqual(bytes);
});

test("library retries exact abandoned reservation cleanup after acknowledgement failure",async()=>{
 const {withBrowserCustodyV1,browserCustodyHolderV1}=await import("../🔒️custody/🟦️.ts");const store=await createBrowserStoreV1(memoryRecordStoreV1());
 const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;let generation=0;
 await withBrowserCustodyV1(locks,"doc",async permit=>{generation=(await store.reserveCustody("doc",permit)).generation;});
 let failing=true;const retired:string[]=[];const blobs:BrowserBlobsV1={get:async()=>undefined,pin:async()=>{},hold:async()=>[],acknowledge:async holder=>{if(failing)throw Error("offline");retired.push(holder);return {released:1,retained:0};}};
 const library=browserLibraryV1(store,blobs,()=>"doc",locks);await expect(library.create("D","s.draw")).rejects.toThrow();expect(await library.list()).toEqual([]);
 failing=false;await expect(library.create("D","s.draw")).rejects.toThrow();expect(retired).toEqual([browserCustodyHolderV1("doc",generation)]);expect(await library.list()).toEqual([]);
 const fresh=browserLibraryV1(store,blobs,()=>"fresh",locks);expect(await fresh.create("D","s.draw")).toBe("fresh");
 await withActiveBrowserCustodyV1(store,locks,"fresh",async scope=>expect(scope.custody.generation).toBeGreaterThan(0));
});

test("duplicate of an absent source leaves no published target",async()=>{
 const store=await createBrowserStoreV1(memoryRecordStoreV1());const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
 const blobs:BrowserBlobsV1={get:async()=>undefined,pin:async()=>{},hold:async()=>[],acknowledge:async()=>({released:0,retained:0})};const library=browserLibraryV1(store,blobs,()=>"copy",locks);
 await expect(library.duplicate("missing","Copy")).rejects.toThrow();expect(await library.list()).toEqual([]);
});
