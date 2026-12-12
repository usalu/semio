import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
import vectors from "./🔣️.json" with {type:"json"};
import delays from "./⏱️delay.json" with {type:"json"};
import {runReadyV1,emptyReadyStateV1,readyDiskShortV1,type ReadyPortsV1} from "../../🟦️.ts";
const trusted=resolve("trusted");

test("the inode shortfall retains the device observed by the readiness probe",()=>{
 const short=readyDiskShortV1({stage:"tools",paths:[trusted],facts:()=>({freeBytes:10**12,freeInodes:1,totalInodes:1000000}),identity:()=>({origin:"test",digest:"a".repeat(64),device:"123"})});
 expect(short?.resource).toBe("inodes");expect(short?.path).toBe(trusted);expect(short?.device).toBe("123");
});

test("drain waits for a sweep entered after asynchronous preflight",async()=>{
 const digest="e".repeat(64),controller=new AbortController(),state=emptyReadyStateV1(),gates:boolean[]=[];let draining=false,gate=false,running=0,releasePreflight=()=>{},releaseSweep=()=>{},started=()=>{};
 const preflight=new Promise<void>(done=>releasePreflight=done),entered=new Promise<void>(done=>started=done);
 const ports={server:false,now:()=>1000,jitter:0,cores:1,stages:[{name:"tools",kind:"repo",arguments:[],inputs:[],timeoutMilliseconds:1000,bootstrapInput:false}],digests:async()=>{await preflight;return{digest,stages:[{name:"tools",digest}]};},state:{read:()=>state,write:()=>{}},marker:{exists:()=>false,write:()=>{}},repoPresent:()=>true,human:()=>false,lease:{peek:()=>"free",acquire:()=>"own",renew:()=>true,release:()=>{},holder:()=>undefined},memory:()=>({availableMegabytes:1000,ok:true}),disk:()=>({path:trusted,resource:"inodes",available:1,needed:10}),sweep:async()=>{started();await new Promise<void>(done=>releaseSweep=done);return{fits:false,consumers:[]};},run:async()=>{throw Error("unexpected run");},draining:()=>draining,drainGate:(value:boolean)=>{gate=value;gates.push(value);},steps:(delta:number)=>{running+=delta;},sleep:async()=>{if(gate)controller.abort();},status:{update:()=>{}},say:()=>{}} as unknown as ReadyPortsV1;
 const pending=runReadyV1(ports,controller.signal);draining=true;expect(gate).toBe(false);releasePreflight();await entered;expect(gate).toBe(false);expect(running).toBe(1);releaseSweep();await pending;expect(gates).toContain(true);expect(running).toBe(0);
});

test("backoff independently measures only policy inode shortfalls once",async()=>{
 const db=new Database(":memory:");try{for(const row of vectors){
  const digest="a".repeat(64),controller=new AbortController(),failure={digest,stage:row.stage,attempts:1,exit:1,signal:null,code:"stage-failed" as const,nextAttemptMs:1000000000,atMs:1,tail:["private stage error"]},initial={...emptyReadyStateV1(),failure,attempts:1},updates:Record<string,unknown>[]=[],calls:string[]=[],sweeps:unknown[]=[];let state=initial,now=1000,sleeps=0,acquired=0;
  const ports={server:false,now:()=>now,jitter:0,cores:1,stages:[{name:row.stage,kind:"repo",arguments:[],inputs:[],timeoutMilliseconds:1000,bootstrapInput:false}],digests:async()=>({digest,stages:[{name:row.stage,digest}]}),state:{read:()=>state,write:(value:typeof state)=>{state=value;}},marker:{exists:()=>false,write:()=>{}},repoPresent:()=>true,human:()=>false,lease:{peek:()=>"free",acquire:()=>{acquired++;return"own";},renew:()=>true,release:()=>{},holder:()=>undefined},memory:()=>({availableMegabytes:1000,ok:true}),disk:()=>row.resource===null?null:{path:trusted,resource:row.resource,available:row.available,needed:row.needed},sweep:async(request:{inodeTarget:unknown})=>{sweeps.push(request.inodeTarget);return{fits:false,consumers:[]};},run:async()=>{calls.push("run");throw Error("unexpected run");},sleep:async(ms:number)=>{now+=ms;if(++sleeps===3)controller.abort();},status:{update:(patch:Record<string,unknown>)=>updates.push(patch)},say:()=>{}} as unknown as ReadyPortsV1;
  await runReadyV1(ports,controller.signal);
  const oracle=db.query<{value:number},[string,string|null,number,number,number,number]>("select (? in ('tools','dependencies') and ?='inodes' and ?>=0 and ? > ? and ? <= 9007199254740991) value").get(row.stage,row.resource,row.available,row.needed,row.available,row.needed)!;
  expect(sweeps.length,row.id).toBe(row.sweeps);expect(sweeps.length,row.id).toBe(oracle.value);expect(calls).toEqual([]);expect(state.failure).toEqual(failure);expect(updates.every(update=>update.state==="backoff")).toBe(true);
  if(row.sweeps)expect(sweeps).toEqual([{path:trusted,needed:row.needed}]);else expect(acquired,row.id).toBe(0);
 }}finally{db.close();}
});

