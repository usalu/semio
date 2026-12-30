import {expect,test} from "bun:test";
import Ajv from "ajv";
import {openIndexedRecordStoreV1} from "../🗄️indexed-db/🟦️.ts";
import fixture from "./indexed-open.json" with {type:"json"};
import schema from "./indexed-open.schema.json" with {type:"json"};

const request=()=>{
 let closed=0,aborted=0,created=0;
 const database={objectStoreNames:{contains:()=>false},createObjectStore:()=>{created++;},close:()=>{closed++;},onversionchange:null as null|(()=>void)};
 const pending={result:database,error:null,transaction:{abort:()=>{aborted++;}},onblocked:null as null|(()=>void),onupgradeneeded:null as null|(()=>void),onsuccess:null as null|(()=>void),onerror:null as null|(()=>void)};
 const factory={open:()=>pending} as unknown as IDBFactory;
 return {factory,pending,database,counts:()=>({closed,aborted,created})};
};

test("blocked open refuses promptly and aborts or closes a later result",async()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const r=request(),outcome=openIndexedRecordStoreV1(r.factory).then(()=>"success",error=>error.reason);
 r.pending.onblocked?.();
 const result=await Promise.race([outcome,Promise.resolve().then(()=>Promise.resolve()).then(()=>"pending")]);
 expect(result).toBe(fixture.blockedReason);
 r.pending.onupgradeneeded?.();expect(r.counts()).toEqual({closed:0,aborted:1,created:0});
 r.pending.onsuccess?.();expect(r.counts()).toEqual({closed:1,aborted:1,created:0});
});

test("normal success still closes and notifies on version change",async()=>{
 const r=request(),opening=openIndexedRecordStoreV1(r.factory);r.pending.onupgradeneeded?.();expect(r.counts().created).toBeGreaterThan(0);r.pending.onsuccess?.();const store=await opening;let changes=0;store.onOutdated(()=>{changes++;});
 r.database.onversionchange?.();expect(changes).toBe(1);expect(r.counts().closed).toBe(1);
});
