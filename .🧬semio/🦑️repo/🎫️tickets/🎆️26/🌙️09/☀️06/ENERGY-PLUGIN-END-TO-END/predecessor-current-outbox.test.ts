import {expect, test} from "bun:test";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import Ajv from "ajv";
import {recoveryIndexedDbV1} from "./recovery-idb-fixture.ts";
import {durableOutbox} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🗄️durable/🟦️.ts";
import {browserBlobStore} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import blobLaw from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🧫️fixtures/🔣️.json";
import law from "./predecessor-current-outbox.fixture.json";
function exclusiveLocks(beforeProbe?: (name: string) => Promise<void>) {
 const held=new Set<string>();
 const locks={
  async request<T>(name:string,options:LockOptions|LockGrantedCallback<T>,callback?:LockGrantedCallback<T>):Promise<T>{
   const body=typeof options==="function"?options:callback!;
   if(held.has(name)){
    if(typeof options!=="function"&&options.ifAvailable)return body(null);
    throw new Error("unexpected blocking lock request");
   }
   held.add(name);
   try{
    if(typeof options!=="function"&&options.ifAvailable)await beforeProbe?.(name);
    return await body({name,mode:"exclusive"});
   }finally{held.delete(name)}
  },
  async query(){return {held:[...held].map(name=>({name,mode:"exclusive" as const,clientId:"test"}))}},
 };
 return {locks,held};
}


test("released predecessor continues its own v1 outbox while the current source writer coexists",async()=>{
 const schema={type:"object",required:["scope","before","after","current","databaseVersion"],properties:{scope:{type:"object",required:["user","document"],properties:{user:{type:"string"},document:{type:"string"}}},before:{type:"string"},after:{type:"string"},current:{type:"string"},databaseVersion:{const:1}}};expect(new Ajv().validate(schema,law)).toBe(true);
 const source=await readFile("/Users/ueli/Documents/bem.semio-tech.com/🧶️bundles.2f285309ad4194da/🧵️backbone-worker-D7bFC-Eg.js","utf8");
 expect(createHash("sha256").update(source).digest("hex")).toBe("e929278f2c3accf43d726f96fd5c9ed4c701aedddc6ced920075c9b94366cbd0");
 const start=source.indexOf("const E6=\"semio-outbox\""),end=source.indexOf("let O6;const ap=",start);expect(start).toBeGreaterThanOrEqual(0);expect(end).toBeGreaterThan(start);
 const legacy=new Function(source.slice(start,end)+";return R6;")(),{IDBFactory}=await recoveryIndexedDbV1(),factory=new IDBFactory();
 const {locks,held}=exclusiveLocks();
 const old=legacy({factory,locks}).writer(law.scope),current=durableOutbox({factory,locks}).writer(law.scope);
 const edit=(id:string)=>({id,dependencies:[],payload:{exact:id}});
 try{
  old.append([edit(law.before)]);await old.settled();
  expect(await current.adopt()).toEqual([]);
  current.append([edit(law.current)]);await current.settled();
  old.append([edit(law.after)]);await old.settled();
  expect(await current.adopt()).toEqual([]);
  const request=factory.open("semio-outbox",law.databaseVersion),db=await new Promise<IDBDatabase>((resolve,reject)=>{request.onsuccess=()=>resolve(request.result);request.onerror=()=>reject(request.error)});
  try{
   expect(db.version).toBe(1);
   const read=()=>new Promise<any[]>((resolve,reject)=>{const req=db.transaction("entries","readonly").objectStore("entries").getAll();req.onsuccess=()=>resolve(req.result);req.onerror=()=>reject(req.error)});
   const live=await read();expect(live.map(row=>row.id)).toEqual([law.before,law.current,law.after]);
   expect(live.map(row=>row.writer)).toEqual([old.writer,current.writer,old.writer]);
   expect(live.map(row=>row.payload)).toEqual([edit(law.before).payload,edit(law.current).payload,edit(law.after).payload]);
   await old.close();for(let i=0;i<20&&held.has(`semio-outbox-writer:${old.writer}`);i++)await Promise.resolve();
   expect(held.has(`semio-outbox-writer:${old.writer}`)).toBe(false);
   const adopted=await current.adopt();expect(adopted.map(row=>row.id)).toEqual([law.before,law.after]);
   const after=await read();expect(after.map(row=>row.id)).toEqual([law.before,law.current,law.after]);expect(after.every(row=>row.writer===current.writer)).toBe(true);
   expect(after.map(row=>row.payload)).toEqual(live.map(row=>row.payload));
  }finally{db.close()}
 }finally{await old.close();await current.close()}
});


