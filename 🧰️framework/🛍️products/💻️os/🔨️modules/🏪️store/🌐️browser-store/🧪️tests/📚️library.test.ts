import {expect,test} from "bun:test";
import Ajv from "ajv";
import raceSchema from "./duplicate-race.schema.json" with {type:"json"};
import recovery from "./recovery-copy.json" with {type:"json"};
import atomicCreation from "./atomic-creation.json" with {type:"json"};
import collisions from "./identity-collisions.json" with {type:"json"};
import cancelledImport from "./cancel-import.json" with {type:"json"};
import published from "./committed-import-signal.json" with {type:"json"};
import cancelled from "./file-preparation-cancel.json" with {type:"json"};
import {Database} from "bun:sqlite";
import storedRace from "./stored-backup-race.json" with {type:"json"};
import storedRaceSchema from "./stored-backup-race.schema.json" with {type:"json"};
import {createBrowserStoreV1,memoryRecordStoreV1,type BrowserStoreV1,type RecordStoreV1} from "../🟦️.ts";
import {BROWSER_DOCUMENT_FILE_V1,browserLibraryV1 as createLibrary,storedDocumentFileV1,type BrowserBlobsV1,type BrowserBlobV1} from "../📚️library/🟦️.ts";
import {browserCustodyHolderV1,withBrowserCustodyV1} from "../🔒️custody/🟦️.ts";

const heldLocks=new Set<string>();
const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>{if(heldLocks.has(name))return run(null);heldLocks.add(name);try{return await run({name,mode:"exclusive"});}finally{heldLocks.delete(name);}}} as unknown as Pick<LockManager,"request">;
const browserLibraryV1=(store:BrowserStoreV1,blobs:BrowserBlobsV1,identity?:()=>string)=>createLibrary(store,blobs,identity,locks);
const writeOwned=(store:BrowserStoreV1,id:string,bytes:Uint8Array,revision:number|null,about:Readonly<{references?:readonly string[];epoch?:number}>={})=>withBrowserCustodyV1(locks,id,async permit=>{const current=await store.readCustody(id,permit);if(current?.state!=="active")throw Error("expected active custody");return store.write(id,bytes,revision,{...about,custody:{generation:current.generation,permit}});});

const selected=async(store:BrowserStoreV1,id:string,bytes:Uint8Array)=>{const proof=await store.proven(id);return {kind:"proven" as const,revision:proof?.revision??1,savedAt:proof?.savedAt??0,bytes};};
const pinOwned=(store:BrowserStoreV1,blobs:BrowserBlobsV1,id:string,parts:readonly BrowserBlobV1[])=>withBrowserCustodyV1(locks,id,async permit=>{const current=await store.readCustody(id,permit);if(current?.state!=="active")throw Error("expected active custody");await blobs.pin(browserCustodyHolderV1(id,current.generation),parts);});

const pins=()=>{
 const held=new Map<string,Set<string>>(),bytes=new Map<string,BrowserBlobV1>();
 const hold=async(holder:string,hashes:readonly string[])=>{for(const hash of hashes)if(bytes.has(hash))(held.get(hash)??held.set(hash,new Set()).get(hash)!).add(holder);return hashes.filter(hash=>!bytes.has(hash));};
 const blobs:BrowserBlobsV1={get:async hash=>bytes.get(hash),pin:async(holder,parts)=>{for(const part of parts)bytes.set(part.hash,part);await hold(holder,parts.map(part=>part.hash));},hold,acknowledge:async holder=>{let released=0;for(const [hash,holders] of held){if(holders.delete(holder))released++;if(!holders.size){held.delete(hash);bytes.delete(hash);}}return {released,retained:0};}};
 return {blobs,bytes};
};
const image:BrowserBlobV1={hash:"h1",mediaType:"image/png",encoding:"identity",bytes:new Uint8Array([137,80,78,71,0,10])};
let next=0;
const library=async()=>{const store=await createBrowserStoreV1(memoryRecordStoreV1()),{blobs,bytes}=pins();return {store,blobs,bytes,library:browserLibraryV1(store,blobs,()=>`id-${++next}`)};};

test("a saved file opens elsewhere with its name, schema, archive and images",async()=>{
 const one=await library(),other=await library(),id=await one.library.create("Plan","s.draw");
 await pinOwned(one.store,one.blobs,id,[image]);
 await writeOwned(one.store,id,new TextEncoder().encode("archive\nbytes"),null,{references:[image.hash]});
 const file=await one.library.file(id),opened=await other.library.open(file);
 expect(new TextDecoder().decode((await other.store.read(opened))!.bytes)).toBe("archive\nbytes");
 expect((await other.library.list()).map(entry=>[entry.name,entry.schema])).toEqual([["Plan","s.draw"]]);
 expect(other.bytes.get(image.hash)!.bytes).toEqual(image.bytes);
});

