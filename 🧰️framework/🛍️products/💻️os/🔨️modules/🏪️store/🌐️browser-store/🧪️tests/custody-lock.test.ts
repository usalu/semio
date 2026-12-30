import {expect,test} from "bun:test";
import type {BrowserStoreV1} from "../🟦️.ts";
import {withBrowserCustodyV1,requireBrowserCustodyV1} from "../🔒️custody/🟦️.ts";

const fixtureLocks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
const seed=async(store:BrowserStoreV1,id:string,bytes:Uint8Array,references:readonly string[]=[])=>withBrowserCustodyV1(fixtureLocks,id,async permit=>{const {generation}=await store.reserveCustody(id,permit);await store.createReserved(id,"Source","s.draw",undefined,generation,permit);expect((await store.write(id,bytes,null,{references,custody:{generation,permit}})).ok).toBe(true);});

test("the document custody permit exists only under the exact exclusive lock",async()=>{
 let escaped:unknown;const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
 await withBrowserCustodyV1(locks,"doc",async permit=>{escaped=permit;expect(requireBrowserCustodyV1(permit,"doc")).toBeUndefined();expect(()=>requireBrowserCustodyV1(permit,"other")).toThrow();});
 expect(()=>requireBrowserCustodyV1(escaped,"doc")).toThrow();
});
test("unavailable, busy and wrong lock cannot issue custody",async()=>{
 await expect(withBrowserCustodyV1(undefined,"doc",async()=>{})).rejects.toThrow();
 const busy={request:async(_name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run(null)} as unknown as Pick<LockManager,"request">;
 await expect(withBrowserCustodyV1(busy,"doc",async()=>{})).rejects.toThrow();
 const wrong={request:async(_name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name:"other",mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
 await expect(withBrowserCustodyV1(wrong,"doc",async()=>{})).rejects.toThrow();
});


test("durable reservations exclude collisions and retired identities cannot be reused",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts");
 const records=memoryRecordStoreV1(),a=await createBrowserStoreV1(records),b=await createBrowserStoreV1(records);
 const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
 await withBrowserCustodyV1(locks,"same",async permit=>{
  const first=await a.reserveCustody("same",permit);expect(first.state).toBe("pending");
  await expect(b.reserveCustody("same",permit)).rejects.toThrow();
  expect(await b.readCustody("same",permit)).toEqual(first);
  expect(await a.retirePendingCustody("same",first.generation,permit)).toBe(true);
  expect(await a.finishCustody("same",first.generation,permit,{released:0,retained:0})).toBe(true);
  await expect(b.reserveCustody("same",permit)).rejects.toThrow();
  expect(await a.finishCustody("same",first.generation,permit,{released:0,retained:0})).toBe(false);
  expect(await b.readCustody("same",permit)).toBeNull();
 });
 await expect(a.reserveCustody("same",{} as never)).rejects.toThrow();
});

test("reservation rolls back on transaction refusal and rejects corrupt generations",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts");
 let fail=false;const records=memoryRecordStoreV1({beforeCommit:()=>{if(fail)throw Error("quota");}}),store=await createBrowserStoreV1(records);
 const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
 await withBrowserCustodyV1(locks,"doc",async permit=>{
  fail=true;await expect(store.reserveCustody("doc",permit)).rejects.toThrow();fail=false;
  expect(await store.readCustody("doc",permit)).toBeNull();
  await records.transaction("write",async tx=>{tx.put("meta",["custody-generation","doc"],Number.MAX_SAFE_INTEGER);});
  await expect(store.reserveCustody("doc",permit)).rejects.toThrow();
  expect(await store.readCustody("doc",permit)).toBeNull();
 });
});

test("publication activates the exact pending generation atomically",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts");
 const records=memoryRecordStoreV1(),store=await createBrowserStoreV1(records);
 const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
 await withBrowserCustodyV1(locks,"doc",async permit=>{
  const pending=await store.reserveCustody("doc",permit);
  await expect(store.createReserved("doc","Drawing","s.draw",undefined,pending.generation+1,permit)).rejects.toThrow();
  expect(await store.list()).toEqual([]);expect((await store.readCustody("doc",permit))?.state).toBe("pending");
  await store.createReserved("doc","Drawing","s.draw",undefined,pending.generation,permit);
  expect((await store.readCustody("doc",permit))?.state).toBe("active");
  expect((await store.list()).map(row=>row.id)).toEqual(["doc"]);
  expect(await store.retirePendingCustody("doc",pending.generation,permit)).toBe(false);
 });
});