test("without writer-lock proof the current adopter leaves both predecessor drafts in place",async()=>{
 const source=await readFile("/Users/ueli/Documents/bem.semio-tech.com/🧶️bundles.2f285309ad4194da/🧵️backbone-worker-D7bFC-Eg.js","utf8");
 expect(createHash("sha256").update(source).digest("hex")).toBe("e929278f2c3accf43d726f96fd5c9ed4c701aedddc6ced920075c9b94366cbd0");
 const start=source.indexOf("const E6=\"semio-outbox\""),end=source.indexOf("let O6;const ap=",start);expect(start).toBeGreaterThanOrEqual(0);expect(end).toBeGreaterThan(start);
 const legacy=new Function(source.slice(start,end)+";return R6;")(),{IDBFactory}=await recoveryIndexedDbV1(),factory=new IDBFactory();
 const old=legacy({factory}).writer(law.scope),current=durableOutbox({factory}).writer(law.scope);
 try{
  old.append([{id:law.before,dependencies:[],payload:{exact:law.before}}]);await old.settled();
  await expect(current.adopt()).rejects.toThrow("writer locks are unavailable");
  old.append([{id:law.after,dependencies:[],payload:{exact:law.after}}]);await old.settled();
  await expect(current.adopt()).rejects.toThrow("writer locks are unavailable");
  const {locks}=exclusiveLocks(), recovered=durableOutbox({factory,locks}).writer(law.scope);
  try{const rows=await recovered.adopt();expect(rows.map(row=>row.id)).toEqual([law.before,law.after]);}finally{await recovered.close()}
 }finally{await old.close();await current.close()}
});


test("discard refuses an unbounded scope and preserves active predecessor rows",async()=>{
 const source=await readFile("/Users/ueli/Documents/bem.semio-tech.com/🧶️bundles.2f285309ad4194da/🧵️backbone-worker-D7bFC-Eg.js","utf8");
 expect(createHash("sha256").update(source).digest("hex")).toBe("e929278f2c3accf43d726f96fd5c9ed4c701aedddc6ced920075c9b94366cbd0");
 const start=source.indexOf("const E6=\"semio-outbox\""),end=source.indexOf("let O6;const ap=",start);expect(start).toBeGreaterThanOrEqual(0);expect(end).toBeGreaterThan(start);
 const legacy=new Function(source.slice(start,end)+";return R6;")(),{IDBFactory}=await recoveryIndexedDbV1(),factory=new IDBFactory();
 const {locks,held}=exclusiveLocks();
 const old=legacy({factory,locks}).writer(law.scope),current=durableOutbox({factory,locks});
 try{
  old.append([{id:law.before,dependencies:[],payload:{exact:law.before}}]);await old.settled();
  expect(held.has(`semio-outbox-writer:${old.writer}`)).toBe(true);expect(await current.count(law.scope.user)).toBe(1);
  await expect(current.discard(law.scope as never)).rejects.toThrow("unreplayed draft selection");
  expect(await current.count(law.scope.user)).toBe(1);
  old.append([{id:law.after,dependencies:[],payload:{exact:law.after}}]);await old.settled();expect(await current.count(law.scope.user)).toBe(2);
  const request=factory.open("semio-outbox",law.databaseVersion),db=await new Promise<IDBDatabase>((resolve,reject)=>{request.onsuccess=()=>resolve(request.result);request.onerror=()=>reject(request.error)});
  try{
   const read=()=>new Promise<any[]>((resolve,reject)=>{const req=db.transaction("entries","readonly").objectStore("entries").getAll();req.onsuccess=()=>resolve(req.result);req.onerror=()=>reject(req.error)});
   const rows=await read();
   expect(rows.map(row=>row.id)).toEqual([law.before,law.after]);expect(rows.every(row=>row.writer===old.writer)).toBe(true);
   const writer=current.writer(law.scope);
   try{
    writer.append([{id:law.current,dependencies:[],payload:{exact:law.current}}]);await writer.settled();
    const prefix=(await read()).find(row=>row.writer===writer.writer).sequence;
    const later=law.current+"-later";
    writer.append([{id:later,dependencies:[],payload:{exact:later}}]);await writer.settled();
    await expect(current.discard({...law.scope,writer:writer.writer,through:NaN})).rejects.toThrow("unreplayed draft selection");
    await current.discard({...law.scope,writer:writer.writer,through:prefix});
    expect((await read()).map(row=>row.id)).toEqual([law.before,law.after,later]);
   }finally{await writer.close()}
  }finally{db.close()}
 }finally{await old.close()}
});


