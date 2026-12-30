import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {BROWSER_STORE_POLICY_V1,browserStoreTextV1,createBrowserStoreV1,holdUpdateUntil,memoryRecordStoreV1,requestBrowserPersistenceV1} from "../🟦️.ts";
import {withBrowserCustodyV1} from "../🔒️custody/🟦️.ts";
import {withActiveBrowserCustodyV1} from "../🔒️custody/🧱️active/🟦️.ts";
import {recoverBrowserCustodyV1} from "../🔒️custody/🧹️recovery/🟦️.ts";
import {expectedBrowserStoreScenarioV1,runBrowserStoreScenarioV1} from "./🎬️scenario/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import corpus from "./🧫️fixtures/🔣️.json" with {type:"json"};
import headRead from "./🧫️fixtures/head-read.json" with {type:"json"};

const bytes=(text:string)=>new TextEncoder().encode(text);
const text=(found:{bytes:Uint8Array}|null)=>found&&new TextDecoder().decode(found.bytes);
const full=()=>{throw new DOMException("full","QuotaExceededError");};
type Store=Awaited<ReturnType<typeof createBrowserStoreV1>>;
const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
const create=(store:Store,id:string,name="",schema="")=>withBrowserCustodyV1(locks,id,async permit=>{const {generation}=await store.reserveCustody(id,permit);await store.createReserved(id,name,schema,undefined,generation,permit);});
const write=(store:Store,id:string,data:Uint8Array,expected:number|null,about:Readonly<{schema?:string;references?:readonly string[];epoch?:number}>={})=>withActiveBrowserCustodyV1(store,locks,id,({custody})=>store.write(id,data,expected,{...about,custody}));
const duplicate=(store:Store,id:string,copy:string,name:string)=>withBrowserCustodyV1(locks,copy,async permit=>{const {generation}=await store.reserveCustody(copy,permit);await store.duplicate(id,copy,name,{generation,permit,references:await store.references(id)});});
const purge=(store:Store,id:string)=>withBrowserCustodyV1(locks,id,async permit=>{const current=await store.readCustody(id,permit);if(!current)throw Error("missing custody");await store.purgeReserved(id,{generation:current.generation,permit});await recoverBrowserCustodyV1(store,{acknowledge:async()=>({released:0,retained:0})},id,permit);});

test("the scenario holds on the memory port",async()=>{
 expect(await runBrowserStoreScenarioV1(memoryRecordStoreV1(),corpus.steps)).toEqual(expectedBrowserStoreScenarioV1(corpus.steps) as unknown[]);
});

test("every stored head and event satisfies the schema to an independent validator, and digests match node",async()=>{
 const records=memoryRecordStoreV1();await runBrowserStoreScenarioV1(records,corpus.steps);
 const validate=(name:string)=>new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:`#/definitions/${name}`});
 const rows=(set:string)=>[...records.data].filter(([key])=>JSON.parse(key)[0]===set).map(([,value])=>value);
 expect(rows("heads").length).toBeGreaterThan(0);
 for(const head of rows("heads"))expect(validate("Head")(head)).toBe(true);
 for(const event of rows("events"))expect(validate("Event")(event)).toBe(true);
 for(const entry of rows("catalogue"))expect(validate("Entry")(entry)).toBe(true);
 for(const row of rows("checkpoints") as {sha256:string;bytes:Uint8Array}[])expect(row.sha256).toBe(createHash("sha256").update(row.bytes).digest("hex"));
 expect([...records.data.keys()].filter(key=>key.startsWith('["checkpoints","a"')).length).toBe(BROWSER_STORE_POLICY_V1.kept);
});

test("a failed commit keeps the confirmed revision and says why",async()=>{
 let broken=false;
 const records=memoryRecordStoreV1({beforeCommit:()=>{if(broken)full();}}),store=await createBrowserStoreV1(records);
 await create(store,"a","A");await write(store,"a",bytes("confirmed"),null);
 broken=true;
 expect(await write(store,"a",bytes("lost"),1)).toEqual({ok:false,reason:"quota"});
 expect(text(await store.read("a"))).toBe("confirmed");
 broken=false;
 expect(await write(store,"a",bytes("again"),1)).toEqual({ok:true,revision:2});
});