test("a retired generation survives restart and fences a replacement until acknowledged",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts");
 const records=memoryRecordStoreV1(),store=await createBrowserStoreV1(records);
 const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
 let generation=0;
 await withBrowserCustodyV1(locks,"doc",async permit=>{generation=(await store.reserveCustody("doc",permit)).generation;expect(await store.retirePendingCustody("doc",generation,permit)).toBe(true);});
 const reopened=await createBrowserStoreV1(records);
 await withBrowserCustodyV1(locks,"doc",async permit=>{
  expect(await reopened.readRetiringCustody("doc",permit)).toEqual({id:"doc",generation,state:"retiring"});
  await expect(reopened.reserveCustody("doc",permit)).rejects.toThrow();
  expect(await reopened.finishCustody("doc",generation,permit,{released:0,retained:0})).toBe(true);
  await expect(reopened.reserveCustody("doc",permit)).rejects.toThrow();
 });
});

test("holder names separate document identities and generations",async()=>{
 const {browserCustodyHolderV1}=await import("../🔒️custody/🟦️.ts");
 expect(browserCustodyHolderV1("a:1",2)).not.toBe(browserCustodyHolderV1("a",1));
 expect(browserCustodyHolderV1("doc",1)).not.toBe(browserCustodyHolderV1("doc",2));
 expect(()=>browserCustodyHolderV1("doc",0)).toThrow();expect(()=>browserCustodyHolderV1("",1)).toThrow();
});

test("corrupt retirement cannot be cleared while a document remains",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts");const records=memoryRecordStoreV1(),store=await createBrowserStoreV1(records);
 const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
 await withBrowserCustodyV1(locks,"doc",async permit=>{
  const {generation}=await store.reserveCustody("doc",permit);await store.retirePendingCustody("doc",generation,permit);
  await records.transaction("write",async tx=>{tx.put("catalogue",["doc"],{id:"doc"});});
  expect(await store.finishCustody("doc",generation,permit,{released:0,retained:0})).toBe(false);
  await expect(store.readRetiringCustody("doc",permit)).rejects.toThrow();
 });
});

test("proven copy publication activates only the reserved target",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts");const store=await createBrowserStoreV1(memoryRecordStoreV1()),bytes=new Uint8Array([5,4,3]);
 await seed(store,"source",bytes);expect(await store.prove("source",bytes)).toBe(true);
 const selected={kind:"proven" as const,...(await store.proven("source"))!};
 const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
 await withBrowserCustodyV1(locks,"copy",async permit=>{
  const {generation}=await store.reserveCustody("copy",permit);
  await expect(store.copyVersion("source","copy","Copy",selected,[],{generation:generation+1,permit})).rejects.toThrow();
  expect((await store.readCustody("copy",permit))?.state).toBe("pending");
  await store.copyVersion("source","copy","Copy",selected,[],{generation,permit});
  expect((await store.readCustody("copy",permit))?.state).toBe("active");expect((await store.read("copy"))?.bytes).toEqual(bytes);
 });
});

test("ordinary unowned entry points cannot claim a pending target",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts");const store=await createBrowserStoreV1(memoryRecordStoreV1()),bytes=new Uint8Array([9]);
 await seed(store,"source",bytes);expect(await store.prove("source",bytes)).toBe(true);
 const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
 await withBrowserCustodyV1(locks,"target",async permit=>{
  await store.reserveCustody("target",permit);
  expect("create" in store).toBe(false);
  await expect((store.copyVersion as Function)("source","target","Target",bytes,[])).rejects.toThrow();
  await expect((store.duplicate as Function)("source","target","Target")).rejects.toThrow();
  expect((await (store.write as Function)("target",bytes,null)).ok).toBe(false);
  expect((await store.readCustody("target",permit))?.state).toBe("pending");
 });
});