test("released predecessor writer can append after close without reacquiring its prior writer lock",async()=>{
 const source=await readFile("/Users/ueli/Documents/bem.semio-tech.com/🧶️bundles.2f285309ad4194da/🧵️backbone-worker-D7bFC-Eg.js","utf8");
 expect(createHash("sha256").update(source).digest("hex")).toBe("e929278f2c3accf43d726f96fd5c9ed4c701aedddc6ced920075c9b94366cbd0");
 const start=source.indexOf("const E6=\"semio-outbox\""),end=source.indexOf("let O6;const ap=",start);expect(start).toBeGreaterThanOrEqual(0);expect(end).toBeGreaterThan(start);
 const legacy=new Function(source.slice(start,end)+";return R6;")(),{IDBFactory}=await recoveryIndexedDbV1(),factory=new IDBFactory();
 const {locks,held}=exclusiveLocks();
 const old=legacy({factory,locks}).writer(law.scope),current=durableOutbox({factory,locks}),name=`semio-outbox-writer:${old.writer}`;
 try{
  old.append([{id:law.before,dependencies:[],payload:{exact:law.before}}]);await old.settled();expect(held.has(name)).toBe(true);
  await old.close();for(let i=0;i<20&&held.has(name);i++)await Promise.resolve();expect(held.has(name)).toBe(false);
  await locks.request(name,async()=>{expect(held.has(name)).toBe(true);old.append([{id:law.after,dependencies:[],payload:{exact:law.after}}]);await old.settled();expect(await current.count(law.scope.user)).toBe(2);});
 }finally{await old.close()}
});


test("released predecessor late remove can delete its adopted row while its old writer lock is held",async()=>{
 const source=await readFile("/Users/ueli/Documents/bem.semio-tech.com/🧶️bundles.2f285309ad4194da/🧵️backbone-worker-D7bFC-Eg.js","utf8");
 expect(createHash("sha256").update(source).digest("hex")).toBe("e929278f2c3accf43d726f96fd5c9ed4c701aedddc6ced920075c9b94366cbd0");
 const start=source.indexOf("const E6=\"semio-outbox\""),end=source.indexOf("let O6;const ap=",start);expect(start).toBeGreaterThanOrEqual(0);expect(end).toBeGreaterThan(start);
 const legacy=new Function(source.slice(start,end)+";return R6;")(),{IDBFactory}=await recoveryIndexedDbV1(),factory=new IDBFactory();
 const {locks,held}=exclusiveLocks();
 const old=legacy({factory,locks}).writer(law.scope),current=durableOutbox({factory,locks}),adopter=current.writer(law.scope),name=`semio-outbox-writer:${old.writer}`;
 try{
  old.append([{id:law.before,dependencies:[],payload:{exact:law.before}}]);await old.settled();await old.close();
  for(let i=0;i<20&&held.has(name);i++)await Promise.resolve();expect(held.has(name)).toBe(false);
  const rows=await adopter.adopt();expect(rows.map(row=>row.id)).toEqual([law.before]);expect(rows[0]!.writer).toBe(adopter.writer);
  await locks.request(name,async()=>{expect(held.has(name)).toBe(true);old.remove([law.before]);await old.settled();expect(await current.count(law.scope.user)).toBe(0)});
 }finally{await old.close();await adopter.close()}
});

