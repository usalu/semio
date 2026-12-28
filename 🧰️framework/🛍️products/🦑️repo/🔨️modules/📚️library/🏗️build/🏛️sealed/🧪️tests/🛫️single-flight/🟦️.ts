import{afterAll,expect,test}from"bun:test";
import{mkdirSync,rmSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{resolveSealedImplementationV1,withPromotionLockV1}from"../../📤️promotion/🟦️.ts";
import{sealedEntryOfV1}from"../../🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}from"../🧫️fixtures/🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const fresh=()=>{const root=makeFixtureWorkspaceV1("A");roots.push(root);return root;};

const holdLock=(lock:string,milliseconds:number)=>Bun.spawn([process.execPath,"-e",`const {Database}=require("bun:sqlite");const d=new Database(${JSON.stringify(lock)});d.exec("BEGIN EXCLUSIVE");console.log("held");setTimeout(()=>{},${milliseconds});`],{stdout:"pipe"});

test("a follower never joins a promotion in flight: it waits for the lock to its short bound, says why in both languages and then runs the newest sound snapshot as drifted-served, never as served",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),options={policy:{...testPolicyV1,lock:{...testPolicyV1.lock,followerMaximumMilliseconds:400,currentMaximumMilliseconds:400,leaderMaximumMilliseconds:400}},capture:fixtureCaptureV1(root),loader:fixtureLoaderV1};
 await resolveSealedImplementationV1(root,entry,options);
 setFixtureTreeV1(root,"B");
 const lines:string[]=[],holder=holdLock(entry.lock,20000);
 try{
  await holder.stdout.getReader().read();
  const began=Date.now(),waited=await resolveSealedImplementationV1(root,entry,{...options,environment:{SEMIO_LANGUAGE:undefined,LC_ALL:undefined,LANG:undefined},write:text=>{lines.push(text);}});
  expect(Date.now()-began).toBeGreaterThanOrEqual(300);
  expect(waited.status).toBe("drifted-served");
  const text=lines.join("");
  expect(text).toContain("promotion-in-flight");
  expect(text).toContain("Wartet auf die Beförderung");
  expect(text).not.toContain("does not wait");
 }finally{holder.kill();}
});

test("without a promoted snapshot a follower waits and names the typed reason and its bound",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),lines:string[]=[];mkdirSync(entry.directory,{recursive:true});
 const holder=Bun.spawn([process.execPath,"-e",`const {Database}=require("bun:sqlite");const d=new Database(${JSON.stringify(entry.lock)});d.exec("BEGIN EXCLUSIVE");console.log("held");setTimeout(()=>{},20000);`],{stdout:"pipe"});
 try{
  await holder.stdout.getReader().read();
  let ticks=0;
  const outcome=await withPromotionLockV1(entry,{policy:testPolicyV1,signal:new AbortController().signal,sleep:async()=>{ticks++;},now:()=>ticks*1000+(ticks>3?testPolicyV1.lock.leaderMaximumMilliseconds:0),step:()=>{},served:()=>false,waiting:(pid,seconds)=>{lines.push(`${pid}:${seconds}`);},demanding:false},async()=>"never");
  expect(outcome).toBeUndefined();
  expect(lines.length).toBeGreaterThan(0);
 }finally{holder.kill();}
});


test("a command awaits the promotion in flight, then promotes the live tree itself instead of running the older snapshot",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),options={policy:testPolicyV1,capture:fixtureCaptureV1(root),loader:fixtureLoaderV1},first=await resolveSealedImplementationV1(root,entry,options);
 setFixtureTreeV1(root,"B");
 const lines:string[]=[],holder=holdLock(entry.lock,700);
 try{
  await holder.stdout.getReader().read();
  const began=Date.now(),current=await resolveSealedImplementationV1(root,entry,{...options,environment:{SEMIO_LANGUAGE:undefined,LC_ALL:undefined,LANG:undefined},write:text=>{lines.push(text);}});
  expect(Date.now()-began).toBeGreaterThanOrEqual(500);
  expect(current.status).toBe("promoted");
  expect(current.pointer.digest).not.toBe(first.pointer.digest);
  const text=lines.join("");
  expect(text).toContain("promotion-in-flight");
  expect(text).not.toContain("does not wait");
 }finally{holder.kill();}
});

