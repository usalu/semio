import{afterAll,expect,test}from"bun:test";
import{mkdirSync,rmSync}from"node:fs";
import{claimBackgroundPromotionV1,nameBackgroundPromotionV1,promotionLeaderLivesV1,resolveSealedImplementationV1,withPromotionLockV1}from"../../📤️promotion/🟦️.ts";
import{sealedEntryOfV1,sealedPolicyV1}from"../../🟦️.ts";
import policy from"../../🔣️.json"with{type:"json"};
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}from"../🧫️fixtures/🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const fresh=()=>{const root=makeFixtureWorkspaceV1("A");roots.push(root);return root;};

test("the first claim starts the background promotion, every later one joins the live claimant until it ends or ages out",()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1);
 expect(claimBackgroundPromotionV1(entry,1000,sealedPolicyV1)).toBeUndefined();
 expect(claimBackgroundPromotionV1(entry,1001,sealedPolicyV1)).toBe(process.pid);
 nameBackgroundPromotionV1(entry,process.pid,1002);
 expect(claimBackgroundPromotionV1(entry,1003,sealedPolicyV1)).toBe(process.pid);
 expect(claimBackgroundPromotionV1(entry,1003+policy.lock.leaderMaximumMilliseconds,sealedPolicyV1)).toBeUndefined();
 nameBackgroundPromotionV1(entry,2147483646,5);
 expect(claimBackgroundPromotionV1(entry,6,sealedPolicyV1)).toBeUndefined();
 expect(promotionLeaderLivesV1(entry,6,sealedPolicyV1)).toBe(false);
});

test("a follower of a live promotion does not wait when a promoted snapshot younger than the aged bound exists: it runs it and says why, in both languages",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),options={policy:testPolicyV1,capture:fixtureCaptureV1(root),loader:fixtureLoaderV1};
 await resolveSealedImplementationV1(root,entry,options);
 setFixtureTreeV1(root,"B");
 const lines:string[]=[],holder=Bun.spawn([process.execPath,"-e",`const {Database}=require("bun:sqlite");const d=new Database(${JSON.stringify(entry.lock)});d.exec("BEGIN EXCLUSIVE");console.log("held");setTimeout(()=>{},20000);`],{stdout:"pipe"});
 try{
  await holder.stdout.getReader().read();
  const began=Date.now(),joined=await resolveSealedImplementationV1(root,entry,{...options,environment:{SEMIO_LANGUAGE:undefined,LC_ALL:undefined,LANG:undefined},write:text=>{lines.push(text);}});
  expect(Date.now()-began).toBeLessThan(5000);
  expect(joined.status).toBe("busy");
  const text=lines.join("");
  expect(text).toContain("promotion-in-flight");
  expect(text).toContain("Eine Beförderung");
 }finally{holder.kill();}
});

test("without a promoted snapshot a follower waits and names the typed reason and its bound",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),lines:string[]=[];mkdirSync(entry.directory,{recursive:true});
 const holder=Bun.spawn([process.execPath,"-e",`const {Database}=require("bun:sqlite");const d=new Database(${JSON.stringify(entry.lock)});d.exec("BEGIN EXCLUSIVE");console.log("held");setTimeout(()=>{},20000);`],{stdout:"pipe"});
 try{
  await holder.stdout.getReader().read();
  let ticks=0;
  const outcome=await withPromotionLockV1(entry,{policy:testPolicyV1,signal:new AbortController().signal,sleep:async()=>{ticks++;},now:()=>ticks*1000+(ticks>3?testPolicyV1.lock.leaderMaximumMilliseconds:0),step:()=>{},served:()=>false,waiting:(pid,seconds)=>{lines.push(`${pid}:${seconds}`);}},async()=>"never");
  expect(outcome).toBeUndefined();
  expect(lines.length).toBeGreaterThan(0);
 }finally{holder.kill();}
});

const holdLock=(lock:string,milliseconds:number)=>Bun.spawn([process.execPath,"-e",`const {Database}=require("bun:sqlite");const d=new Database(${JSON.stringify(lock)});d.exec("BEGIN EXCLUSIVE");console.log("held");setTimeout(()=>{},${milliseconds});`],{stdout:"pipe"});

test("a current command awaits the promotion in flight, then promotes the live tree itself instead of running the older snapshot",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),options={policy:testPolicyV1,capture:fixtureCaptureV1(root),loader:fixtureLoaderV1},first=await resolveSealedImplementationV1(root,entry,options);
 setFixtureTreeV1(root,"B");
 const lines:string[]=[],holder=holdLock(entry.lock,700);
 try{
  await holder.stdout.getReader().read();
  const began=Date.now(),current=await resolveSealedImplementationV1(root,entry,{...options,current:true,environment:{SEMIO_LANGUAGE:undefined,LC_ALL:undefined,LANG:undefined},write:text=>{lines.push(text);}});
  expect(Date.now()-began).toBeGreaterThanOrEqual(500);
  expect(current.status).toBe("promoted");
  expect(current.pointer.digest).not.toBe(first.pointer.digest);
  const text=lines.join("");
  expect(text).toContain("promotion-in-flight");
  expect(text).not.toContain("does not wait");
 }finally{holder.kill();}
});

test("a current command never takes a snapshot that is not fresh against the live tree as served, and a cancelled wait ends it",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),options={policy:{...testPolicyV1,lock:{...testPolicyV1.lock,waitMaximumMilliseconds:300,leaderMaximumMilliseconds:300}},capture:fixtureCaptureV1(root),loader:fixtureLoaderV1};
 await resolveSealedImplementationV1(root,entry,options);
 setFixtureTreeV1(root,"B");
 const holder=holdLock(entry.lock,5000);
 try{
  await holder.stdout.getReader().read();
  const timedOut=await resolveSealedImplementationV1(root,entry,{...options,current:true});
  expect(timedOut.status,"the lock was never obtained: the older snapshot is busy, never served").toBe("busy");
  const stop=new AbortController();setTimeout(()=>stop.abort(),150);
  await expect(resolveSealedImplementationV1(root,entry,{...options,policy:testPolicyV1,current:true,signal:stop.signal})).rejects.toBeDefined();
 }finally{holder.kill();}
});
