import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createMcpServingCapacityV1} from "../serving.ts";
import rows from "./serving.json" with {type:"json"};

test("service transitions follow the independent SQLite activity ledger",async()=>{
 const db=new Database(":memory:");
 try{for(const row of rows){
  const events:string[]=[],owner=createMcpServingCapacityV1({serve:async()=>{events.push("serve");return true;},rebuild:async()=>{events.push("rebuild");return true;}}),holds=new Map<string,()=>void>();
  db.exec("DROP TABLE IF EXISTS events; CREATE TABLE events(seq INTEGER, delta INTEGER, ready INTEGER)");let seq=0;
  for(const action of row.actions){const [kind,id]=action.split(":");db.query("INSERT INTO events VALUES(?,?,?)").run(seq++,kind==="begin"?1:kind==="end"?-1:0,kind==="ready"?1:0);if(kind==="begin")holds.set(id!,await owner.begin(new AbortController().signal));else if(kind==="end")holds.get(id!)!();else owner.ready();await new Promise(resolve=>setTimeout(resolve,0));}
  const oracle=db.query<{serves:number},[]>("SELECT count(*) serves FROM (SELECT seq,delta,ready,sum(delta) OVER (ORDER BY seq) active,sum(ready) OVER (ORDER BY seq) live FROM events) WHERE active=0 AND live>0 AND (delta=-1 OR ready=1)").get()!;
  expect(events.filter(e=>e==="serve").length,row.id).toBe(oracle.serves);expect(events,row.id).toEqual(row.events);await owner.close();
 }}finally{db.close();}
});

test("a warm reply lowers capacity only once the last activity leaves",async()=>{
 const events:string[]=[],owner=createMcpServingCapacityV1({serve:async()=>{events.push("serve");return true;},rebuild:async()=>true}),end=await owner.begin(new AbortController().signal);
 owner.warmReady();await new Promise(resolve=>setTimeout(resolve,0));expect(events).toEqual([]);end();await new Promise(resolve=>setTimeout(resolve,0));expect(events).toEqual(["serve"]);await owner.close();
});

test("failed rebooking prevents work and shutdown drains accepted activity",async()=>{
 const owner=createMcpServingCapacityV1({serve:async()=>true,rebuild:async()=>false});owner.ready();await new Promise(resolve=>setTimeout(resolve,0));await expect(owner.begin(new AbortController().signal)).rejects.toThrow("rebooked");await owner.close();
 const second=createMcpServingCapacityV1(undefined),end=await second.begin(new AbortController().signal);let done=false;const closed=second.close().then(()=>{done=true;});await Promise.resolve();expect(done).toBe(false);end();await closed;expect(done).toBe(true);
});

test("concurrent work waits for the same rebooking and an aborted waiter never starts",async()=>{
 let release!:()=>void,bookings=0;const waiting=new Promise<void>(resolve=>{release=resolve;}),owner=createMcpServingCapacityV1({serve:async()=>true,rebuild:async()=>{bookings++;await waiting;return true;}});owner.ready();await new Promise(resolve=>setTimeout(resolve,0));const abort=new AbortController(),first=owner.begin(abort.signal),second=owner.begin(new AbortController().signal);await Promise.resolve();abort.abort();release();await expect(first).rejects.toBeDefined();const end=await second;expect(bookings).toBe(1);end();await owner.close();
});