test("reacquired custody retires only an abandoned holder and retries a failed acknowledgement",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts");const {recoverBrowserCustodyV1}=await import("../🔒️custody/🧹️recovery/🟦️.ts");
 const store=await createBrowserStoreV1(memoryRecordStoreV1());const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
 let generation=0;await withBrowserCustodyV1(locks,"doc",async permit=>{generation=(await store.reserveCustody("doc",permit)).generation;});
 let failed=true;const retired:string[]=[];const blobs={acknowledge:async(holder:string)=>{if(failed)throw Error("offline");retired.push(holder);return {released:1,retained:0};}};
 await withBrowserCustodyV1(locks,"doc",async permit=>{await expect(recoverBrowserCustodyV1(store,blobs,"doc",permit)).rejects.toThrow();expect((await store.readRetiringCustody("doc",permit))?.generation).toBe(generation);});
 failed=false;await withBrowserCustodyV1(locks,"doc",async permit=>{await recoverBrowserCustodyV1(store,blobs,"doc",permit);expect(await store.readRetiringCustody("doc",permit)).toBeNull();});
 const {browserCustodyHolderV1}=await import("../🔒️custody/🟦️.ts");expect(retired).toEqual([browserCustodyHolderV1("doc",generation)]);
 await withBrowserCustodyV1(locks,"doc",async permit=>{await expect(store.reserveCustody("doc",permit)).rejects.toThrow();expect(await store.readCustody("doc",permit)).toBeNull();});
 await withBrowserCustodyV1(locks,"fresh",async permit=>{const active=await store.reserveCustody("fresh",permit);await store.createReserved("fresh","D","s.draw",undefined,active.generation,permit);await recoverBrowserCustodyV1(store,blobs,"fresh",permit);expect((await store.readCustody("fresh",permit))?.state).toBe("active");});
 expect(retired).toHaveLength(1);
});

test("archive writes to a reserved document require its live active generation",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts");const store=await createBrowserStoreV1(memoryRecordStoreV1()),bytes=new Uint8Array([2]);
 const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
 let escaped:unknown,generation=0;
 await withBrowserCustodyV1(locks,"doc",async permit=>{
  generation=(await store.reserveCustody("doc",permit)).generation;await store.createReserved("doc","D","s.draw",undefined,generation,permit);
  expect((await (store.write as Function)("doc",bytes,null)).ok).toBe(false);
  expect((await store.write("doc",bytes,null,{custody:{generation:generation+1,permit}})).ok).toBe(false);
  expect((await store.write("doc",bytes,null,{custody:{generation,permit}})).ok).toBe(true);escaped=permit;
 });
 expect((await store.write("doc",new Uint8Array([3]),1,{custody:{generation,permit:escaped as never}})).ok).toBe(false);
 expect((await store.read("doc"))?.bytes).toEqual(bytes);
});

test("purge retires only an active deleted generation and fences stale archive writes",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts");const store=await createBrowserStoreV1(memoryRecordStoreV1()),bytes=new Uint8Array([7]);
 const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
 await withBrowserCustodyV1(locks,"doc",async permit=>{
  const {generation}=await store.reserveCustody("doc",permit);await store.createReserved("doc","D","s.draw",undefined,generation,permit);
  expect((await store.write("doc",bytes,null,{custody:{generation,permit}})).ok).toBe(true);
  await expect(store.purgeReserved("doc",{generation,permit})).rejects.toThrow();
  expect("purge" in store).toBe(false);await store.remove("doc");
  await store.purgeReserved("doc",{generation,permit});
  expect(await store.readRetiringCustody("doc",permit)).toEqual({id:"doc",generation,state:"retiring"});
  expect((await store.write("doc",bytes,null,{custody:{generation,permit}})).ok).toBe(false);
  expect((await (store.write as Function)("doc",bytes,null)).ok).toBe(false);
 });
});