test("adoption claims the observed sequence and leaves a predecessor append during the probe untouched",async()=>{
 const source=await readFile("/Users/ueli/Documents/bem.semio-tech.com/🧶️bundles.2f285309ad4194da/🧵️backbone-worker-D7bFC-Eg.js","utf8");
 expect(createHash("sha256").update(source).digest("hex")).toBe("e929278f2c3accf43d726f96fd5c9ed4c701aedddc6ced920075c9b94366cbd0");
 const start=source.indexOf('const E6="semio-outbox"'),end=source.indexOf("let O6;const ap=",start);expect(start).toBeGreaterThanOrEqual(0);expect(end).toBeGreaterThan(start);
 const legacy=new Function(source.slice(start,end)+";return R6;")(),{IDBFactory}=await recoveryIndexedDbV1(),factory=new IDBFactory();
 let injected=false;
 const {locks}=exclusiveLocks(async name=>{
  if(name!==`semio-outbox-writer:${old.writer}`||injected)return;
  injected=true;
  old.append([{id:law.late,dependencies:[],payload:{exact:law.late}}]);
  await old.settled();
 });
 const old=legacy({factory,locks}).writer(law.scope),current=durableOutbox({factory,locks}).writer(law.scope);
 try{
  old.append([{id:law.before,dependencies:[],payload:{exact:law.before}}]);await old.settled();await old.close();
  expect((await current.adopt()).map(row=>row.id)).toEqual([law.before]);
  expect(injected).toBe(true);
  expect((await current.adopt()).map(row=>row.id)).toEqual([law.late]);
 }finally{await old.close();await current.close()}
});

test("current writer rejects late registration after close",async()=>{
 const {IDBFactory}=await recoveryIndexedDbV1(),factory=new IDBFactory();
 const {locks,held}=exclusiveLocks();
 const outbox=durableOutbox({factory,locks}),writer=outbox.writer(law.scope);
 writer.append([{id:law.before,dependencies:[],payload:{exact:law.before}}]);await writer.close();
 expect(held.has(`semio-outbox-writer:${writer.writer}`)).toBe(false);
 expect(()=>writer.append([{id:law.late,dependencies:[],payload:{exact:law.late}}])).toThrow("closed draft writer");
 expect(()=>writer.remove([law.before])).toThrow("closed draft writer");
 await expect(writer.adopt()).rejects.toThrow("closed draft writer");
 expect(await outbox.count(law.scope.user)).toBe(1);
});

test("current acknowledgement cannot remove a predecessor draft or release its pin before adoption",async()=>{
 const source=await readFile("/Users/ueli/Documents/bem.semio-tech.com/🧶️bundles.2f285309ad4194da/🧵️backbone-worker-D7bFC-Eg.js","utf8");
 expect(createHash("sha256").update(source).digest("hex")).toBe("e929278f2c3accf43d726f96fd5c9ed4c701aedddc6ced920075c9b94366cbd0");
 const start=source.indexOf('const E6="semio-outbox"'),end=source.indexOf("let O6;const ap=",start);expect(start).toBeGreaterThanOrEqual(0);expect(end).toBeGreaterThan(start);
 const legacy=new Function(source.slice(start,end)+";return R6;")(),{IDBFactory}=await recoveryIndexedDbV1(),factory=new IDBFactory(),{locks}=exclusiveLocks();
 const pinned=new Set<string>(),released:string[]=[];
 const blobs={async pin(holder:string){pinned.add(holder)},async acknowledge(holder:string){released.push(holder);pinned.delete(holder);return {released:1,retained:0}}};
 const before=legacy({factory,locks,blobs}).writer(law.scope),outbox=durableOutbox({factory,locks,blobs:blobs as never}),current=outbox.writer(law.scope);
 const edit={id:law.before,dependencies:[],payload:{exact:law.before},blobs:[{hash:law.acknowledgement.blob,bytes:new Uint8Array([0])}]};
 const holder=`${law.scope.user}/${law.scope.document}/${law.before}`;
 try{
  before.append([edit]);await before.settled();
  expect([...pinned]).toEqual([holder]);
  current.remove([law.before]);await current.settled();
  expect(await outbox.count(law.scope.user)).toBe(1);
  expect([...pinned]).toEqual([holder]);expect(released).toEqual([]);

  await before.close();
  expect((await current.adopt()).map(row=>row.id)).toEqual([law.before]);
  current.remove([law.before]);await current.settled();
  expect(await outbox.count(law.scope.user)).toBe(0);
  expect([...pinned]).toEqual([]);expect(released).toEqual([holder]);
 }finally{await before.close();await current.close()}
});

