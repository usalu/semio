import {expect,test} from "bun:test";
import fixture from "./outbox-revert-fence.fixture.json";
import {durableOutbox,OUTBOX_DATABASE_NAME,OUTBOX_STORE} from "./🗑️generated/outbox-generation/owner.ts";
import {IndexedDbDouble} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";

test("real writer API captures before append, reports a stale queued write, and reopens",async()=>{
 const idb=new IndexedDbDouble(),states:{unstored:number;fault?:string}[]=[];
 const worker=durableOutbox({factory:idb.factory}),page=durableOutbox({factory:idb.factory});
 const writer=await worker.writer(fixture.scope,state=>states.push(state));
 expect(await writer.admissionReady()).toBe(true);
 const other=await worker.writer(fixture.other);other.append([{id:fixture.otherId,dependencies:[],payload:1}]);await other.settled();
 await page.count(fixture.scope.user);
 writer.append([{id:fixture.id,dependencies:[],payload:1}]);
 await page.discard(fixture.scope);await writer.settled();
 expect(idb.rows(OUTBOX_DATABASE_NAME,OUTBOX_STORE).map(row=>row.id)).toEqual([fixture.otherId]);
 expect(states.at(-1)).toMatchObject({unstored:1,fault:"storage.failed"});
 expect(await writer.admissionReady()).toBe(false);
 writer.append([{id:"still-stale",dependencies:[],payload:3}]);
 expect(states.at(-1)).toMatchObject({unstored:2,fault:"storage.failed"});
 expect(idb.rows(OUTBOX_DATABASE_NAME,OUTBOX_STORE).map(row=>row.id)).toEqual([fixture.otherId]);
 await writer.close();
 const reopened=durableOutbox({factory:idb.factory}),fresh=await reopened.writer(fixture.scope);
 fresh.append([{id:fixture.newId,dependencies:[],payload:2}]);await fresh.settled();
 expect(idb.rows(OUTBOX_DATABASE_NAME,OUTBOX_STORE).map(row=>row.id)).toEqual([fixture.otherId,fixture.newId]);
 await fresh.close();await other.close();
});

test("bounded notice does not supersede its writer and later rows survive",async()=>{
 const idb=new IndexedDbDouble(),box=durableOutbox({factory:idb.factory}),writer=await box.writer(fixture.scope);
 writer.append([{id:fixture.id,dependencies:[],payload:1}]);await writer.settled();
 await box.discard({...fixture.scope,writer:writer.writer,through:1});
 writer.append([{id:fixture.newId,dependencies:[],payload:2}]);await writer.settled();
 expect(idb.rows(OUTBOX_DATABASE_NAME,OUTBOX_STORE).map(row=>row.id)).toEqual([fixture.newId]);await writer.close();
});

test("the unpinned candidate refuses to append a pinned edit",async()=>{
 const idb=new IndexedDbDouble(),states:{unstored:number;fault?:string}[]=[],box=durableOutbox({factory:idb.factory});
 const writer=await box.writer(fixture.scope,state=>states.push(state));
 writer.append([{id:fixture.id,dependencies:[],payload:1,blobs:[{hash:"h",mediaType:"",bytes:new Uint8Array([1])}]}]);await writer.settled();
 expect(idb.rows(OUTBOX_DATABASE_NAME,OUTBOX_STORE)).toHaveLength(0);
 expect(states.at(-1)).toMatchObject({unstored:1,fault:"storage.failed"});await writer.close();
});