test("duplicate publishes only its held source reference roster",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts");const store=await createBrowserStoreV1(memoryRecordStoreV1()),bytes=new Uint8Array([8]);
 await seed(store,"source",bytes,["a","b"]);
 const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
 await withBrowserCustodyV1(locks,"copy",async permit=>{
  const {generation}=await store.reserveCustody("copy",permit);
  await expect(store.duplicate("source","copy","Copy",{generation,permit,references:["a"]})).rejects.toThrow();
  expect((await store.readCustody("copy",permit))?.state).toBe("pending");
  await store.duplicate("source","copy","Copy",{generation,permit,references:["a","b"]});
  expect((await store.readCustody("copy",permit))?.state).toBe("active");expect(await store.references("copy")).toEqual(["a","b"]);
 });
});

test("opening a file publishes archive, roster and active generation together",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts");const store=await createBrowserStoreV1(memoryRecordStoreV1()),bytes=new Uint8Array([5,2]);
 const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
 await withBrowserCustodyV1(locks,"doc",async permit=>{
  const {generation}=await store.reserveCustody("doc",permit);
  await expect(store.openReserved("doc","D","s.draw",bytes,["blob"],{generation:generation+1,permit})).rejects.toThrow();
  expect(await store.read("doc")).toBeNull();expect(await store.list()).toEqual([]);
  await store.openReserved("doc","D","s.draw",bytes,["blob"],{generation,permit});
  expect((await store.read("doc"))?.bytes).toEqual(bytes);expect(await store.references("doc")).toEqual(["blob"]);expect((await store.readCustody("doc",permit))?.state).toBe("active");
 });
});

test("active scope carries exact holder and expires after pin and write",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts");const {withActiveBrowserCustodyV1}=await import("../🔒️custody/🧱️active/🟦️.ts");const store=await createBrowserStoreV1(memoryRecordStoreV1());
 const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
 await expect(withActiveBrowserCustodyV1(store,locks,"doc",async()=>{})).rejects.toThrow();
 await withBrowserCustodyV1(locks,"doc",async permit=>{const current=await store.reserveCustody("doc",permit);await store.createReserved("doc","D","s.draw",undefined,current.generation,permit);});
 let escaped:unknown;await withActiveBrowserCustodyV1(store,locks,"doc",async scope=>{escaped=scope.custody;expect(scope.holder).toBe((await import("../🔒️custody/🟦️.ts")).browserCustodyHolderV1("doc",scope.custody.generation));expect((await store.write("doc",new Uint8Array([4]),null,{custody:scope.custody})).ok).toBe(true);});
 expect((await store.write("doc",new Uint8Array([5]),1,{custody:escaped as never})).ok).toBe(false);
});

test("custody neutral vectors obey the shared schema",async()=>{
 const Ajv=(await import("ajv")).default,schema=(await import("../🧬️schema/🔣️.json")).default,vectors=(await import("./custody-vectors.json")).default;
 const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Custody"});
 for(const row of vectors)expect(validate(row.value)).toBe(row.valid);
});

test("writer epoch is bound to the exact active generation before any pin",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts");const store=await createBrowserStoreV1(memoryRecordStoreV1());
 const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
 await withBrowserCustodyV1(locks,"doc",async permit=>{const current=await store.reserveCustody("doc",permit);await store.createReserved("doc","D","s.draw",undefined,current.generation,permit);});
 const oldEpoch=await store.claim("doc");
 await withBrowserCustodyV1(locks,"doc",async permit=>{expect((await store.authorizeWriterCustody("doc",oldEpoch,permit)).state).toBe("active");});
 const newEpoch=await store.claim("doc");
 await withBrowserCustodyV1(locks,"doc",async permit=>{
  await expect(store.authorizeWriterCustody("doc",oldEpoch,permit)).rejects.toThrow();
  const active=await store.authorizeWriterCustody("doc",newEpoch,permit);await store.remove("doc");await store.purgeReserved("doc",{generation:active.generation,permit});
  await store.finishCustody("doc",active.generation,permit,{released:0,retained:0});await expect(store.reserveCustody("doc",permit)).rejects.toThrow();
  await expect(store.authorizeWriterCustody("doc",newEpoch,permit)).rejects.toThrow();
 });
});

