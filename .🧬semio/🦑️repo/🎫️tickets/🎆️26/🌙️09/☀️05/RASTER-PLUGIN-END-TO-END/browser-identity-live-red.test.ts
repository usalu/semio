import {test, expect} from "bun:test";
import {join} from "node:path";
const root=join(process.cwd(),"🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store");
const {createBrowserStoreV1,memoryRecordStoreV1}=await import(join(root,"🟦️.ts"));
const {browserLibraryV1,browserBlobHolderV1}=await import(join(root,"📚️library/🟦️.ts"));

test("same-id contenders cannot release the committed copy holder",async()=>{
 const store=await createBrowserStoreV1(memoryRecordStoreV1());
 const owners=new Set<string>(),data=new Map([["image",{hash:"image",mediaType:"image/png",encoding:"identity",bytes:new Uint8Array([1])}]]);
 let waiting=0,release!:()=>void;const barrier=new Promise<void>(resolve=>{release=resolve;});
 const blobs={
  get:async(hash:string)=>data.get(hash),
  pin:async(holder:string)=>{owners.add(holder);},
  hold:async(holder:string,hashes:readonly string[])=>{if(holder===browserBlobHolderV1("same")){waiting++;if(waiting===2)release();await barrier;}for(const hash of hashes)if(data.has(hash))owners.add(holder);return hashes.filter(hash=>!data.has(hash));},
  acknowledge:async(holder:string)=>{owners.delete(holder);if(owners.size===0)data.delete("image");},
 };
 await store.create("source","Source","s.draw");await blobs.pin(browserBlobHolderV1("source"));
 const archive=new Uint8Array([7]);await store.write("source",archive,null,{references:["image"]});expect(await store.prove("source",archive)).toBe(true);
 const a=browserLibraryV1(store,blobs,()=>"same"),b=browserLibraryV1(store,blobs,()=>"same");
 const results=await Promise.allSettled([a.copyVersion("source","A",archive),b.copyVersion("source","B",archive)]);
 expect(results.filter(result=>result.status==="fulfilled")).toHaveLength(1);
 expect(results.filter(result=>result.status==="rejected")).toHaveLength(1);
 expect((await store.read("same"))?.bytes).toEqual(archive);
 await a.remove("source");await a.purge("source");
 expect(data.has("image")).toBe(true);
});