test("a stored backup keeps the checkpoint, name and references chosen before a concurrent write",async()=>{
 const {initial,later}=storedRace;
 expect(new Ajv().validate(storedRaceSchema,storedRace)).toBe(true);
 const memory=memoryRecordStoreV1(),{blobs}=pins(),id="stored-document";
 let afterRead:(()=>Promise<void>)|undefined;
 const port:RecordStoreV1={...memory,async transaction(mode,body){
  const read=await memory.transaction(mode,body);
  const interleave=mode==="read"?afterRead:undefined;
  if(interleave){afterRead=undefined;await interleave();}
  return read;
 }};
 const store=await createBrowserStoreV1(port);
 const write=async(snapshot:typeof initial,revision:number|null)=>{
  await pinOwned(store,blobs,id,[{...image,hash:snapshot.reference}]);
  expect(await writeOwned(store,id,Uint8Array.of(snapshot.archive),revision,{references:[snapshot.reference]})).toMatchObject({ok:true});
 };
 await browserLibraryV1(store,blobs,()=>id).create(initial.name,"s.draw");
 await write(initial,null);
 afterRead=async()=>{await write(later,1);await store.rename(id,later.name);};

 using sqlite=new Database(":memory:");
 sqlite.exec("create table snapshots (revision integer primary key, name text, archive integer, reference text)");
 const insert=sqlite.query("insert into snapshots values (?, ?, ?, ?)");
 insert.run(1,initial.name,initial.archive,initial.reference);
 insert.run(2,later.name,later.archive,later.reference);
 const expected=sqlite.query("select name, archive, reference from snapshots where revision=1").get();

 const file=await storedDocumentFileV1(store,blobs,id,"Fallback");
 expect(file.complete).toBe(true);
 const bytes=Buffer.from(file.bytes),lengthEnd=bytes.indexOf(10,BROWSER_DOCUMENT_FILE_V1.magic.length);
 const size=Number(bytes.subarray(BROWSER_DOCUMENT_FILE_V1.magic.length,lengthEnd));
 const offset=lengthEnd+1+size,header=JSON.parse(bytes.subarray(lengthEnd+1,offset).toString());
 expect({name:header.name,archive:bytes[offset],reference:header.blobs.map((blob:{hash:string})=>blob.hash).join(",")}).toEqual(expected);
 expect(file.name).toBe(initial.name);
 expect((await store.read(id))?.bytes).toEqual(Uint8Array.of(later.archive));
});

test("an image stays while a copy or an undoable delete still needs it",async()=>{
 const {store,blobs,bytes,library:shelf}=await library(),id=await shelf.create("Plan","s.draw");
 await pinOwned(store,blobs,id,[image]);await writeOwned(store,id,new Uint8Array([1]),null,{references:[image.hash]});
 const copy=await shelf.duplicate(id,"Copy");
 await shelf.remove(id);expect(bytes.has(image.hash)).toBe(true);
 await shelf.purge(id);expect(bytes.has(image.hash)).toBe(true);
 await shelf.remove(copy);await shelf.purge(copy);expect(bytes.has(image.hash)).toBe(false);
});

test("a foreign, truncated or newer file is refused and nothing is added",async()=>{
 const {store,library:shelf}=await library(),id=await shelf.create("Plan","s.draw");
 await writeOwned(store,id,new Uint8Array([1,2,3]),null);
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
 await writeOwned(store,id,new TextEncoder().encode("before"),null);
 broken=true;
 await blobs.pin("loose",[image]);
 expect(await writeOwned(store,id,new TextEncoder().encode("after the change"),1)).toEqual({ok:false,reason:"quota"});
 const file=await shelf.file(id,{archive:new TextEncoder().encode("after the change"),references:[image.hash],name:"Plan",schema:"s.draw"});
 const other=await library(),opened=await other.library.open(file);
 expect(new TextDecoder().decode((await other.store.read(opened))!.bytes)).toBe("after the change");
 expect(other.bytes.has(image.hash)).toBe(true);
});

test("a write that names a file of the stored bytes records it, so the saved file and a copy carry it",async()=>{
 const one=await library(),other=await library(),id=await one.library.create("Plan","s.draw"),bytes=new TextEncoder().encode("archive");
 await writeOwned(one.store,id,bytes,null);
 await pinOwned(one.store,one.blobs,id,[image]);
 await writeOwned(one.store,id,bytes,1,{references:[image.hash]});
 await other.library.open(await one.library.file(id));
 expect(other.bytes.has(image.hash)).toBe(true);
});

test("a document whose file cannot be read is neither saved nor copied, and no incomplete file or copy is left",async()=>{
 const {store,library:shelf}=await library(),id=await shelf.create("Plan","s.draw");
 await writeOwned(store,id,new Uint8Array([1]),null,{references:[image.hash]});
 await expect(shelf.file(id)).rejects.toMatchObject({reason:"failed"});
 await expect(shelf.file(id,{archive:new Uint8Array([2]),references:[],name:"Plan",schema:"s.draw"})).rejects.toMatchObject({reason:"failed"});
 await expect(shelf.duplicate(id,"Copy")).rejects.toMatchObject({reason:"failed"});
 expect((await shelf.list()).map(entry=>entry.id)).toEqual([id]);
});