test("writer epoch cannot overflow or reuse an issued authority",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts");const records=memoryRecordStoreV1(),store=await createBrowserStoreV1(records);
 await records.transaction("write",async tx=>{tx.put("meta",["epoch-sequence"],Number.MAX_SAFE_INTEGER);});
 await expect(store.claim("doc")).rejects.toThrow();
 expect(await records.transaction("read",tx=>tx.get("meta",["epoch","doc"]))).toBeUndefined();
});

test("raw Store entry points cannot create a document without custody",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts");const store=await createBrowserStoreV1(memoryRecordStoreV1());
 expect("create" in store).toBe(false);
 expect((await (store.write as Function)("implicit",new Uint8Array([3]),null)).ok).toBe(false);
 expect(await store.list()).toEqual([]);
});

test("non-string document identities cannot issue a custody permit or holder",async()=>{
 const {browserCustodyHolderV1}=await import("../🔒️custody/🟦️.ts");
 await expect((withBrowserCustodyV1 as Function)(fixtureLocks,42,async()=>{})).rejects.toThrow();
 expect(()=> (browserCustodyHolderV1 as Function)(42,1)).toThrow();
});

test("journal scanning is bounded and advances by exact key",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts"),vector=(await import("./custody-page.json")).default;const store=await createBrowserStoreV1(memoryRecordStoreV1());
 const {Database}=await import("bun:sqlite"),oracle=new Database(":memory:");oracle.run("CREATE TABLE ids (id TEXT PRIMARY KEY)");for(const id of vector.ids)oracle.run("INSERT INTO ids VALUES (?)",[id]);
 try{for(const id of vector.ids)await withBrowserCustodyV1(fixtureLocks,id,permit=>store.reserveCustody(id,permit));let cursor:readonly (string|number)[]|undefined;const pages:string[][]=[];
  for(;;){const page=await store.custodyRecoveryPage(cursor,vector.size);pages.push(page.items.map(row=>row.id));if(!page.next)break;cursor=page.next;}
  expect(pages).toEqual(vector.pages);expect(pages.flat()).toEqual((oracle.query("SELECT id FROM ids ORDER BY id").all() as {id:string}[]).map(row=>row.id));
  await expect(store.custodyRecoveryPage(undefined,0)).rejects.toThrow();
 }finally{oracle.close();}
});

