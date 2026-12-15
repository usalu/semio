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