test("a command that needs the current tree never takes a snapshot that is not fresh against the live tree as served, and a cancelled wait ends it",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),options={policy:{...testPolicyV1,lock:{...testPolicyV1.lock,followerMaximumMilliseconds:300,currentMaximumMilliseconds:300,leaderMaximumMilliseconds:300}},capture:fixtureCaptureV1(root),loader:fixtureLoaderV1};
 await resolveSealedImplementationV1(root,entry,options);
 setFixtureTreeV1(root,"B");
 const holder=holdLock(entry.lock,5000);
 try{
  await holder.stdout.getReader().read();
  const timedOut=await resolveSealedImplementationV1(root,entry,{...options,current:true});
  expect(timedOut.status,"the lock was never obtained: a command that needs the current tree gets the older snapshot as busy, never as served").toBe("busy");
  const stop=new AbortController();setTimeout(()=>stop.abort(),150);
  await expect(resolveSealedImplementationV1(root,entry,{...options,current:true,policy:testPolicyV1,signal:stop.signal})).rejects.toBeDefined();
 }finally{holder.kill();}
});


test("capacity growth releases the partition lock and adopts a peer publication",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),expected=await Bun.file(new URL("./capacity-order.json",import.meta.url)).json();
 let firstCaptures=0,peerCaptures=0,capacityCalls=0;
 const first=await resolveSealedImplementationV1(root,entry,{policy:testPolicyV1,capture:fixtureCaptureV1(root,fixtureEntryV1,()=>{firstCaptures++;}),loader:fixtureLoaderV1,due:async()=>{
  capacityCalls++;
  const {Database}=await import("bun:sqlite"),oracle=new Database(entry.lock);
  try{oracle.exec("PRAGMA busy_timeout=0");oracle.exec("BEGIN EXCLUSIVE");oracle.exec("ROLLBACK");}finally{oracle.close();}
  const peer=await resolveSealedImplementationV1(root,entry,{policy:testPolicyV1,capture:fixtureCaptureV1(root,fixtureEntryV1,()=>{peerCaptures++;}),loader:fixtureLoaderV1});
  expect(peer.status).toBe(expected.peer);
 }});
 expect({status:first.status,firstCaptures,peerCaptures,capacityCalls}).toEqual(expected.result);
});


test("reacquisition retains the command's original lock deadline",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),{Database}=await import("bun:sqlite");
 const policy={...testPolicyV1,lock:{...testPolicyV1.lock,busyTimeoutMilliseconds:0,followerMaximumMilliseconds:100,currentMaximumMilliseconds:100}};
 let time=0,captures=0,held:InstanceType<typeof Database>|undefined;
 try{await expect(resolveSealedImplementationV1(root,entry,{policy,now:()=>time,capture:fixtureCaptureV1(root,fixtureEntryV1,()=>{captures++;}),loader:fixtureLoaderV1,due:async()=>{held=new Database(entry.lock);held.exec("BEGIN EXCLUSIVE");time=101;}})).rejects.toMatchObject({reason:"promotion-in-flight"});expect(captures).toBe(0);}finally{held?.exec("ROLLBACK");held?.close();}
});

test("an abort during growth never captures or publishes",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),controller=new AbortController();let captures=0;
 await expect(resolveSealedImplementationV1(root,entry,{policy:testPolicyV1,signal:controller.signal,capture:fixtureCaptureV1(root,fixtureEntryV1,()=>{captures++;}),loader:fixtureLoaderV1,due:async()=>{controller.abort();}})).rejects.toThrow();
 expect(captures).toBe(0);
});


test("an exact-source request recaptures if the peer's publication goes stale during growth",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1);let captures=0;
 const answer=await resolveSealedImplementationV1(root,entry,{policy:testPolicyV1,current:true,capture:fixtureCaptureV1(root,fixtureEntryV1,()=>{captures++;}),loader:fixtureLoaderV1,due:async()=>{
  await resolveSealedImplementationV1(root,entry,{policy:testPolicyV1,capture:fixtureCaptureV1(root),loader:fixtureLoaderV1});
  setFixtureTreeV1(root,"B");
 }});
 expect(answer.status).toBe("promoted");expect(captures).toBe(1);
});


test("missing-import settlement releases the lock and rechecks the peer publication",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),expected=await Bun.file(new URL("./missing-import-order.json",import.meta.url)).json();
 const error=Object.assign(new Error("ENOENT"),{code:"ENOENT",lineage:{request:"tool/late.ts",origin:{importer:"tool/index.ts"}}});let captures=0,waits=0;
 const result=await resolveSealedImplementationV1(root,entry,{policy:testPolicyV1,loader:fixtureLoaderV1,capture:async()=>{captures++;throw error;},sleep:async()=>{
  waits++;const {Database}=await import("bun:sqlite"),db=new Database(entry.lock);try{db.exec("PRAGMA busy_timeout=0");db.exec("BEGIN EXCLUSIVE");db.exec("ROLLBACK");}finally{db.close();}
  await resolveSealedImplementationV1(root,entry,{policy:testPolicyV1,capture:fixtureCaptureV1(root),loader:fixtureLoaderV1});writeFileSync(join(root,"tool/late.ts"),"export {};\n");
 }});
 expect({status:result.status,captures,waits}).toEqual(expected.peer);
});

