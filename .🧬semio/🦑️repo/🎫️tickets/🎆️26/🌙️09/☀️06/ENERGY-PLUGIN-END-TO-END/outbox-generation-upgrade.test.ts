import {expect,test} from "bun:test";
import {recoveryIndexedDbV1} from "./recovery-idb-fixture.ts";
import {durableOutbox,OUTBOX_DATABASE_NAME,OUTBOX_STORE} from "./🗑️generated/outbox-generation/owner.ts";
import fixture from "./outbox-revert-fence.fixture.json";

async function seed(factory:IDBFactory) {
 const opening=factory.open(OUTBOX_DATABASE_NAME,1);
 return new Promise<IDBDatabase>((resolve,reject)=>{
  opening.onupgradeneeded=()=>{const store=opening.result.createObjectStore(OUTBOX_STORE,{keyPath:"sequence",autoIncrement:true});store.createIndex("scope",["user","document"]);store.createIndex("entry",["user","document","id"]);store.createIndex("user","user");};
  opening.onsuccess=()=>resolve(opening.result);opening.onerror=()=>reject(opening.error);
 });
}
async function add(db:IDBDatabase,scope:typeof fixture.scope,id:string) {
 const tx=db.transaction(OUTBOX_STORE,"readwrite");tx.objectStore(OUTBOX_STORE).add({...scope,writer:"seed",id,dependencies:[],payload:{preserved:true},pinned:false});
 await new Promise<void>((resolve,reject)=>{tx.oncomplete=()=>resolve();tx.onabort=()=>reject(tx.error);});
}
test("v1 rows survive additive v2 upgrade, stale writes refuse, and reopen uses the new epoch",async()=>{
 const {IDBFactory}=await recoveryIndexedDbV1(),factory=new IDBFactory(),prior=await seed(factory);
 await add(prior,fixture.other,fixture.otherId);prior.close();
 const states:{unstored:number;fault?:string}[]=[],worker=durableOutbox({factory}),page=durableOutbox({factory});
 const writer=await worker.writer(fixture.scope,state=>states.push(state));
 expect(await page.count(fixture.scope.user)).toBe(1);
 await page.discard(fixture.scope);
 expect(await writer.admissionReady()).toBe(false);
 writer.append([{id:fixture.id,dependencies:[],payload:1}]);await writer.settled();
 expect(states.at(-1)).toMatchObject({unstored:1,fault:"storage.failed"});await writer.close();
 const fresh=await durableOutbox({factory}).writer(fixture.scope);
 fresh.append([{id:fixture.newId,dependencies:[],payload:2}]);await fresh.settled();await fresh.close();
 const check=factory.open(OUTBOX_DATABASE_NAME,2),db=await new Promise<IDBDatabase>((resolve,reject)=>{check.onsuccess=()=>resolve(check.result);check.onerror=()=>reject(check.error);});
 expect(db.objectStoreNames.contains("scope-epochs")).toBe(true);
 const tx=db.transaction(OUTBOX_STORE,"readonly"),all=tx.objectStore(OUTBOX_STORE).getAll();
 const rows=await new Promise<any[]>((resolve,reject)=>{all.onsuccess=()=>resolve(all.result);all.onerror=()=>reject(all.error);});
 expect(rows.map(row=>row.id)).toEqual([fixture.otherId,fixture.newId]);
 expect(rows[0].payload).toEqual({preserved:true});db.close();
});

test("an open v1 connection blocks safely and a later retry can upgrade",async()=>{
 const {IDBFactory}=await recoveryIndexedDbV1(),factory=new IDBFactory(),prior=await seed(factory);
 await add(prior,fixture.other,fixture.otherId);prior.onversionchange=()=>{};
 const box=durableOutbox({factory});
 await expect(box.writer(fixture.scope)).rejects.toMatchObject({name:"OutboxUpgradeBlockedError"});
 prior.close();
 const writer=await box.writer(fixture.scope);
 expect(await writer.admissionReady()).toBe(true);
 expect(await box.count(fixture.scope.user)).toBe(1);
 await writer.close();
});

test("a predecessor that closes on versionchange cannot reopen version 1 after v2",async()=>{
 const {IDBFactory}=await recoveryIndexedDbV1(),factory=new IDBFactory(),prior=await seed(factory);
 await add(prior,fixture.other,fixture.otherId);let changed=false;prior.onversionchange=()=>{changed=true;prior.close();};
 const box=durableOutbox({factory}),writer=await box.writer(fixture.scope);expect(changed).toBe(true);
 const oldOpen=factory.open(OUTBOX_DATABASE_NAME,1);const result=await new Promise<string>((resolve)=>{oldOpen.onerror=()=>resolve(oldOpen.error?.name??"error");oldOpen.onsuccess=()=>{oldOpen.result.close();resolve("unexpected success");};});
 expect(result).toBe("VersionError");expect(await box.count(fixture.scope.user)).toBe(1);await writer.close();
});