test("head reads avoid materializing older checkpoints while preserving recovery",async()=>{
 for(const row of headRead.cases){
  const records=memoryRecordStoreV1(),writer=await createBrowserStoreV1(records);
  await create(writer,"a");await write(writer,"a",bytes("good"),null);await write(writer,"a",bytes("newest"),1);
  const key=JSON.stringify(["checkpoints","a",2]);
  if(row.head==="missing")records.data.delete(key);
  if(row.head==="corrupt")records.data.set(key,{...records.data.get(key) as object,bytes:bytes("newesT")});
  const db=new Database(":memory:");
  try{
   db.run("CREATE TABLE checkpoint (revision INTEGER, value TEXT, valid INTEGER)");
   db.run("INSERT INTO checkpoint VALUES (1, ?, 1)",["good"]);
   if(row.head!=="missing")db.run("INSERT INTO checkpoint VALUES (2, ?, ?)",["newest",Number(row.head==="valid")]);
   const oracle=db.query("SELECT value, revision FROM checkpoint WHERE revision <= 2 AND valid = 1 ORDER BY revision DESC LIMIT 1").get() as {value:string;revision:number};
   let lists=0,gets=0;
   const port={...records,transaction:<T>(mode:"read"|"write",body:(transaction:Parameters<Parameters<typeof records.transaction>[1]>[0])=>Promise<T>)=>records.transaction(mode,transaction=>body({...transaction,get:(set,key)=>{if(set==="checkpoints")gets++;return transaction.get(set,key);},list:(set,prefix)=>{if(set==="checkpoints")lists++;return transaction.list(set,prefix);}}))};
   const reader=await createBrowserStoreV1(port);lists=0;gets=0;
   const found=await reader.read("a");
   expect([text(found),found?.recovered,found?.revision],row.name).toEqual([oracle.value,oracle.revision!==2,2]);
   expect([text(found),found?.recovered,lists],row.name).toEqual([row.expected,row.recovered,row.checkpointLists]);
   expect(gets,row.name).toBe(1);
  }finally{db.close()}
 }
});

test("committed revision reads only the head record even when the checkpoint is damaged",async()=>{
 for(const row of headRead.cases){
  const records=memoryRecordStoreV1(),writer=await createBrowserStoreV1(records);
  await create(writer,"a");await write(writer,"a",bytes("good"),null);await write(writer,"a",bytes("newest"),1);
  const key=JSON.stringify(["checkpoints","a",2]);
  if(row.head==="missing")records.data.delete(key);
  if(row.head==="corrupt")records.data.set(key,{...records.data.get(key) as object,bytes:bytes("newesT")});
  const db=new Database(":memory:");
  try{
   db.run("CREATE TABLE heads (id TEXT PRIMARY KEY, revision INTEGER)");db.run("INSERT INTO heads VALUES (?, ?)",["a",2]);
   const oracle=db.query("SELECT revision FROM heads WHERE id = ?").get("a") as {revision:number};
   const reads:string[]=[];
   const port={...records,transaction:<T>(mode:"read"|"write",body:(transaction:Parameters<Parameters<typeof records.transaction>[1]>[0])=>Promise<T>)=>records.transaction(mode,transaction=>body({...transaction,get:(set,key)=>{reads.push(`get:${set}`);return transaction.get(set,key);},list:(set,prefix)=>{reads.push(`list:${set}`);return transaction.list(set,prefix);}}))};
   const reader=await createBrowserStoreV1(port);reads.length=0;
   expect(await reader.committedRevision("a"),row.name).toBe(oracle.revision);
   expect(reads,row.name).toEqual(["get:heads"]);reads.length=0;
   expect(await reader.committedRevision("absent")).toBeNull();
   expect(reads).toEqual(["get:heads"]);
  }finally{db.close()}
 }
});

test("a damaged newest checkpoint falls back to the one before and says so",async()=>{
 const records=memoryRecordStoreV1(),store=await createBrowserStoreV1(records);
 await create(store,"a");await write(store,"a",bytes("good"),null);await write(store,"a",bytes("newest"),1);
 const key=JSON.stringify(["checkpoints","a",2]);
 records.data.set(key,{...records.data.get(key) as object,bytes:bytes("newesT")});
 const found=await store.read("a");
 expect([text(found),found!.recovered,found!.revision]).toEqual(["good",true,2]);
 expect(await write(store,"a",bytes("after"),2)).toEqual({ok:true,revision:3});
});

