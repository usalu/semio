import {expect,test} from "bun:test";
import {createBrowserStoreV1,memoryRecordStoreV1} from "../🟦️.ts";
import {withBrowserCustodyV1} from "../🔒️custody/🟦️.ts";
import {browserLibraryV1} from "../📚️library/🟦️.ts";

const locks={request:async<T>(name:string,_options:LockOptions,run:LockGrantedCallback<T>)=>await run({name,mode:"exclusive"} as Lock)} as Pick<LockManager,"request">;

test("the issued document owner controls reservation, writes and retirement",async()=>{
 const records=memoryRecordStoreV1(),store=await createBrowserStoreV1(records);
 await expect(store.reserveCustody("doc",{} as never)).rejects.toThrow();
 await withBrowserCustodyV1(locks,"doc",async permit=>{
  const pending=await store.reserveCustody("doc",permit);
  expect(pending.state).toBe("pending");
  await expect(store.createReserved("doc","D","s.draw",undefined,pending.generation+1,permit)).rejects.toThrow();
  await store.createReserved("doc","D","s.draw",undefined,pending.generation,permit);
  expect((await store.readCustody("doc",permit))?.state).toBe("active");
  const epoch=await store.claim("doc"),custody={generation:pending.generation,permit};
  expect((await store.authorizeWriterCustody("doc",epoch,permit)).generation).toBe(pending.generation);
  expect(await store.write("doc",Uint8Array.of(1),null,{epoch,custody,references:["hash"]})).toEqual({ok:true,revision:1});
  const head=(await store.savedSnapshot("doc"))!.head,thumbnail=Uint8Array.of(3,4);
  expect(await store.setThumbnailForHead("doc",head,thumbnail)).toBe(true);
  const shelf=browserLibraryV1(store,{get:async()=>undefined,pin:async()=>{},hold:async()=>[],acknowledge:async()=>({released:0,retained:0})},undefined,locks);
  expect(await shelf.thumbnail("doc")).toEqual({revision:1,bytes:thumbnail});
  expect(await store.write("doc",Uint8Array.of(2),1,{epoch,custody:{...custody,generation:pending.generation+1}})).toMatchObject({ok:false});
  await store.remove("doc");
  await store.purgeReserved("doc",custody);
  expect(await store.readCustody("doc",permit)).toBeNull();
  expect((await store.readRetiringCustody("doc",permit))?.generation).toBe(pending.generation);
  await expect(store.finishCustody("doc",pending.generation,permit,{released:0,retained:1})).rejects.toThrow();
  expect((await store.readRetiringCustody("doc",permit))?.generation).toBe(pending.generation);
  expect(await store.finishCustody("doc",pending.generation+1,permit,{released:0,retained:0})).toBe(false);
  expect(await store.finishCustody("doc",pending.generation,permit,{released:0,retained:0})).toBe(true);
  await expect(store.reserveCustody("doc",permit)).rejects.toThrow();
 });
});

test("pending custody is recoverable and a stale permit cannot retire another generation",async()=>{
 const store=await createBrowserStoreV1(memoryRecordStoreV1());
 await withBrowserCustodyV1(locks,"pending",async permit=>{
  const pending=await store.reserveCustody("pending",permit);
  expect(await store.retirePendingCustody("pending",pending.generation+1,permit)).toBe(false);
  expect(await store.retirePendingCustody("pending",pending.generation,permit)).toBe(true);
  const page=await store.custodyRecoveryPage(undefined,64);
  expect(page.items).toContainEqual({id:"pending",generation:pending.generation,state:"retiring"});
  expect(await store.finishCustody("pending",pending.generation,permit,{released:0,retained:0})).toBe(true);
 });
});

test("version change refuses custody reads as outdated",async()=>{
 const records=memoryRecordStoreV1(),store=await createBrowserStoreV1(records);
 await withBrowserCustodyV1(locks,"doc",async permit=>{await store.reserveCustody("doc",permit);records.outdate();await expect(store.readCustody("doc",permit)).rejects.toMatchObject({reason:"outdated"});});
});

test("linked archive cancellation after activation retires the admitted generation",async()=>{
 const store=await createBrowserStoreV1(memoryRecordStoreV1()),controller=new AbortController();
 const wrapped={...store,savedSnapshot:async(id:string)=>{controller.abort();return store.savedSnapshot(id);}};
 const shelf=browserLibraryV1(wrapped,{get:async()=>undefined,pin:async()=>{},hold:async()=>[],acknowledge:async()=>({released:0,retained:0})},undefined,locks);
 await expect(shelf.keepLinkedArchive("Output","s.draw","new",Uint8Array.of(1),async()=>[],controller.signal)).rejects.toThrow();
 expect(await store.list({deleted:true})).toEqual([]);
 await withBrowserCustodyV1(locks,"artifact:new",async permit=>expect(await store.readCustody("artifact:new",permit)).toBeNull());
});

test("linked archive source refusal compensates while holding its custody",async()=>{
 const store=await createBrowserStoreV1(memoryRecordStoreV1());
 const shelf=browserLibraryV1(store,{get:async()=>undefined,pin:async()=>{},hold:async()=>[],acknowledge:async()=>({released:0,retained:0})},undefined,locks);
 await expect(shelf.keepLinkedArchive("Output","s.draw","new",Uint8Array.of(1),async()=>[],new AbortController().signal,async()=>{throw new Error("source changed");})).rejects.toThrow("source changed");
 expect(await store.list({deleted:true})).toEqual([]);
 await withBrowserCustodyV1(locks,"artifact:new",async permit=>expect(await store.readCustody("artifact:new",permit)).toBeNull());
});