test("missing-import settlement keeps one bounded attempt budget and its funded grant",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),expected=await Bun.file(new URL("./missing-import-order.json",import.meta.url)).json();
 const error=Object.assign(new Error("ENOENT"),{code:"ENOENT",lineage:{request:"tool/never.ts",origin:{importer:"tool/index.ts"}}});let captures=0,waits=0,growth=0;
 const due=Object.assign(async()=>{growth++;},{idle:async()=>{throw Error("shared reservation released");}});
 await expect(resolveSealedImplementationV1(root,entry,{policy:{...testPolicyV1,captureRounds:4},loader:fixtureLoaderV1,due,capture:async()=>{captures++;throw error;},sleep:async()=>{waits++;}})).rejects.toMatchObject({code:"SEMIO_IMPLEMENTATION_NONE"});
 expect({captures,waits,growth}).toEqual(expected.missing);
});


test("repeated transient failures cannot restart the capture budget",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1);let captures=0,waits=0;
 const error=Object.assign(new Error("ENOENT"),{code:"ENOENT",lineage:{request:"tool/late.ts",origin:{importer:"tool/index.ts"}}});writeFileSync(join(root,"tool/late.ts"),"export {};\n");
 await expect(resolveSealedImplementationV1(root,entry,{policy:{...testPolicyV1,captureRounds:4},loader:fixtureLoaderV1,capture:async()=>{captures++;throw error;},sleep:async()=>{waits++;}})).rejects.toMatchObject({code:"SEMIO_IMPLEMENTATION_NONE"});
 expect({captures,waits}).toEqual({captures:4,waits:3});
});

test("cancellation while waiting for an import never retries or publishes",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),controller=new AbortController();let captures=0;
 const error=Object.assign(new Error("ENOENT"),{code:"ENOENT",lineage:{request:"tool/late.ts",origin:{importer:"tool/index.ts"}}});
 await expect(resolveSealedImplementationV1(root,entry,{policy:testPolicyV1,signal:controller.signal,loader:fixtureLoaderV1,capture:async()=>{captures++;throw error;},sleep:async()=>{controller.abort();}})).rejects.toThrow();
 expect(captures).toBe(1);
});


test("exact-source settlement rejects a peer snapshot that became stale",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),capture=fixtureCaptureV1(root);let captures=0;
 const error=Object.assign(new Error("ENOENT"),{code:"ENOENT",lineage:{request:"tool/late.ts",origin:{importer:"tool/index.ts"}}});
 const answer=await resolveSealedImplementationV1(root,entry,{policy:testPolicyV1,current:true,loader:fixtureLoaderV1,capture:async(...args)=>{captures++;if(captures===1)throw error;return capture(...args);},sleep:async()=>{
  await resolveSealedImplementationV1(root,entry,{policy:testPolicyV1,capture:fixtureCaptureV1(root),loader:fixtureLoaderV1});setFixtureTreeV1(root,"B");writeFileSync(join(root,"tool/late.ts"),"export {};\n");
 }});
 expect(answer.status).toBe("promoted");expect(captures).toBe(2);
});


test("missing-import reacquisition uses the original lock deadline",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),{Database}=await import("bun:sqlite");let time=0,captures=0,held:InstanceType<typeof Database>|undefined;
 const error=Object.assign(new Error("ENOENT"),{code:"ENOENT",lineage:{request:"tool/late.ts",origin:{importer:"tool/index.ts"}}});
 const policy={...testPolicyV1,lock:{...testPolicyV1.lock,busyTimeoutMilliseconds:0,followerMaximumMilliseconds:100,currentMaximumMilliseconds:100}};
 try{await expect(resolveSealedImplementationV1(root,entry,{policy,now:()=>time,loader:fixtureLoaderV1,capture:async()=>{captures++;throw error;},sleep:async()=>{held=new Database(entry.lock);held.exec("BEGIN EXCLUSIVE");writeFileSync(join(root,"tool/late.ts"),"export {};\n");time=101;}})).rejects.toMatchObject({reason:"promotion-in-flight"});expect(captures).toBe(1);}finally{held?.exec("ROLLBACK");held?.close();}
});