for(const row of recovery)test(row.name,async()=>{
 const {store,blobs,bytes,library:shelf}=await library(),id=await shelf.create("Plan","s.draw");
 await pinOwned(store,blobs,id,[image]);await writeOwned(store,id,new Uint8Array([1]),null,{references:[image.hash]});expect(await store.prove(id,new Uint8Array([1]))).toBe(true);
 await writeOwned(store,id,new Uint8Array([2]),1,{references:row.failure==="missing"?[image.hash,"missing"]:[image.hash]});
 const retain:BrowserBlobsV1=row.failure==="hold"?{...blobs,hold:async(holder,hashes)=>{await blobs.hold(holder,hashes);throw new Error("retention failed");}}:blobs;
 const candidate=browserLibraryV1({...store,
  references:row.failure==="references"?async()=>{throw new Error("transient read failure");}:store.references,
  copyVersion:row.failure==="write"?async()=>{throw new (await import("../🟦️.ts")).BrowserStoreErrorV1("quota");}:store.copyVersion,
 },retain,()=>`id-${++next}`);
 if(row.copied){
  const copy=await candidate.copyVersion(id,"Previous",await selected(store,id,new Uint8Array([1])));
  expect((await store.read(copy))?.bytes).toEqual(new Uint8Array([1]));
  expect(await store.references(copy)).toEqual([image.hash]);
  await shelf.remove(id);await shelf.purge(id);expect(bytes.has(image.hash)).toBe(true);
 }else{
  await expect(candidate.copyVersion(id,"Previous",await selected(store,id,new Uint8Array([1])))).rejects.toThrow();
  expect((await shelf.list()).map(entry=>entry.id)).toEqual([id]);
  expect((await store.read(id))?.bytes).toEqual(new Uint8Array([2]));
  await shelf.remove(id);await shelf.purge(id);expect(bytes.has(image.hash)).toBe(false);
 }
});

test("purge refuses a restored document without releasing its images",async()=>{
 const {store,blobs,bytes,library:shelf}=await library(),id=await shelf.create("Plan","s.draw");
 await pinOwned(store,blobs,id,[image]);await writeOwned(store,id,new Uint8Array([1]),null,{references:[image.hash]});
 await shelf.remove(id);await shelf.restore(id);
 await expect(shelf.purge(id)).rejects.toThrow();
 expect((await store.read(id))?.bytes).toEqual(new Uint8Array([1]));
 expect(await store.references(id)).toEqual([image.hash]);
 expect(bytes.has(image.hash)).toBe(true);
 expect((await shelf.list()).map(entry=>entry.id)).toEqual([id]);
});

test("purge fences an old writer from recreating the document",async()=>{
 const {store,library:shelf}=await library(),id=await shelf.create("Plan","s.draw"),epoch=await store.claim(id);
 const generation=await withBrowserCustodyV1(locks,id,async permit=>(await store.readCustody(id,permit))!.generation);
 await writeOwned(store,id,new Uint8Array([1]),null,{epoch});
 await shelf.remove(id);await shelf.purge(id);
 await withBrowserCustodyV1(locks,id,async permit=>{expect(await store.write(id,new Uint8Array([2]),null,{epoch,custody:{generation,permit}})).toMatchObject({ok:false});});
 expect(await store.read(id)).toBeNull();
 expect(await shelf.list()).toEqual([]);
});

test("a copy retains an image added while it is being duplicated",async()=>{
 const {store,blobs,bytes,library:shelf}=await library(),id=await shelf.create("Plan","s.draw");
 const race=await import("./duplicate-race.json");
 expect(new Ajv().validate(raceSchema,race.default)).toBe(true);
 const second={...image,hash:race.added,bytes:new Uint8Array([9])};
 await pinOwned(store,blobs,id,[image]);await writeOwned(store,id,new Uint8Array([1]),null,{references:[race.initial]});
 let interleaved=false;
 const concurrent=browserLibraryV1({...store,duplicate:async(...args)=>{
  if(!interleaved){interleaved=true;await pinOwned(store,blobs,id,[second]);await writeOwned(store,id,new Uint8Array([2]),1,{references:[second.hash]});}
  return store.duplicate(...args);
 }},blobs,()=>`id-${++next}`);
 const copy=await concurrent.duplicate(id,race.copyName);
 expect(await store.references(copy)).toEqual([race.initial,race.added]);
 await shelf.remove(id);await shelf.purge(id);
 expect(bytes.has(race.added)).toBe(true);
 expect((await store.read(copy))?.bytes).toEqual(new Uint8Array([2]));
});

test("a refused duplicate releases partial image holds",async()=>{
 const {store,blobs,bytes,library:shelf}=await library(),id=await shelf.create("Plan","s.draw");
 await pinOwned(store,blobs,id,[image]);await writeOwned(store,id,new Uint8Array([1]),null,{references:[image.hash]});
 let attempts=0;
 const conflict=browserLibraryV1({...store,duplicate:async()=>{attempts++;throw new (await import("../🟦️.ts")).BrowserStoreErrorV1("conflict");}},blobs,()=>`id-${++next}`);
 await expect(conflict.duplicate(id,"Copy")).rejects.toMatchObject({reason:"conflict"});
 expect(attempts).toBe(3);expect((await shelf.list()).map(row=>row.id)).toEqual([id]);
 await shelf.remove(id);await shelf.purge(id);expect(bytes.has(image.hash)).toBe(false);
});

