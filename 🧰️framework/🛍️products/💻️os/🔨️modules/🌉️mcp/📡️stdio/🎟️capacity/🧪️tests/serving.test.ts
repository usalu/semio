import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createMcpServingCapacityV1,withMcpPreparationCapacityV1} from "../serving.ts";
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

test("pre-serving standby releases idle capacity and rebooks before activity",async()=>{
 const events:string[]=[],owner=createMcpServingCapacityV1({serve:async()=>{events.push("serve");return true;},rebuild:async()=>{events.push("rebuild");return true;}});
 const end=await owner.begin(new AbortController().signal);owner.standby();end();await new Promise(resolve=>setTimeout(resolve,0));expect(events).toEqual(["serve"]);
 const resumed=await owner.begin(new AbortController().signal);expect(events).toEqual(["serve","rebuild"]);resumed();await owner.close();
});

test("preparation yields its reservation during a separately admitted stage",async()=>{
 const events:string[]=[],owner=createMcpServingCapacityV1({serve:async()=>{events.push("serve");return true;},rebuild:async()=>{events.push("rebuild");return true;}});
 let release!:()=>void,started!:()=>void;const blocked=new Promise<void>(r=>{release=r;}),entered=new Promise<void>(r=>{started=r;});
 const work=withMcpPreparationCapacityV1(owner,new AbortController().signal,async stage=>{await stage(async()=>{started();await blocked;});events.push("continued");});
 await entered;await new Promise(r=>setTimeout(r,0));expect(events).toEqual(["serve"]);release();await work;expect(events).toEqual(["serve","rebuild","continued","serve"]);await owner.close();
});

test("cancelled stage does not rebook or continue",async()=>{
 const events:string[]=[],owner=createMcpServingCapacityV1({serve:async()=>{events.push("serve");return true;},rebuild:async()=>{events.push("rebuild");return true;}}),abort=new AbortController();
 await expect(withMcpPreparationCapacityV1(owner,abort.signal,async stage=>{await stage(async()=>{abort.abort();});events.push("continued");})).rejects.toBeDefined();
 expect(events).not.toContain("rebuild");expect(events).not.toContain("continued");await owner.close();
});

test("standby waits for other live activity before reducing the grant",async()=>{
 const events:string[]=[],owner=createMcpServingCapacityV1({serve:async()=>{events.push("serve");return true;},rebuild:async()=>{events.push("rebuild");return true;}}),signal=new AbortController().signal;
 const other=await owner.begin(signal);let release!:()=>void,entered!:()=>void;const blocked=new Promise<void>(r=>{release=r;}),started=new Promise<void>(r=>{entered=r;});
 const work=withMcpPreparationCapacityV1(owner,signal,async stage=>{await stage(async()=>{entered();await blocked;});});
 await started;await new Promise(r=>setTimeout(r,0));expect(events).toEqual([]);other();await new Promise(r=>setTimeout(r,0));expect(events).toEqual(["serve"]);release();await work;expect(events).toEqual(["serve","rebuild","serve"]);await owner.close();
});

test("sequential preparation stages each yield and rebook",async()=>{
 const events:string[]=[],owner=createMcpServingCapacityV1({serve:async()=>{events.push("serve");return true;},rebuild:async()=>{events.push("rebuild");return true;}});
 await withMcpPreparationCapacityV1(owner,new AbortController().signal,async stage=>{await stage(async()=>{events.push("first");});await stage(async()=>{events.push("second");});});
 expect(events).toEqual(["first","serve","rebuild","second","serve","rebuild","serve"]);await owner.close();
});
