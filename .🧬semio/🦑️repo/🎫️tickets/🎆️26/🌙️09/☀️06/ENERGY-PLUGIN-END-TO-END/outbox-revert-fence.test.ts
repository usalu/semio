import {expect,test} from "bun:test";
import fixture from "./outbox-revert-fence.fixture.json";
import {capture,commit,revert,ENTRIES,EPOCHS} from "./outbox-revert-fence-candidate.ts";
import {IndexedDbDouble} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";

test("one atomic scope epoch fences a prior pending write and preserves other scopes",async()=>{
 const fake=new IndexedDbDouble(),opening=fake.factory.open("candidate",1);
 const db=await new Promise<IDBDatabase>((resolve,reject)=>{opening.onupgradeneeded=()=>{const store=opening.result.createObjectStore(ENTRIES,{keyPath:"sequence",autoIncrement:true});store.createIndex("scope",["user","document"]);store.createIndex("entry",["user","document","id"]);opening.result.createObjectStore(EPOCHS,{keyPath:"scope"});};opening.onsuccess=()=>resolve(opening.result);opening.onerror=()=>reject(opening.error);});
 const row=(scope:typeof fixture.scope,id:string)=>({...scope,id,writer:"w",dependencies:[],payload:id,pinned:false});
 const old=await capture(db,fixture.scope),other=await capture(db,fixture.other);
 expect(await commit(db,fixture.other,other,row(fixture.other,fixture.otherId))).toBe("written");
 const next=await revert(db,fixture.scope);
 expect(await commit(db,fixture.scope,old,row(fixture.scope,fixture.id))).toBe(fixture.expectedStale);
 expect(fake.rows("candidate",ENTRIES).map(row=>row.id)).toEqual([fixture.otherId]);
 expect(await commit(db,fixture.scope,next,row(fixture.scope,fixture.newId))).toBe(fixture.expectedNew);
 expect(fake.rows("candidate",ENTRIES).map(row=>row.id)).toEqual([fixture.otherId,fixture.newId]);
 db.close();
});

test("refuses pinned rows without deleting or advancing the epoch",async()=>{
 const fake=new IndexedDbDouble(),opening=fake.factory.open("pinned",1);
 const db=await new Promise<IDBDatabase>((resolve,reject)=>{opening.onupgradeneeded=()=>{const store=opening.result.createObjectStore(ENTRIES,{keyPath:"sequence",autoIncrement:true});store.createIndex("scope",["user","document"]);store.createIndex("entry",["user","document","id"]);opening.result.createObjectStore(EPOCHS,{keyPath:"scope"});};opening.onsuccess=()=>resolve(opening.result);opening.onerror=()=>reject(opening.error);});
 const original=await capture(db,fixture.scope),tx=db.transaction(ENTRIES,"readwrite");
 tx.objectStore(ENTRIES).add({...fixture.scope,id:fixture.id,writer:"w",dependencies:[],payload:1,pinned:true});
 await new Promise<void>((resolve,reject)=>{tx.oncomplete=()=>resolve();tx.onabort=()=>reject(tx.error);});
 await expect(revert(db,fixture.scope)).rejects.toThrow("pinned");
 expect(fake.rows("pinned",ENTRIES)).toHaveLength(1);expect(await capture(db,fixture.scope)).toBe(original);db.close();
});