test("a partial hold failure releases the duplicate holder",async()=>{
 const {store,blobs,bytes,library:shelf}=await library(),id=await shelf.create("Plan","s.draw");
 await pinOwned(store,blobs,id,[image]);await writeOwned(store,id,new Uint8Array([1]),null,{references:[image.hash]});
 const failing={...blobs,hold:async(holder:string,hashes:readonly string[])=>{await blobs.hold(holder,hashes);throw new Error("hold failed");}};
 const candidate=browserLibraryV1(store,failing,()=>`id-${++next}`);
 await expect(candidate.duplicate(id,"Copy")).rejects.toThrow("hold failed");
 expect((await shelf.list()).map(row=>row.id)).toEqual([id]);
 await shelf.remove(id);await shelf.purge(id);expect(bytes.has(image.hash)).toBe(false);
});

for(const row of atomicCreation)test(row.name,async()=>{
 const original=await library(),id=await original.library.create("Source","s.draw");
 await pinOwned(original.store,original.blobs,id,[image]);await writeOwned(original.store,id,new Uint8Array([1]),null,{references:[image.hash]});
 const file=await original.library.file(id);
 if(row.operation!=="open"){expect(await original.store.prove(id,new Uint8Array([1]))).toBe(true);await writeOwned(original.store,id,new Uint8Array([2]),1);}
 const target=row.operation==="open"?await library():original;
 let release!:()=>void,entered!:()=>void;const wait=new Promise<void>(resolve=>{release=resolve;}),started=new Promise<void>(resolve=>{entered=resolve;});
 const cues: {id:string;revision:number|null}[]=[];target.store.subscribe(change=>cues.push(change),{local:true});
 const wrapped=browserLibraryV1({...target.store,
  openReserved:async (...args)=>{if(row.operation==="open"){entered();await wait;}return target.store.openReserved(...args);},
  copyVersion:async (...args)=>{if(row.operation!=="open"){entered();await wait;}return target.store.copyVersion(...args);},
 },target.blobs,()=>`id-${++next}`);
 const work=row.operation==="open"?wrapped.open(file):wrapped.copyVersion(id,"Previous",await selected(original.store,id,new Uint8Array([1])));
 await Promise.race([started,work.then(()=>{throw Error("published before atomic write");})]);const before=await target.store.list();
 expect(before.map(entry=>entry.id)).toEqual(row.operation==="open"?[]:[id]);expect(cues).toEqual([]);
 release();const made=await work;
 expect((await target.store.read(made))?.bytes).toEqual(new Uint8Array([1]));
 expect(await target.store.references(made)).toEqual([image.hash]);
 await Promise.resolve();expect(cues).toEqual([{id:made,revision:1}]);
});

test("atomic creation refuses a stale recovery source and rolls back its blob holds",async()=>{
 const {store,blobs,bytes,library:shelf}=await library(),id=await shelf.create("Source","s.draw");
 await pinOwned(store,blobs,id,[image]);await writeOwned(store,id,new Uint8Array([1]),null,{references:[image.hash]});expect(await store.prove(id,new Uint8Array([1]))).toBe(true);
 let entered!:()=>void,release!:()=>void;const started=new Promise<void>(resolve=>{entered=resolve;}),wait=new Promise<void>(resolve=>{release=resolve;});
 const wrapped=browserLibraryV1({...store,copyVersion:async(...args)=>{entered();await wait;return store.copyVersion(...args);}},blobs,()=>`id-${++next}`);
 const copy=wrapped.copyVersion(id,"Previous",await selected(store,id,new Uint8Array([1])));await Promise.race([started,copy.then(()=>{throw Error("published before atomic write");})]);
 await shelf.remove(id);await shelf.purge(id);release();
 await expect(copy).rejects.toThrow();expect(await shelf.list()).toEqual([]);expect(bytes.has(image.hash)).toBe(false);
});

test("a refused atomic portable import leaves no row or held blob",async()=>{
 const original=await library(),id=await original.library.create("Source","s.draw");
 await pinOwned(original.store,original.blobs,id,[image]);await writeOwned(original.store,id,new Uint8Array([1]),null,{references:[image.hash]});
 const file=await original.library.file(id),target=await library();
 const shelf=browserLibraryV1({...target.store,openReserved:async()=>{throw new (await import("../🟦️.ts")).BrowserStoreErrorV1("quota");}},target.blobs,()=>`id-${++next}`);
 await expect(shelf.open(file)).rejects.toThrow();expect(await target.library.list()).toEqual([]);expect(target.bytes.size).toBe(0);
});