test("recovery pass skips live locks, never collects active entries, and tears down its timer",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts"),{runBrowserCustodyRecoveryPassV1,startBrowserCustodyRecoveryV1}=await import("../🔒️custody/🔄️sweep/🟦️.ts");const store=await createBrowserStoreV1(memoryRecordStoreV1());
 for(const id of ["abandoned","active","busy"])await withBrowserCustodyV1(fixtureLocks,id,async permit=>{const current=await store.reserveCustody(id,permit);if(id==="active")await store.createReserved(id,"D","s.draw",undefined,current.generation,permit);});
 const locks={request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run(name.endsWith(":busy")?null:{name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">;
 const retired:string[]=[],blobs={acknowledge:async(holder:string)=>{retired.push(holder);return {released:1,retained:0};}};const controller=new AbortController();
 const result=await runBrowserCustodyRecoveryPassV1(store,blobs,locks,controller.signal,async()=>{});expect(result).toEqual({scanned:3,recovered:1,blocked:1});
 expect(retired).toEqual([(await import("../🔒️custody/🟦️.ts")).browserCustodyHolderV1("abandoned",1)]);
 await withBrowserCustodyV1(fixtureLocks,"active",async permit=>expect((await store.readCustody("active",permit))?.state).toBe("active"));
 let waiting=false,cancelled=false;const owner=startBrowserCustodyRecoveryV1(store,blobs,locks,{wait:async(_ms,signal)=>{waiting=true;await new Promise<void>(resolve=>signal.addEventListener("abort",()=>{cancelled=true;resolve();},{once:true}));}});
 while(!waiting)await new Promise(resolve=>setTimeout(resolve,0));owner.stop();await owner.done;expect(cancelled).toBe(true);expect(retired).toHaveLength(1);
});

test("recovery lifecycle pauses on page hide, resumes on show and detaches on close",async()=>{
 const {bindBrowserCustodyRecoveryV1}=await import("../🔒️custody/🔄️sweep/🟦️.ts");const events=new EventTarget();let started=0,stopped=0;
 const close=bindBrowserCustodyRecoveryV1(()=>{started++;return {stop:()=>{stopped++;},done:Promise.resolve()};},events);expect([started,stopped]).toEqual([1,0]);
 events.dispatchEvent(new Event("pagehide"));expect([started,stopped]).toEqual([1,1]);events.dispatchEvent(new Event("pageshow"));expect([started,stopped]).toEqual([2,1]);
 close();expect([started,stopped]).toEqual([2,2]);events.dispatchEvent(new Event("pageshow"));expect([started,stopped]).toEqual([2,2]);
});

test("Store retirement tears down registered recovery exactly once",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts");const records=memoryRecordStoreV1(),store=await createBrowserStoreV1(records);let stops=0;
 store.onRetired(()=>stops++);records.outdate();store.close();expect(stops).toBe(1);store.onRetired(()=>stops++);expect(stops).toBe(2);
});

test("healthy journals yield per page rather than per document",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts"),{runBrowserCustodyRecoveryPassV1}=await import("../🔒️custody/🔄️sweep/🟦️.ts");const records=memoryRecordStoreV1(),store=await createBrowserStoreV1(records);
 await records.transaction("write",async tx=>{for(let n=0;n<130;n++){const id=String(n).padStart(3,"0");tx.put("meta",["custody-journal",id,1],{id,generation:1,state:"active"});}});
 let yields=0,acks=0;const result=await runBrowserCustodyRecoveryPassV1(store,{acknowledge:async()=>{acks++;return {released:1,retained:0};}},fixtureLocks,new AbortController().signal,async()=>{yields++;});
 expect(result).toEqual({scanned:130,recovered:0,blocked:0});expect(yields).toBe(2);expect(acks).toBe(0);
});

test("retiring the Store during a recovery read prevents acknowledgement and further scans",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts"),{startBrowserCustodyRecoveryV1}=await import("../🔒️custody/🔄️sweep/🟦️.ts");const store=await createBrowserStoreV1(memoryRecordStoreV1());
 await withBrowserCustodyV1(fixtureLocks,"orphan",async permit=>{await store.reserveCustody("orphan",permit);});
 let release!:()=>void,entered!:()=>void;const pause=new Promise<void>(resolve=>{release=resolve;}),seen=new Promise<void>(resolve=>{entered=resolve;});let reads=0,pages=0,acks=0;
 const slowed={...store,custodyRecoveryPage:async(...args:Parameters<typeof store.custodyRecoveryPage>)=>{pages++;return store.custodyRecoveryPage(...args);},readRetiringCustody:async(...args:Parameters<typeof store.readRetiringCustody>)=>{const row=await store.readRetiringCustody(...args);if(++reads===2){entered();await pause;}return row;}};
 const owner=startBrowserCustodyRecoveryV1(slowed,{acknowledge:async()=>{acks++;return {released:1,retained:0};}},fixtureLocks);store.onRetired(owner.stop);
 await seen;store.close();release();await owner.done;expect(acks).toBe(0);expect(pages).toBe(1);
});

test("retired Store rejects new recovery scans",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts");const store=await createBrowserStoreV1(memoryRecordStoreV1());store.close();
 await expect(store.custodyRecoveryPage(undefined,2)).rejects.toThrow();
});