test("references stay with a saved copy until the original is purged",async()=>{
 const store=await createBrowserStoreV1(memoryRecordStoreV1());
 await create(store,"a","","s.draw");await write(store,"a",bytes("one"),null,{schema:"s.draw",references:["b","a"]});
 await write(store,"a",bytes("two"),1,{references:["c"]});
 expect((await store.list()).map(entry=>[entry.id,entry.name,entry.schema])).toEqual([["a","","s.draw"]]);
 await duplicate(store,"a","copy","Copy");
 expect(await store.references("copy")).toEqual(["a","b","c"]);
 await store.remove("a");await purge(store,"a");
 expect([await store.references("a"),await store.references("copy")]).toEqual([[],["a","b","c"]]);
});

test("a database of a newer format is refused and left as it is",async()=>{
 const records=memoryRecordStoreV1({data:new Map([[JSON.stringify(["meta","format"]),BROWSER_STORE_POLICY_V1.format+1]])});
 await expect(createBrowserStoreV1(records)).rejects.toMatchObject({reason:"newer"});
 expect(records.data.size).toBe(1);
});

test("a store a newer tab outdated writes nothing more",async()=>{
 const records=memoryRecordStoreV1(),store=await createBrowserStoreV1(records);
 await create(store,"a");
 await withActiveBrowserCustodyV1(store,locks,"a",async({custody})=>{
  const before=[...records.data];records.outdate();
  expect(store.outdated()).toBe(true);
  expect(await store.write("a",bytes("x"),null,{custody})).toEqual({ok:false,reason:"outdated"});
  expect([...records.data]).toEqual(before);
 });
});

test("a write of a replaced claim is refused, even before the new tab wrote anything",async()=>{
 const store=await createBrowserStoreV1(memoryRecordStoreV1());await create(store,"a");const old=await store.claim("a");
 await write(store,"a",bytes("one"),null,{epoch:old});
 const next=await store.claim("a");
 expect(await write(store,"a",bytes("late"),1,{epoch:old})).toEqual({ok:false,reason:"follower"});
 expect(await write(store,"a",bytes("two"),1,{epoch:next})).toEqual({ok:true,revision:2});
});

test("persistence is asked once and reported as it is",async()=>{
 expect(await requestBrowserPersistenceV1(undefined)).toBe("unsupported");
 expect(await requestBrowserPersistenceV1({persisted:async()=>false,persist:async()=>false})).toBe("evictable");
 expect(await requestBrowserPersistenceV1({persisted:async()=>false,persist:async()=>true})).toBe("persisted");
});

test("an update waits until pending writes are committed",async()=>{
 const target=new EventTarget(),store=await createBrowserStoreV1(memoryRecordStoreV1());
 await create(store,"a");holdUpdateUntil(target,()=>store.settle());
 await withActiveBrowserCustodyV1(store,locks,"a",async({custody})=>{
  const writing=store.write("a",bytes("x"),null,{custody}),held:Promise<unknown>[]=[];
  target.dispatchEvent(new CustomEvent("semio:before-update",{detail:{waitUntil:(promise:Promise<unknown>)=>held.push(promise)}}));
  await Promise.all(held);
  expect(held.length).toBe(1);
  expect(text(await store.read("a"))).toBe("x");
  await writing;
 });
});

test("every notice has English and German words",()=>{
 for(const notice of Object.keys(schema.definitions.Messages.const) as (keyof typeof schema.definitions.Messages.const)[]){
  expect(browserStoreTextV1("en",notice).length).toBeGreaterThan(0);
  expect(browserStoreTextV1("de",notice)).not.toBe(browserStoreTextV1("en",notice));
 }
});

/** ✂️ The port with the page gone after the `cut`-th single put or delete of a write transaction; counts both. */
const cutting=(records:ReturnType<typeof memoryRecordStoreV1>,cut=Infinity)=>{
 const seen={transactions:0,steps:0};
 const step=()=>{if(++seen.steps>cut)throw new Error("page gone");};
 return {seen,port:Object.freeze({...records,transaction:<T>(mode:"read"|"write",body:(transaction:Parameters<Parameters<typeof records.transaction>[1]>[0])=>Promise<T>)=>records.transaction(mode,async transaction=>{
  if(mode==="read")return body(transaction);
  seen.transactions++;
  return body({...transaction,put:(set,key,held)=>{step();transaction.put(set,key,held);},delete:(set,key)=>{step();transaction.delete(set,key);}});
 })})};
};

