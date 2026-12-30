import {expect,test} from "bun:test";
import {createBrowserStoreV1,memoryRecordStoreV1} from "../🟦️.ts";
import {BROWSER_DOCUMENT_FILE_V1,browserBlobHolderV1,browserLibraryV1,type BrowserBlobsV1,type BrowserBlobV1} from "../📚️library/🟦️.ts";

const pins=()=>{
 const held=new Map<string,Set<string>>(),bytes=new Map<string,BrowserBlobV1>();
 const hold=async(holder:string,hashes:readonly string[])=>{for(const hash of hashes)if(bytes.has(hash))(held.get(hash)??held.set(hash,new Set()).get(hash)!).add(holder);return hashes.filter(hash=>!bytes.has(hash));};
 const blobs:BrowserBlobsV1={get:async hash=>bytes.get(hash),pin:async(holder,parts)=>{for(const part of parts)bytes.set(part.hash,part);await hold(holder,parts.map(part=>part.hash));},hold,acknowledge:async holder=>{for(const [hash,holders] of held){holders.delete(holder);if(!holders.size){held.delete(hash);bytes.delete(hash);}}}};
 return {blobs,bytes};
};
const image:BrowserBlobV1={hash:"h1",mediaType:"image/png",encoding:"identity",bytes:new Uint8Array([137,80,78,71,0,10])};
let next=0;
const library=async()=>{const store=await createBrowserStoreV1(memoryRecordStoreV1()),{blobs,bytes}=pins();return {store,blobs,bytes,library:browserLibraryV1(store,blobs,()=>`id-${++next}`)};};

test("a saved file opens elsewhere with its name, schema, archive and images",async()=>{
 const one=await library(),other=await library(),id=await one.library.create("Plan","s.draw");
 await one.blobs.pin(browserBlobHolderV1(id),[image]);
 await one.store.write(id,new TextEncoder().encode("archive\nbytes"),null,{references:[image.hash]});
 const file=await one.library.file(id),opened=await other.library.open(file);
 expect(new TextDecoder().decode((await other.store.read(opened))!.bytes)).toBe("archive\nbytes");
 expect((await other.library.list()).map(entry=>[entry.name,entry.schema])).toEqual([["Plan","s.draw"]]);
 expect(other.bytes.get(image.hash)!.bytes).toEqual(image.bytes);
});

test("an image stays while a copy or an undoable delete still needs it",async()=>{
 const {store,blobs,bytes,library:shelf}=await library(),id=await shelf.create("Plan","s.draw");
 await blobs.pin(browserBlobHolderV1(id),[image]);await store.write(id,new Uint8Array([1]),null,{references:[image.hash]});
 const copy=await shelf.duplicate(id,"Copy");
 await shelf.remove(id);expect(bytes.has(image.hash)).toBe(true);
 await shelf.purge(id);expect(bytes.has(image.hash)).toBe(true);
 await shelf.remove(copy);await shelf.purge(copy);expect(bytes.has(image.hash)).toBe(false);
});

test("a foreign, truncated or newer file is refused and nothing is added",async()=>{
 const {store,library:shelf}=await library(),id=await shelf.create("Plan","s.draw");
 await store.write(id,new Uint8Array([1,2,3]),null);
 const file=await shelf.file(id),before=(await shelf.list()).length;
 await expect(shelf.open(new TextEncoder().encode("PK something"))).rejects.toMatchObject({reason:"failed"});
 await expect(shelf.open(file.slice(0,file.length-1))).rejects.toMatchObject({reason:"failed"});
 const newer=new TextEncoder().encode(new TextDecoder().decode(file).replace('"format":1','"format":2'));
 await expect(shelf.open(newer)).rejects.toMatchObject({reason:"newer"});
 expect((await shelf.list()).length).toBe(before);
 expect(BROWSER_DOCUMENT_FILE_V1.extension).toBe(".semio-document");
});

test("when storage refuses, the saved file still holds the change that could not be stored",async()=>{
 let broken=false;
 const store=await createBrowserStoreV1(memoryRecordStoreV1({beforeCommit:()=>{if(broken)throw new DOMException("full","QuotaExceededError");}})),{blobs}=pins(),shelf=browserLibraryV1(store,blobs,()=>`id-${++next}`),id=await shelf.create("Plan","s.draw");
 await store.write(id,new TextEncoder().encode("before"),null);
 broken=true;
 await blobs.pin("loose",[image]);
 expect(await store.write(id,new TextEncoder().encode("after the change"),1)).toEqual({ok:false,reason:"quota"});
 const file=await shelf.file(id,{archive:new TextEncoder().encode("after the change"),references:[image.hash],name:"Plan",schema:"s.draw"});
 const other=await library(),opened=await other.library.open(file);
 expect(new TextDecoder().decode((await other.store.read(opened))!.bytes)).toBe("after the change");
 expect(other.bytes.has(image.hash)).toBe(true);
});

test("a write that names a file of the stored bytes records it, so the saved file and a copy carry it",async()=>{
 const one=await library(),other=await library(),id=await one.library.create("Plan","s.draw"),bytes=new TextEncoder().encode("archive");
 await one.store.write(id,bytes,null);
 await one.blobs.pin(browserBlobHolderV1(id),[image]);
 await one.store.write(id,bytes,1,{references:[image.hash]});
 await other.library.open(await one.library.file(id));
 expect(other.bytes.has(image.hash)).toBe(true);
});

test("a document whose file cannot be read is neither saved nor copied, and no incomplete file or copy is left",async()=>{
 const {store,library:shelf}=await library(),id=await shelf.create("Plan","s.draw");
 await store.write(id,new Uint8Array([1]),null,{references:[image.hash]});
 await expect(shelf.file(id)).rejects.toMatchObject({reason:"failed"});
 await expect(shelf.file(id,{archive:new Uint8Array([2]),references:[],name:"Plan",schema:"s.draw"})).rejects.toMatchObject({reason:"failed"});
 await expect(shelf.duplicate(id,"Copy")).rejects.toMatchObject({reason:"failed"});
 expect((await shelf.list()).map(entry=>entry.id)).toEqual([id]);
});