test("recovery copy refuses changed source references without publishing a partial row",async()=>{
 const {store,blobs,bytes,library:shelf}=await library(),id=await shelf.create("Source","s.draw");
 await pinOwned(store,blobs,id,[image]);await writeOwned(store,id,new Uint8Array([1]),null,{references:[image.hash]});expect(await store.prove(id,new Uint8Array([1]))).toBe(true);
 let entered!:()=>void,release!:()=>void;const started=new Promise<void>(resolve=>{entered=resolve;}),wait=new Promise<void>(resolve=>{release=resolve;});
 const wrapped=browserLibraryV1({...store,copyVersion:async(...args)=>{entered();await wait;return store.copyVersion(...args);}},blobs,()=>`id-${++next}`);
 const copy=wrapped.copyVersion(id,"Previous",await selected(store,id,new Uint8Array([1])));await started;
 const newer={...image,hash:"h2"};await pinOwned(store,blobs,id,[newer]);await writeOwned(store,id,new Uint8Array([2]),1,{references:[newer.hash]});release();
 await expect(copy).rejects.toMatchObject({reason:"conflict"});
 expect((await shelf.list()).map(entry=>entry.id)).toEqual([id]);
 await shelf.remove(id);await shelf.purge(id);expect(bytes.size).toBe(0);
});

test("a destination collision does not replace existing archive data",async()=>{
 const {store,library:shelf}=await library(),id=await shelf.create("Existing","s.draw");
 await writeOwned(store,id,new Uint8Array([7]),null);
 await withBrowserCustodyV1(locks,id,async permit=>{await expect(store.reserveCustody(id,permit)).rejects.toMatchObject({reason:"conflict"});});
 expect((await store.read(id))?.bytes).toEqual(new Uint8Array([7]));
 expect((await shelf.list()).map(entry=>entry.name)).toEqual(["Existing"]);
});

test("a failed transaction publishes no archive row, event or cue",async()=>{
 const records=memoryRecordStoreV1({beforeCommit:()=>{if(refuse)throw new DOMException("full","QuotaExceededError");}});
 let refuse=false;const store=await createBrowserStoreV1(records),cues:unknown[]=[];store.subscribe(change=>cues.push(change),{local:true});
 using sqlite=new Database(":memory:");sqlite.exec("create table catalogue (id text); create table checkpoints (id text); create table events (id text)");
 try{sqlite.exec("begin; insert into catalogue values ('new'); insert into checkpoints values ('new'); insert into events values ('new'); rollback");}catch(error){sqlite.exec("rollback");throw error;}
 const expected=sqlite.query("select (select count(*) from catalogue)+(select count(*) from checkpoints)+(select count(*) from events) as count").get() as {count:number};
 const before=await store.history();
 await withBrowserCustodyV1(locks,"new",async permit=>{const {generation}=await store.reserveCustody("new",permit);refuse=true;await expect(store.openReserved("new","Imported","s.draw",new Uint8Array([1]),[image.hash],{generation,permit})).rejects.toMatchObject({reason:"quota"});});
 expect(await store.list()).toEqual([]);expect(await store.read("new")).toBeNull();expect(await store.history()).toEqual(before);expect(cues).toEqual([]);
 expect((await store.list()).length+Number((await store.read("new"))!==null)+(await store.history()).length-before.length).toBe(expected.count);
});

for(const operation of collisions.operations)test(`a colliding ${operation} preserves the existing document blob holder`,async()=>{
 const {store,blobs,bytes,library:shelf}=await library(),source=await shelf.create("Source","s.draw"),victim=await shelf.create("Existing","s.draw");
 const existing={...image,hash:"existing"};await pinOwned(store,blobs,source,[image]);await pinOwned(store,blobs,victim,[existing]);
 await writeOwned(store,source,Uint8Array.of(1),null,{references:[image.hash]});await writeOwned(store,victim,Uint8Array.of(2),null,{references:[existing.hash]});
 const file=await shelf.file(source),colliding=browserLibraryV1(store,blobs,()=>victim);
 await expect(operation==="duplicate"?colliding.duplicate(source,"Copy"):operation==="copyVersion"?colliding.copyVersion(source,"Copy",await selected(store,source,Uint8Array.of(1))):colliding.open(file)).rejects.toThrow();
 expect(bytes.has(existing.hash)).toBe(true);expect((await store.read(victim))?.bytes).toEqual(Uint8Array.of(2));
});

test("a custody reservation fences competing creation and survives purge",async()=>{
 const {store,library:shelf}=await library(),id="reserved";let generation=0;
 await withBrowserCustodyV1(locks,id,async permit=>{
  generation=(await store.reserveCustody(id,permit)).generation;const custody={generation,permit};
  await expect(store.reserveCustody(id,permit)).rejects.toMatchObject({reason:"conflict"});
  expect(await store.write(id,Uint8Array.of(3),null,{custody})).toMatchObject({ok:false});
  await store.openReserved(id,"First","s.draw",Uint8Array.of(1),[],custody);
 });
 await shelf.remove(id);await shelf.purge(id);
 await withBrowserCustodyV1(locks,id,async permit=>{await expect(store.reserveCustody(id,permit)).rejects.toMatchObject({reason:"conflict"});expect(await store.write(id,Uint8Array.of(2),null,{custody:{generation,permit}})).toMatchObject({ok:false});});
});