test("an acknowledgement received before adoption cannot remove the subsequently adopted draft",async()=>{
 const {IDBFactory}=await recoveryIndexedDbV1(),factory=new IDBFactory(),{locks}=exclusiveLocks();
 const entered=Promise.withResolvers<void>(),resume=Promise.withResolvers<void>();
 const blob=law.acknowledgement.blob, edit=(id:string)=>({id,dependencies:[],payload:{exact:id},blobs:[{hash:blob,bytes:new Uint8Array([0])}]});
 const registered:string[]=[],removedPins:string[]=[];
 const blobs={async pin(holder:string){registered.push(holder)},async acknowledge(holder:string){removedPins.push(holder);if(holder===registered[1]){entered.resolve();await resume.promise;}return {released:1,retained:0}}};
 const outbox=durableOutbox({factory,locks,blobs:blobs as never}),prior=outbox.writer(law.scope),current=outbox.writer(law.scope);
 try{
  prior.append([edit(law.before)]);await prior.settled();current.append([edit(law.current)]);await current.settled();
  current.remove([law.current]);await entered.promise;
  current.remove([law.before]);
  await prior.close();
  expect((await current.adopt()).map(row=>row.id)).toEqual([law.before]);
  resume.resolve();await current.settled();
  expect(await outbox.count(law.scope.user)).toBe(1);
  expect(removedPins).toEqual([registered[1]]);
  current.remove([law.before]);await current.settled();
  expect(await outbox.count(law.scope.user)).toBe(0);
  expect(removedPins).toEqual([registered[1],registered[0]]);
 }finally{resume.resolve();await prior.close();await current.close()}
});

test("an acknowledgement received during insertion retires that exact pending write and its pin",async()=>{
 const {IDBFactory}=await recoveryIndexedDbV1(),factory=new IDBFactory(),{locks}=exclusiveLocks();
 const entered=Promise.withResolvers<void>(),resume=Promise.withResolvers<void>();
 const pins=new Set<string>();
 const blobs={async pin(holder:string){pins.add(holder);entered.resolve();await resume.promise},async acknowledge(holder:string){pins.delete(holder);return {released:1,retained:0}}};
 const outbox=durableOutbox({factory,locks,blobs:blobs as never}),writer=outbox.writer(law.scope);
 try{
  writer.append([{id:law.current,dependencies:[],payload:{exact:law.current},blobs:[{hash:law.acknowledgement.blob,bytes:new Uint8Array([0])}]}]);
  await entered.promise;
  writer.remove([law.current]);resume.resolve();await writer.settled();
  expect(await outbox.count(law.scope.user)).toBe(0);
  expect([...pins]).toEqual([]);
 }finally{resume.resolve();await writer.close()}
});

for(const failure of ["throws","retains"] as const) test(`owned pin cleanup retries when storage ${failure} after the row is gone`,async()=>{
 const {IDBFactory}=await recoveryIndexedDbV1(),factory=new IDBFactory(),{locks}=exclusiveLocks();
 const pins=new Set<string>(),attempts:string[]=[];
 const blobs={async pin(holder:string){pins.add(holder)},async acknowledge(holder:string){
  attempts.push(holder);
  if(attempts.length===1){
   if(failure==="throws")throw Error("blob cleanup unavailable");
   return {released:0,retained:1};
  }
  pins.delete(holder);return {released:1,retained:0};
 }};
 const outbox=durableOutbox({factory,locks,blobs:blobs as never}),writer=outbox.writer(law.scope);
 try{
  writer.append([{id:law.current,dependencies:[],payload:{exact:law.current},blobs:[{hash:law.acknowledgement.blob,bytes:new Uint8Array([0])}]}]);await writer.settled();
  writer.remove([law.current]);await writer.settled();
  expect(await outbox.count(law.scope.user)).toBe(0);
  expect(pins.size).toBe(1);
  writer.remove([law.current]);await writer.settled();
  expect(pins.size).toBe(0);
  expect(attempts[0]).toMatch(new RegExp(law.acknowledgement.pinPattern));
  expect(attempts).toEqual([attempts[0],attempts[0]]);
 }finally{await writer.close()}
});