test("a save cut off after any single write step leaves the drawing as it was, and a whole one leaves the new one",async()=>{
 for(const before of [0,1,3,5]){
  const prepare=async()=>{
   const records=memoryRecordStoreV1(),store=await createBrowserStoreV1(records);
   await create(store,"a","Plan","s");
   for(let revision=1;revision<=before;revision++)await write(store,"a",bytes(`state ${revision}`),revision===1?null:revision-1,{references:[`image ${revision}`]});
   return records;
  };
  const save=async(records:Awaited<ReturnType<typeof prepare>>,cut?:number)=>{
   const wrapped=cutting(records,cut),store=await createBrowserStoreV1(wrapped.port);
   Object.assign(wrapped.seen,{transactions:0,steps:0});
   const written=await write(store,"a",bytes("new state"),before===0?null:before,{references:["new image"]});
   return {written,...wrapped.seen};
  };
  const old=await prepare(),whole=await save(await prepare());
  expect([whole.written.ok,whole.transactions]).toEqual([true,1]);
  for(let cut=0;cut<whole.steps;cut++){
   const records=await prepare(),opening=await createBrowserStoreV1(records),kept=[...records.data];
   const wrapped=cutting(records,cut),cutStore=await createBrowserStoreV1(wrapped.port);
   wrapped.seen.steps=0;
   expect((await write(cutStore,"a",bytes("new state"),before===0?null:before,{references:["new image"]})).ok).toBe(false);
   expect([...records.data]).toEqual(kept);
   expect(text(await opening.read("a"))).toBe(text(await (await createBrowserStoreV1(old)).read("a")));
  }
  const records=await prepare();await save(records);
  expect(text(await (await createBrowserStoreV1(records)).read("a"))).toBe("new state");
 }
});

type Memory=ReturnType<typeof memoryRecordStoreV1>;
const saves=async(store:Awaited<ReturnType<typeof createBrowserStoreV1>>,from:number,count:number)=>{if(from===1)await create(store,"a");for(let revision=from;revision<from+count;revision++)expect((await write(store,"a",bytes(`state ${revision}`),revision===1?null:revision-1)).ok).toBe(true);};
const checkpoints=(records:Memory)=>[...records.data.keys()].map(key=>JSON.parse(key) as (string|number)[]).filter(key=>key[0]==="checkpoints").map(key=>Number(key[2])).sort((a,b)=>a-b);
/** 🧱️ The port whose storage refuses a checkpoint while `full` says so. */
const bounded=(records:Memory,refuses:()=>boolean)=>Object.freeze({...records,transaction:<T>(mode:"read"|"write",body:(transaction:Parameters<Parameters<Memory["transaction"]>[1]>[0])=>Promise<T>)=>records.transaction(mode,transaction=>body({...transaction,put:(set,key,held)=>{if(set==="checkpoints"&&refuses())full();transaction.put(set,key,held);}}))});