test("release receipts distinguish retained holders from shared bytes",async()=>{
 const {requireCompleteBrowserAcknowledgementV1}=await import("../🔒️custody/🟦️.ts"),rows=(await import("./custody-release.json")).default,schema=(await import("../🧬️schema/🔣️.json")).default,Ajv=(await import("ajv")).default;
 const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/CustodyAcknowledgement"}),{Database}=await import("bun:sqlite"),db=new Database(":memory:");
 try{for(const row of rows){expect(validate(row.receipt)).toBe(true);const oracle=db.query("SELECT ? = 0 AS complete").get(row.receipt.retained) as {complete:number};expect(Boolean(oracle.complete)).toBe(row.complete);if(row.complete)expect(()=>requireCompleteBrowserAcknowledgementV1(row.receipt)).not.toThrow();else expect(()=>requireCompleteBrowserAcknowledgementV1(row.receipt)).toThrow();}
  for(const bad of [undefined,{}, {released:0,retained:-1},{released:0,retained:0,extra:true}])expect(()=>requireCompleteBrowserAcknowledgementV1(bad)).toThrow();
 }finally{db.close();}
});

test("cancelled file admission does not publish an active generation",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts");const store=await createBrowserStoreV1(memoryRecordStoreV1()),controller=new AbortController();controller.abort();
 await withBrowserCustodyV1(fixtureLocks,"doc",async permit=>{const {generation}=await store.reserveCustody("doc",permit);await expect(store.openReserved("doc","D","s.draw",new Uint8Array([1]),[],{generation,permit},controller.signal)).rejects.toThrow();expect((await store.readCustody("doc",permit))?.state).toBe("pending");expect(await store.read("doc")).toBeNull();});
});

test("file admission preserves the exact cancellation reason without masking storage failure",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../🟦️.ts");
 for(const mode of ["abort","quota"] as const){const raw=memoryRecordStoreV1(),controller=new AbortController();let armed=false;
  const records={...raw,transaction:<T>(kind:"read"|"write",body:Parameters<typeof raw.transaction<T>>[1])=>raw.transaction(kind,tx=>body({...tx,get:async(set,key)=>{const value=await tx.get(set,key);if(armed&&set==="catalogue"&&key[0]==="doc"){armed=false;controller.abort();if(mode==="quota")throw new DOMException("full","QuotaExceededError");}return value;}}))};
  const store=await createBrowserStoreV1(records);await withBrowserCustodyV1(fixtureLocks,"doc",async permit=>{const {generation}=await store.reserveCustody("doc",permit);armed=true;
   const task=store.openReserved("doc","D","s.draw",new Uint8Array([1]),[],{generation,permit},controller.signal);
   if(mode==="abort"){const error=await task.catch(error=>error);expect(error).toBe(controller.signal.reason);}else await expect(task).rejects.toMatchObject({reason:"quota"});
   expect((await store.readCustody("doc",permit))?.state).toBe("pending");expect(await store.read("doc")).toBeNull();
  });
 }
});

test("lock-manager denial is typed unavailable, but busy and callback errors remain distinct",async()=>{
 const {BrowserCustodyUnavailableV1}=await import("../🔒️custody/🟦️.ts"),denied=new DOMException("denied","SecurityError");
 const refusal={request:async()=>{throw denied;}} as unknown as Pick<LockManager,"request">;
 await expect(withBrowserCustodyV1(refusal,"doc",async()=>{})).rejects.toBeInstanceOf(BrowserCustodyUnavailableV1);
 const busy={request:async(_name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run(null)} as unknown as Pick<LockManager,"request">;
 const busyError=await withBrowserCustodyV1(busy,"doc",async()=>{}).catch(error=>error);expect(busyError).not.toBeInstanceOf(BrowserCustodyUnavailableV1);
 const callbackError=await withBrowserCustodyV1(fixtureLocks,"doc",async()=>{throw denied;}).catch(error=>error);expect(callbackError).toBe(denied);
});