test("releasing an older insertion leaves the newer same-ID draft attachment pinned",async()=>{
 const {IDBFactory}=await recoveryIndexedDbV1(),factory=new IDBFactory(),{locks}=exclusiveLocks();
 const beginRelease=Promise.withResolvers<string>(),finishRelease=Promise.withResolvers<void>();
 const store=browserBlobStore({factory,budget:0}),created:string[]=[];
 let gated=false;
 const blobs={...store,async pin(holder:string,inputs:Parameters<typeof store.pin>[1]){created.push(holder);await store.pin(holder,inputs)},async acknowledge(holder:string){
  if(!gated){gated=true;beginRelease.resolve(holder);await finishRelease.promise;}
  return store.acknowledge(holder);
 }};
 const outbox=durableOutbox({factory,locks,blobs}),old=outbox.writer(law.scope),current=outbox.writer(law.scope),adopter=outbox.writer(law.scope);
 const {seed,length,hash}=blobLaw.blobs.a;
 const bytes=Uint8Array.from({length},(_,index)=>(seed*31+index*7+(index>>8))%256);
 const edit={id:law.current,dependencies:[],payload:{exact:law.current},blobs:[{hash,bytes,mediaType:"application/octet-stream"}]};
 try{
  old.append([edit]);await old.settled();old.remove([edit.id]);
  const retiring=await beginRelease.promise;
  current.append([edit]);await current.settled();
  finishRelease.resolve();await old.settled();
  expect(await outbox.count(law.scope.user)).toBe(1);
  expect(created).toHaveLength(2);expect(retiring).toBe(created[0]);expect(created[1]).not.toBe(retiring);
  expect(created[1]).toMatch(new RegExp(law.acknowledgement.pinPattern));expect(await store.holders()).toEqual([created[1]]);
  expect((await store.get(hash))?.bytes).toEqual(bytes);
  await current.close();
  expect(await adopter.adopt()).toMatchObject([{id:edit.id,pinned:true,pinHolder:created[1]}]);
  adopter.remove([edit.id]);await adopter.settled();expect(await store.holders()).toEqual([]);
  expect(await store.get(hash)).toBeUndefined();
 }finally{finishRelease.resolve();await old.close();await current.close();await adopter.close()}
});

test("concurrent duplicate draft insertion releases only the losing generation pin",async()=>{
 const {IDBFactory}=await recoveryIndexedDbV1(),factory=new IDBFactory(),{locks}=exclusiveLocks();
 const both=Promise.withResolvers<void>(),ready=Promise.withResolvers<void>();
 const pins=new Set<string>(),created:string[]=[],released:string[]=[];
 const blobs={async pin(holder:string){created.push(holder);pins.add(holder);if(created.length===2)both.resolve();await ready.promise},async acknowledge(holder:string){released.push(holder);pins.delete(holder);return {released:1,retained:0}}};
 const outbox=durableOutbox({factory,locks,blobs:blobs as never}),one=outbox.writer(law.scope),two=outbox.writer(law.scope);
 const edit={id:law.current,dependencies:[],payload:{exact:law.current},blobs:[{hash:law.acknowledgement.blob,bytes:new Uint8Array([0])}]};
 try{
  one.append([edit]);two.append([edit]);await both.promise;
  ready.resolve();await Promise.all([one.settled(),two.settled()]);
  expect(await outbox.count(law.scope.user)).toBe(1);
  expect(new Set(created).size).toBe(2);expect(released).toHaveLength(1);
  expect([...pins]).toEqual(created.filter(holder=>!released.includes(holder)));
  one.remove([edit.id]);two.remove([edit.id]);await Promise.all([one.settled(),two.settled()]);
  expect(released).toHaveLength(2);expect(pins.size).toBe(0);
 }finally{ready.resolve();await one.close();await two.close()}
});
