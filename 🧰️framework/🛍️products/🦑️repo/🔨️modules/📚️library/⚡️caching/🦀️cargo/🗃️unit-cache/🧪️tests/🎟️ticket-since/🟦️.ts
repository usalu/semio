import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {acquireSlotV1,tryAcquireSlotV1} from "../../🔒️lock/🟦️.ts";
const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
test("a waiter that gives the queue up and comes back with its arrival time is served before the waiters that queued meanwhile",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-ticket-"));roots.push(root);
 const arrival=Date.now()-60_000,held=tryAcquireSlotV1(root,1)!,order:string[]=[];
 const later=acquireSlotV1(root,1).then(claim=>{order.push("later");claim.release();});
 await new Promise(done=>setTimeout(done,300));
 const returned=acquireSlotV1(root,1,{since:arrival}).then(claim=>{order.push("returned");claim.release();});
 await new Promise(done=>setTimeout(done,300));
 held.release();
 await Promise.all([later,returned]);
 expect(order).toEqual(["returned","later"]);
});
test("a ticket never takes a turn that lies in the future: a later arrival time is ignored",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-ticket-"));roots.push(root);
 const held=tryAcquireSlotV1(root,1)!,order:string[]=[];
 const first=acquireSlotV1(root,1).then(claim=>{order.push("first");claim.release();});
 await new Promise(done=>setTimeout(done,300));
 const second=acquireSlotV1(root,1,{since:Date.now()+3_600_000}).then(claim=>{order.push("second");claim.release();});
 await new Promise(done=>setTimeout(done,300));
 held.release();
 await Promise.all([first,second]);
 expect(order).toEqual(["first","second"]);
});

test("a dead tail waits until it reaches the FIFO head before it is reaped",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-ticket-"));roots.push(root);
 const held=tryAcquireSlotV1(root,1)!,tickets=join(root,"q");mkdirSync(tickets,{recursive:true});
 const head=join(tickets,"000000000000001-head"),tail=join(tickets,"000000000000002-dead");
 writeFileSync(head,JSON.stringify({pid:process.pid,startMs:0,token:"head",atMs:1}));
 writeFileSync(tail,JSON.stringify({pid:2147483647,startMs:1,token:"dead",atMs:1}));
 const old=new Date(Date.now()-10_000);utimesSync(tail,old,old);
 const abort=new AbortController(),waiter=acquireSlotV1(root,1,{maximumWaitMilliseconds:10_000,signal:abort.signal});
 void waiter.catch(()=>undefined);
 try{
  await new Promise(done=>setTimeout(done,300));
  expect(existsSync(tail)).toBe(true);
  rmSync(head);held.release();
  const claim=await waiter;claim.release();
  expect(existsSync(tail)).toBe(false);
 }finally{abort.abort();held.release();rmSync(head,{force:true});}
});

test("a wider waiter and immediate caller use only slots outside earlier waiters' prefixes",async()=>{
 const {Database}=await import("bun:sqlite"),fixture=(await import("./🔣️.json")).default;
 const db=new Database(":memory:");db.run("CREATE TABLE waiter (arrival INTEGER, count INTEGER)");
 fixture.waiterCounts.forEach((count,index)=>db.run("INSERT INTO waiter VALUES (?, ?)",[index,count]));
 const expected=Array.from({length:fixture.candidateCount},(_,slot)=>slot).find(slot=>!fixture.heldSlots.includes(slot)&&!(db.query("SELECT 1 FROM waiter WHERE count > ? LIMIT 1").get(slot)));
 expect(expected).toBe(fixture.expectedSlot);db.close();
 const root=mkdtempSync(join(tmpdir(),"semio-ticket-"));roots.push(root);
 const held=tryAcquireSlotV1(root,1)!,heldSecond=tryAcquireSlotV1(root,2)!,controller=new AbortController();
 const first=acquireSlotV1(root,1,{signal:controller.signal}),second=acquireSlotV1(root,2,{signal:controller.signal});
 void first.catch(()=>undefined);void second.catch(()=>undefined);
 try{
  await new Promise(done=>setTimeout(done,100));
  const immediate=tryAcquireSlotV1(root,fixture.candidateCount);
  expect(immediate?.path).toEndWith(join("s",String(expected)+".lock"));
  immediate?.release();
  const third=await acquireSlotV1(root,fixture.candidateCount,{signal:controller.signal,maximumWaitMilliseconds:1000});
  expect(third.path).toEndWith(join("s",String(expected)+".lock"));third.release();
 }finally{controller.abort();held.release();heldSecond.release();await Promise.allSettled([first,second]);}
});

test("one-slot head does not block a wider waiter's free second slot",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-ticket-"));roots.push(root);
 const held=tryAcquireSlotV1(root,1)!,controller=new AbortController();
 const narrow=acquireSlotV1(root,1,{signal:controller.signal});void narrow.catch(()=>undefined);
 try{
  const wide=await acquireSlotV1(root,10,{signal:controller.signal,maximumWaitMilliseconds:1000});
  expect(wide.path).toEndWith(join("s","1.lock"));wide.release();
 }finally{controller.abort();held.release();await Promise.allSettled([narrow]);}
});

test("an unreadable or malformed earlier ticket blocks every slot until removed",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-ticket-"));roots.push(root);
 const tickets=join(root,"q");mkdirSync(tickets,{recursive:true});
 const malformed=join(tickets,"000000000000001-malformed");writeFileSync(malformed,'{"count":1}');
 let granted=false;const controller=new AbortController(),waiter=acquireSlotV1(root,3,{signal:controller.signal,maximumWaitMilliseconds:1000}).then(claim=>{granted=true;return claim;});void waiter.catch(()=>undefined);
 try{
  expect(tryAcquireSlotV1(root,3)).toBeUndefined();
  await new Promise(done=>setTimeout(done,100));expect(granted).toBe(false);rmSync(malformed);
  const claim=await waiter;expect(claim.path).toEndWith(join("s","0.lock"));claim.release();
 }finally{controller.abort();rmSync(malformed,{force:true});await Promise.allSettled([waiter]);}
});