test("ten saves after an opened state keep that state, and a newer opened one replaces it",async()=>{
 const records=memoryRecordStoreV1(),store=await createBrowserStoreV1(records);
 await saves(store,1,2);
 expect([await store.prove("a",bytes("state 2")),await store.prove("a",bytes("never stored"))]).toEqual([true,false]);
 await saves(store,3,10);
 expect([text(await store.proven("a")),checkpoints(records)]).toEqual(["state 2",[2,10,11,12]]);
 expect(await store.prove("a",bytes("state 11"))).toBe(true);
 expect([text(await store.proven("a")),checkpoints(records)]).toEqual(["state 11",[10,11,12]]);
 expect(new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/Proven"})(records.data.get(JSON.stringify(["meta","proven","a"])))).toBe(true);
 await store.remove("a");await purge(store,"a");
 expect([...records.data.keys()].some(key=>key.includes("proven"))).toBe(false);
});

test("a full storage gives up unopened intermediates first, never the newest nor the opened one",async()=>{
 const records=memoryRecordStoreV1(),store=await createBrowserStoreV1(records);
 await saves(store,1,1);await store.prove("a",bytes("state 1"));await saves(store,2,3);
 expect(checkpoints(records)).toEqual([1,2,3,4]);
 expect((await write(await createBrowserStoreV1(bounded(records,()=>checkpoints(records).length>=4)),"a",bytes("state 5"),4)).ok).toBe(true);
 expect(checkpoints(records)).toEqual([1,4,5]);
 expect(await write(await createBrowserStoreV1(bounded(records,()=>true)),"a",bytes("state 6"),5)).toEqual({ok:false,reason:"quota"});
 expect([text(await store.read("a")),text(await store.proven("a")),checkpoints(records)]).toEqual(["state 5","state 1",[1,5]]);
});

test("a store without marks is valid, and a mark adds no record set, format or changed shape",async()=>{
 const records=memoryRecordStoreV1(),store=await createBrowserStoreV1(records);
 await saves(store,1,5);
 const before=new Map(records.data);
 expect([await store.proven("a"),text(await store.read("a"))]).toEqual([null,"state 5"]);
 await store.prove("a",bytes("state 5"));
 expect([...records.data.keys()].filter(key=>!before.has(key))).toEqual([JSON.stringify(["meta","proven","a"])]);
 for(const [key,value] of before)expect(records.data.get(key)).toEqual(value);
});


test("thumbnail writes compare the saved head in the same transaction, including purge",async()=>{
 const fixture=await import("./🧫️fixtures/thumbnail-authority.json",{with:{type:"json"}}).then(value=>value.default);
 const records=memoryRecordStoreV1(),first=await createBrowserStoreV1(records,{now:()=>1}),second=await createBrowserStoreV1(records,{now:()=>1});
 await create(first,"a");await write(first,"a",bytes(fixture.states[0]!),null);
 const old=await first.savedSnapshot("a");expect(text(old)).toBe(fixture.states[0]);
 expect(new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/SavedHead"})(old!.head)).toBe(true);
 expect(old!.head.sha256).toBe(createHash("sha256").update(fixture.states[0]!).digest("hex"));
 await create(first,"b");await write(first,"b",bytes(fixture.states[0]!),null);
 expect(await first.setThumbnailForHead("b",old!.head,bytes("wrong document"))).toBe(false);
 expect(await first.unpicturedRevision("a")).toBe(1);
 expect(await first.setThumbnailForHead("a",old!.head,bytes(fixture.pictures[0]!))).toBe(true);
 expect(await second.unpicturedRevision("a")).toBeNull();
 expect(await second.savedSnapshot("a",{unpictured:true})).toBeNull();
 expect(await second.setThumbnailForHead("a",old!.head,bytes("duplicate publication"))).toBe(false);
 await write(second,"a",bytes(fixture.states[1]!),1);
 expect(await first.unpicturedRevision("a")).toBe(2);
 expect(await first.setThumbnailForHead("a",old!.head,bytes("late"))).toBe(false);
 expect(await first.thumbnail("a")).toBeNull();
 const current=await second.savedSnapshot("a");
 expect(await second.setThumbnailForHead("a",current!.head,bytes(fixture.pictures[1]!))).toBe(true);
 await duplicate(second,"a","copy","Copy");
 expect(await first.unpicturedRevision("copy")).toBeNull();
 expect(new TextDecoder().decode((await first.thumbnail("copy"))!.bytes)).toBe(fixture.pictures[1]);
 await second.remove("a");
 await withBrowserCustodyV1(locks,"a",async permit=>{
  const current=await second.readCustody("a",permit);expect(current).not.toBeNull();
  const custody={generation:current!.generation,permit};await second.purgeReserved("a",custody);
  expect(await second.write("a",bytes(fixture.states[0]!),null,{custody})).toEqual({ok:false,reason:"conflict"});
  await recoverBrowserCustodyV1(second,{acknowledge:async()=>({released:0,retained:0})},"a",permit);
 });
 await expect(create(second,"a")).rejects.toMatchObject({reason:"conflict"});
 expect(await first.setThumbnailForHead("a",old!.head,bytes("replayed"))).toBe(false);
 expect(await first.unpicturedRevision("a")).toBeNull();
 expect(await first.thumbnail("a")).toBeNull();
});


test("a damaged head never supplies a saved snapshot",async()=>{
 const records=memoryRecordStoreV1(),store=await createBrowserStoreV1(records);
 await create(store,"a");await write(store,"a",bytes("intact"),null);
 const key=JSON.stringify(["checkpoints","a",1]);
 records.data.set(key,{...records.data.get(key) as object,bytes:bytes("broken")});
 expect(await store.savedSnapshot("a")).toBeNull();
});