test("competing reservations do not share destination custody",async()=>{
 const {store}=await library(),entered=Promise.withResolvers<void>(),release=Promise.withResolvers<void>();
 const first=withBrowserCustodyV1(locks,"same",async permit=>{const row=await store.reserveCustody("same",permit);entered.resolve();await release.promise;return row;});
 await entered.promise;const second=withBrowserCustodyV1(locks,"same",permit=>store.reserveCustody("same",permit));
 await expect(second).rejects.toThrow("browser-custody.busy");release.resolve();expect((await first).state).toBe("pending");
 using sqlite=new Database(":memory:");sqlite.exec("create table identities (id text primary key)");
 const insert=sqlite.query("insert or ignore into identities values (?)");expect([insert.run("same").changes,insert.run("same").changes].reduce((a,b)=>a+b,0)).toBe(1);
});

test("reservation fences another creator while blob retention is pending",async()=>{
 const {store,blobs,library:shelf}=await library(),id=await shelf.create("Source","s.draw");
 await pinOwned(store,blobs,id,[image]);await writeOwned(store,id,Uint8Array.of(1),null,{references:[image.hash]});
 let entered!:()=>void,release!:()=>void;const started=new Promise<void>(resolve=>{entered=resolve;}),wait=new Promise<void>(resolve=>{release=resolve;});
 const held={...blobs,hold:async(holder:string,hashes:readonly string[])=>{entered();await wait;return blobs.hold(holder,hashes);}};
 const copy=browserLibraryV1(store,held,()=>"pending").duplicate(id,"Copy");await started;
 await expect(browserLibraryV1(store,blobs,()=>"pending").create("Other","s.draw")).rejects.toThrow("browser-custody.busy");
 await expect(writeOwned(store,"pending",Uint8Array.of(2),null)).rejects.toThrow("browser-custody.busy");
 release();expect(await copy).toBe("pending");expect((await store.read("pending"))?.bytes).toEqual(Uint8Array.of(1));
});

test("existing purged generations cannot be reserved even without a retirement marker",async()=>{
 const records=memoryRecordStoreV1(),store=await createBrowserStoreV1(records),{blobs}=pins(),shelf=browserLibraryV1(store,blobs,()=>"old");
 await shelf.create("Old","s.draw");const generation=await withBrowserCustodyV1(locks,"old",async permit=>(await store.readCustody("old",permit))!.generation);await shelf.remove("old");await shelf.purge("old");
 await records.transaction("write",async transaction=>{transaction.delete("meta",["identity-reservation","old"]);});
 await withBrowserCustodyV1(locks,"old",async permit=>{await expect(store.reserveCustody("old",permit)).rejects.toMatchObject({reason:"conflict"});expect(await store.write("old",Uint8Array.of(1),null,{custody:{generation,permit}})).toMatchObject({ok:false});});
});

test("an archive committed after the notification channel closes retains its images", async () => {
 const source=await library(),id=await source.library.create(published.name,published.schema);
 await pinOwned(source.store,source.blobs,id,[image]);
 await writeOwned(source.store,id,Uint8Array.from(published.archive),null,{references:[image.hash]});
 const file=await source.library.file(id);
 const channel=new BroadcastChannel("draw-import-notice-"+crypto.randomUUID());
 const store=await createBrowserStoreV1(memoryRecordStoreV1(),{channel}),{blobs,bytes}=pins();
 const shelf=browserLibraryV1(store,blobs,()=>published.id);
 const local: {id:string;revision:number|null}[]=[];
 const stop=shelf.subscribe(change=>local.push(change));
 channel.close();
 const outcome=await shelf.open(file).catch(error=>error);
 try{
  expect((await store.read(published.id))?.bytes).toEqual(Uint8Array.from(published.archive));
  expect(bytes.has(image.hash)).toBe(true);
  expect(outcome).toBe(published.id);
  expect(local).toEqual([{id:published.id,revision:published.revision}]);
  expect(await shelf.file(published.id)).toEqual(file);
 }finally{stop();store.close();}
});

test("cancelling file preparation releases the caller before a blocked image settles", async () => {
 const source=await library(),id=await source.library.create("Two images","s.draw");
 const second={...image,hash:cancelled.unread},reads:string[]=[];
 await pinOwned(source.store,source.blobs,id,[image,second]);
 await writeOwned(source.store,id,new Uint8Array([9]),null,{references:[cancelled.first,cancelled.unread]});
 const entered=Promise.withResolvers<void>(),reading=Promise.withResolvers<BrowserBlobV1>();
 const shelf=browserLibraryV1(source.store,{...source.blobs,get(hash){reads.push(hash);entered.resolve();return hash===cancelled.first?reading.promise:source.blobs.get(hash);}});
 const control=new AbortController(),reason=new DOMException(cancelled.reason,"AbortError");
 const preparing=shelf.file(id,undefined,control.signal).then(()=>null,error=>error);
 await entered.promise;
 try{
  control.abort(reason);
  const observed=await Promise.race([preparing,new Promise(resolve=>setTimeout(resolve,0,"still preparing"))]);
  expect(observed).toBe(reason);
 }finally{reading.resolve(image);await preparing;}
 expect(reads).toEqual([cancelled.first]);
 expect((await source.library.file(id)).length).toBeGreaterThan(1);
});