test("the acquired lease rechecks that the exact backoff is still current",async()=>{
 for(const change of ["removed","replaced","expired"]){
  const digest="c".repeat(64),controller=new AbortController(),failure={digest,stage:"tools",attempts:1,exit:1,signal:null,code:"stage-failed" as const,nextAttemptMs:2000,atMs:1,tail:[]},initial={...emptyReadyStateV1(),failure,attempts:1};let acquired=false,now=1000,sweeps=0;
  const ports={server:false,now:()=>now,jitter:0,cores:1,stages:[{name:"tools",kind:"repo",arguments:[],inputs:[],timeoutMilliseconds:1000,bootstrapInput:false}],digests:async()=>({digest,stages:[{name:"tools",digest}]}),state:{read:()=>!acquired?initial:{...initial,failure:change==="removed"?null:change==="replaced"?{...failure,atMs:2}:failure},write:()=>{}},marker:{exists:()=>false,write:()=>{}},repoPresent:()=>true,human:()=>false,lease:{peek:()=>"free",acquire:()=>{acquired=true;if(change==="expired")now=2000;return"own";},renew:()=>true,release:()=>{},holder:()=>undefined},memory:()=>({availableMegabytes:1000,ok:true}),disk:()=>acquired&&change==="expired"?null:({path:trusted,resource:"inodes",available:1,needed:10}),sweep:async()=>{sweeps++;return{fits:false,consumers:[]};},run:async()=>{controller.abort();return{exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:now,peakMegabytes:null,tail:[]};},sleep:async()=>controller.abort(),status:{update:()=>{}},say:()=>{}} as unknown as ReadyPortsV1;
  await runReadyV1(ports,controller.signal);expect(acquired,change).toBe(true);expect(sweeps,change).toBe(0);
 }
});

test("a backoff sweep settles or is cancelled before any retry and releases the readiness lease",async()=>{
 for(const cancel of [false,true]){
  const digest="b".repeat(64),controller=new AbortController(),failure={digest,stage:"tools",attempts:1,exit:1,signal:null,code:"stage-failed" as const,nextAttemptMs:2000,atMs:1,tail:[]},state={...emptyReadyStateV1(),failure,attempts:1};let now=1000,release=0,runs=0,short=true,settle=()=>{},started=()=>{};const entered=new Promise<void>(resolve=>started=resolve);
  const ports={server:false,now:()=>now,jitter:0,cores:1,stages:[{name:"tools",kind:"repo",arguments:[],inputs:[],timeoutMilliseconds:1000,bootstrapInput:false}],digests:async()=>({digest,stages:[{name:"tools",digest}]}),state:{read:()=>state,write:()=>{}},marker:{exists:()=>false,write:()=>{}},repoPresent:()=>true,human:()=>false,lease:{peek:()=>"free",acquire:()=>"own",renew:()=>true,release:()=>release++,holder:()=>undefined},memory:()=>({availableMegabytes:1000,ok:true}),disk:()=>short?({path:trusted,resource:"inodes",available:1,needed:10}):null,sweep:async({signal}:{signal:AbortSignal})=>{started();await new Promise<void>(resolve=>{settle=resolve;signal.addEventListener("abort",()=>resolve(),{once:true});});short=false;return{fits:false,consumers:[]};},run:async()=>{runs++;controller.abort();return{exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:now,peakMegabytes:null,tail:[]};},sleep:async()=>{if(cancel)controller.abort();},status:{update:()=>{}},say:()=>{}} as unknown as ReadyPortsV1;
  const pending=runReadyV1(ports,controller.signal);await entered;now=3000;expect(runs).toBe(0);if(cancel)controller.abort();else settle();await pending;expect(runs).toBe(cancel?0:1);expect(release).toBeGreaterThan(0);
 }
});

test("the wait after a sweep subtracts elapsed time and returns through fresh gates",async()=>{
 const db=new Database(":memory:");try{for(const row of delays){
  const digest="d".repeat(64),controller=new AbortController(),failure={digest,stage:"tools",attempts:1,exit:1,signal:null,code:"stage-failed" as const,nextAttemptMs:2000,atMs:1,tail:[]},state={...emptyReadyStateV1(),failure,attempts:1},sleeps:number[]=[];let now=1000,short=true,digests=0,runs=0;
  const ports={server:false,now:()=>now,jitter:0,cores:1,stages:[{name:"tools",kind:"repo",arguments:[],inputs:[],timeoutMilliseconds:1000,bootstrapInput:false}],digests:async()=>{digests++;return{digest,stages:[{name:"tools",digest}]};},state:{read:()=>state,write:()=>{}},marker:{exists:()=>false,write:()=>{}},repoPresent:()=>true,human:()=>false,lease:{peek:()=>"free",acquire:()=>"own",renew:()=>true,release:()=>{},holder:()=>undefined},memory:()=>({availableMegabytes:1000,ok:true}),disk:()=>short?{path:trusted,resource:"inodes",available:1,needed:10}:null,sweep:async()=>{now+=row.elapsed;short=false;return{fits:true,consumers:[]};},run:async()=>{runs++;controller.abort();return{exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:now,peakMegabytes:null,tail:[]};},sleep:async(ms:number)=>{sleeps.push(ms);controller.abort();},status:{update:()=>{}},say:()=>{}} as unknown as ReadyPortsV1;
  await runReadyV1(ports,controller.signal);const oracle=db.query<{delay:number},[number]>("select max(0,1000-?) delay").get(row.elapsed)!;
  expect(sleeps[0]??0,row.id).toBe(row.sleep);expect(row.sleep).toBe(oracle.delay);expect(runs).toBe(row.sleep===0?1:0);if(row.sleep===0)expect(digests).toBeGreaterThan(1);
 }}finally{db.close();}
});