test("cancelled import during blob retention never publishes and releases its holder",async()=>{
 const original=await library(),id=await original.library.create("Source","s.draw");
 await pinOwned(original.store,original.blobs,id,[image]);await writeOwned(original.store,id,Uint8Array.of(1),null,{references:[image.hash]});
 const file=await original.library.file(id),target=await library(),controller=new AbortController();
 let entered!:()=>void,release!:()=>void;const started=new Promise<void>(resolve=>{entered=resolve;}),wait=new Promise<void>(resolve=>{release=resolve;});
 const blobs={...target.blobs,pin:async(holder:string,parts:readonly BrowserBlobV1[])=>{await target.blobs.pin(holder,parts);entered();await wait;}};
 const shelf=browserLibraryV1(target.store,blobs,()=>`id-${++next}`),cues:unknown[]=[];target.store.subscribe(cue=>cues.push(cue),{local:true});
 const work=shelf.open(file,controller.signal);await started;controller.abort();release();
 await expect(work).rejects.toMatchObject({name:"AbortError"});expect(await target.library.list()).toEqual([]);expect(target.bytes.size).toBe(0);expect(cues).toEqual([]);
});

test("cancellation while queuing publication rolls back the transaction",async()=>{
 const records=memoryRecordStoreV1(),controller=new AbortController();let armed=false;
 const port:RecordStoreV1={...records,transaction:(mode,body)=>records.transaction(mode,transaction=>body({...transaction,put:(set,key,value)=>{transaction.put(set,key,value);if(armed&&set==="events")controller.abort();}}))};
 const store=await createBrowserStoreV1(port),cues:unknown[]=[];store.subscribe(cue=>cues.push(cue),{local:true});
 await withBrowserCustodyV1(locks,"pending",async permit=>{const {generation}=await store.reserveCustody("pending",permit);armed=true;await expect(store.openReserved("pending","File","s.draw",Uint8Array.of(1),[],{generation,permit},controller.signal)).rejects.toMatchObject({name:"AbortError"});});
 using sqlite=new Database(":memory:");sqlite.exec("create table catalogue (id text); begin; insert into catalogue values ('pending'); rollback");
 const expected=sqlite.query("select count(*) as count from catalogue").get() as {count:number};
 expect(expected.count).toBe(cancelledImport.publishedRows);expect((await store.list()).length).toBe(cancelledImport.publishedRows);expect(await store.history()).toEqual([]);expect(cues).toEqual([]);
});

test("an import that committed before cancellation keeps its archive and blob custody",async()=>{
 const original=await library(),id=await original.library.create("Source","s.draw");
 await pinOwned(original.store,original.blobs,id,[image]);await writeOwned(original.store,id,Uint8Array.of(1),null,{references:[image.hash]});
 const file=await original.library.file(id),target=await library(),controller=new AbortController();
 let entered!:()=>void,release!:()=>void;const started=new Promise<void>(resolve=>{entered=resolve;}),wait=new Promise<void>(resolve=>{release=resolve;});
 const wrapped={...target.store,openReserved:async(...args:Parameters<typeof target.store.openReserved>)=>{await target.store.openReserved(...args);entered();await wait;}};
 const shelf=browserLibraryV1(wrapped,target.blobs,()=>`id-${++next}`),work=shelf.open(file,controller.signal);
 await started;controller.abort();release();const imported=await work;
 expect((await target.store.read(imported))?.bytes).toEqual(Uint8Array.of(1));expect(await target.store.references(imported)).toEqual([image.hash]);expect(target.bytes.has(image.hash)).toBe(true);
});

test("a partial recovery file reopens with its exact archive and available image",async()=>{
 const {blake3}=await import("@noble/hashes/blake3.js");
 const {encodeDocumentArchiveBytes,decodeDocumentArchiveBytes}=await import("@semio-tech/framework/wire-contracts");
 const {withTemporaryBrowserImagesV1}=await import("../🫧️images/🟦️.ts");
 const {documentFileV1}=await import("../📚️library/🟦️.ts");
 const content=Uint8Array.of(5),good=Buffer.from(blake3(content)).toString("hex"),missing="a".repeat(64);
 const archive=encodeDocumentArchiveBytes({parent_pack:Uint8Array.of(3,7),parent_spr:new TextEncoder().encode(good+":"+missing),members:[]});
 const source=pins(),part={hash:good,mediaType:"image/png",encoding:"identity",bytes:content};await source.blobs.pin("original",[part]);
 const warned:string[]=[];
 const file=await withTemporaryBrowserImagesV1(source.blobs,[good+":1b",missing+":1b"],undefined,async hashes=>documentFileV1({name:"Partial",schema:"s.draw"},archive,await Promise.all(hashes.map(async hash=>(await source.blobs.get(hash))!))),hash=>warned.push(hash));
 const other=await library(),id=await other.library.open(file),opened=(await other.store.read(id))!.bytes;
 expect(opened).toEqual(archive);
 expect(new TextDecoder().decode(decodeDocumentArchiveBytes(opened).parent_spr)).toBe(good+":"+missing);
 expect(warned).toEqual([missing]);expect(other.bytes.get(good)?.bytes).toEqual(content);expect(other.bytes.has(missing)).toBe(false);
 expect((await other.library.list()).map(entry=>[entry.name,entry.schema])).toEqual([["Partial","s.draw"]]);
});


test("recovery copies require the exact proven checkpoint",async()=>{
 const {default:rows}=await import("./proven-copy.json"),{default:schema}=await import("./proven-copy.schema.json");expect(new Ajv().validate(schema,rows)).toBe(true);
 for(const row of rows){
  const {store,library:shelf}=await library(),id=await shelf.create("Source","s.draw"),original=Uint8Array.of(1),candidate=Uint8Array.from(row.archive);
  await writeOwned(store,id,original,null);if(row.prove)expect(await store.prove(id,original)).toBe(true);
  const digest=async(value:Uint8Array)=>Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",value))).join(",");
  expect(row.accepted).toBe(row.prove&&await digest(original)===await digest(candidate));
  if(row.accepted){const copy=await shelf.copyVersion(id,"Previous",await selected(store,id,candidate));expect((await store.read(copy))?.bytes).toEqual(original);}
  else {await expect(shelf.copyVersion(id,"Previous",await selected(store,id,candidate))).rejects.toMatchObject({reason:"conflict"});expect((await shelf.list()).map(entry=>entry.id)).toEqual([id]);}
 }
});


test("recovery copy rejects a proof advanced during image retention",async()=>{
 const {store,blobs,library:shelf}=await library(),id=await shelf.create("Source","s.draw");
 await writeOwned(store,id,Uint8Array.of(1),null);expect(await store.prove(id,Uint8Array.of(1))).toBe(true);await writeOwned(store,id,Uint8Array.of(2),1);
 const entered=Promise.withResolvers<void>(),release=Promise.withResolvers<void>();
 const candidate=browserLibraryV1({...store,copyVersion:async(...args)=>{entered.resolve();await release.promise;return store.copyVersion(...args);}},blobs,()=>`id-${++next}`);
 const copying=candidate.copyVersion(id,"Previous",await selected(store,id,Uint8Array.of(1)));await entered.promise;expect(await store.prove(id,Uint8Array.of(2))).toBe(true);release.resolve();
 await expect(copying).rejects.toMatchObject({reason:"conflict"});expect((await shelf.list()).map(row=>row.id)).toEqual([id]);expect((await store.read(id))?.bytes).toEqual(Uint8Array.of(2));
});

test("recovery copy refuses tampered checkpoint bytes with an unchanged stored digest",async()=>{
 const records=memoryRecordStoreV1(),store=await createBrowserStoreV1(records),{blobs}=pins(),shelf=browserLibraryV1(store,blobs,()=>`id-${++next}`),id=await shelf.create("Source","s.draw");
 await writeOwned(store,id,Uint8Array.of(1),null);expect(await store.prove(id,Uint8Array.of(1))).toBe(true);const original=await selected(store,id,Uint8Array.of(1));
 await records.transaction("write",async tx=>{const held=await tx.get("checkpoints",[id,1]) as {sha256:string;savedAt:number;bytes:Uint8Array};tx.put("checkpoints",[id,1],{...held,bytes:Uint8Array.of(9)});});
 await expect(shelf.copyVersion(id,"Previous",original)).rejects.toMatchObject({reason:"conflict"});expect((await shelf.list()).map(row=>row.id)).toEqual([id]);
});


test("explicit recovery selection copies only a verified older or current proven checkpoint",async()=>{
 const {default:cases}=await import("./recovery-selection.json"),{default:schema}=await import("./recovery-selection.schema.json"),{default:owner}=await import("../🧬️schema/🔣️.json");expect(new Ajv().validate(schema,cases)).toBe(true);const valid=new Ajv().compile(owner.definitions.RecoverySelection);
 for(const row of cases){
  const {store,library:shelf}=await library(),id=await shelf.create("Source","s.draw");
  await writeOwned(store,id,Uint8Array.of(1),null);expect(await store.prove(id,Uint8Array.of(1))).toBe(true);
  await writeOwned(store,id,Uint8Array.of(2),1);await writeOwned(store,id,Uint8Array.of(3),2);
  const old=await store.previous(id),proved=await store.proven(id);expect(old).toMatchObject({revision:2,bytes:Uint8Array.of(2)});
  const base=row.revision===1?proved!:row.revision===3?(await store.read(id))!:old!,selection={kind:row.kind,revision:row.revision,savedAt:base.savedAt,bytes:row.bytes?Uint8Array.from(row.bytes):base.bytes};expect(valid({kind:selection.kind,revision:selection.revision,savedAt:selection.savedAt})).toBe(true);
  if(row.accepted){const made=await shelf.copyVersion(id,"Recovered",selection as never);expect((await store.read(made))?.bytes).toEqual(selection.bytes);}
  else{await expect(shelf.copyVersion(id,"Recovered",selection as never)).rejects.toMatchObject({reason:"conflict"});expect((await shelf.list()).map(entry=>entry.id)).toEqual([id]);}
 }
});
