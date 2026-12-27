/** 🥇️ Contract: one service generation reads the graph at a time. A superseded or draining generation hands the loads whose worker has not started over (their clients get the typed `handover`) and starts no further worker, a restart included, while a running worker finishes; a younger generation waits for an older one whose descriptor says it still reads slices, and starts its worker once that one is gone.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs
 * @see ../../🏛️service/🌐️host/🟨️.mjs */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createSlicePoolV1,predecessorWorkAdvancedV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import {olderBusyServiceV1,readCustodiedDescriptorV1,supersededDrainDueV1} from "../../🏛️service/🌐️host/🟨️.mjs";
import {HOST_POLICY_V1} from "../../📨️protocol/🎚️policy/🟨️.mjs";
import fixture from "./🔣️.json";

const elasticity=HOST_POLICY_V1.sliceHostElasticity as Record<string,number>,guard=HOST_POLICY_V1.slicePlanGuard as Record<string,number>,MiB=1048576;
const wait=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));
type Fake={emit:(event:string,value?:unknown,extra?:unknown)=>void};

const harness=(predecessor?:()=>unknown,bound?:number,wardenHold?:()=>Readonly<{level:string;trigger:string}>|undefined)=>{
 const workers:Fake[]=[],decisions:{key:string;used:number}[]=[];
 const pool=createSlicePoolV1({workerUrl:new URL("file:///unused.mjs"),maximum:1,graceMilliseconds:50,sampleMilliseconds:10,heartbeatMilliseconds:20,hostMegabytes:16384,elasticity,unlearnedMegabytes:2048,planGuard:{...guard,settleWaitMilliseconds:20},hostPressure:()=>"normal",report:()=>undefined,
  pressure:()=>({sample:()=>({tripped:false}),stop:()=>undefined}),headroom:()=>({limitBytes:Infinity,currentBytes:100*MiB,availableBytes:8000*MiB}),
  wardenHold:wardenHold??(()=>undefined),awaitCalm:async()=>0,claims:{claim:()=>undefined,release:()=>undefined},reaper:{reap:async()=>0,killNow:()=>undefined},
  reserve:async({megabytes}:{megabytes:number})=>({megabytes,attach:()=>undefined,release:()=>undefined}),observe:async()=>1000,
  ...predecessor===undefined?{}:{predecessor},...bound===undefined?{}:{predecessorBoundMilliseconds:bound},
  createWorker:()=>{const listeners:Record<string,(value?:unknown,extra?:unknown)=>void>={},fake:Fake={emit:(event,value,extra)=>listeners[event]?.(value,extra)};workers.push(fake);return{pid:4242,on:(event:string,listener:(value?:unknown,extra?:unknown)=>void)=>{listeners[event]=listener;},send:()=>true,terminate:async()=>0};}} as never);
 const start=(name:string)=>pool.run({root:"/tmp/"+name},{onProgress:(_ms:number,detail:any)=>{if(detail?.decision)decisions.push(detail.decision);}});
 const next=async(count:number)=>{for(let tries=0;workers.length<count&&tries<300;tries++)await wait(10);return workers[count-1];};
 return{pool,workers,decisions,start,next};
};
const identity={root:"/r",state:""},handover=Object.assign(new Error("handover"),{code:"handover",reason:"superseded"});

test("predecessor work requires a monotonic counter from the same born instance",()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture.workWitnesses){const oracle=db.query("select json_extract(?1,'$.pid') = json_extract(?2,'$.pid') and json_extract(?1,'$.startMs') = json_extract(?2,'$.startMs') and json_extract(?1,'$.instance') = json_extract(?2,'$.instance') and json_extract(?2,'$.workSequence') > json_extract(?1,'$.workSequence') as moved").get(JSON.stringify(row.before),JSON.stringify(row.after)) as {moved:number|null};expect(Boolean(oracle.moved)).toBe(row.observed);expect(predecessorWorkAdvancedV1(row.before,row.after)).toBe(row.observed);}}finally{db.close();}
});

test("only new verified predecessor work renews the waiting plan",async()=>{
 let older={pid:77,busy:1,startMs:100,instance:"0123456789abcdef",workSequence:4};
 const {pool}=harness(()=>({...older}),1000),controller=new AbortController(),seen:boolean[]=[];
 const run=pool.run({root:"/tmp/witness"},{signal:controller.signal,onProgress:(_ms:number,detail:any,observed:boolean)=>{if(detail?.decision?.key==="predecessor")seen.push(observed);}}).catch(()=>undefined);
 try{
  await wait(60);expect(seen.length).toBeGreaterThan(1);expect(seen.every(value=>value===false)).toBe(true);
  older.workSequence=5;await wait(60);expect(seen.filter(Boolean)).toHaveLength(1);
  older.workSequence=3;await wait(30);older.workSequence=5;await wait(30);expect(seen.filter(Boolean)).toHaveLength(1);
  older={...older,startMs:101,instance:"fedcba9876543210",workSequence:9};await wait(40);expect(seen.filter(Boolean)).toHaveLength(1);
  older.workSequence=10;await wait(40);expect(seen.filter(Boolean)).toHaveLength(2);
 }finally{controller.abort();await run;await pool.close();}
});

test("the older busy generation is the live earlier descriptor with running reads, whatever its siblings say (oracle: sql)",()=>{
 const db=new Database(":memory:");
 try{
  db.run("create table service(name text, startedAt integer, busy integer, pid integer, alive integer)");
  for(const row of fixture.descriptors)db.query("insert into service values (?,?,?,?,?)").run(row.name,row.startedAt,row.busy,row.pid,Number(row.alive));
  const oracle=db.query("select pid from service where name glob 'host-[0-9a-f]*.json' and name <> ?1 and startedAt < ?2 and busy > 0 and alive = 1 order by name limit 1").get("host-"+fixture.tag+".json",fixture.since) as {pid:number};
  const found=olderBusyServiceV1({directory:"/unused",tag:fixture.tag,since:fixture.since,nowMs:fixture.since,identity,list:()=>fixture.descriptors.map(row=>row.name),read:name=>({...fixture.descriptors.find(row=>row.name===name)!,identity}),alive:pid=>fixture.descriptors.find(row=>row.pid===pid)!.alive});
  expect(oracle.pid).toBe(fixture.expectedPid);
  expect(found?.pid).toBe(fixture.expectedPid);
  expect(olderBusyServiceV1({directory:"/unused",tag:fixture.tag,since:0,nowMs:0,identity,list:()=>fixture.descriptors.map(row=>row.name),read:name=>({...fixture.descriptors.find(row=>row.name===name)!,identity}),alive:()=>true})).toBeUndefined();
 }finally{db.close();}
});

test("a handover refuses the queued load with the typed error and leaves the running worker alone, and a restart after it is handed over too",async()=>{
 const{pool,start,next}=harness(),running=start("running"),worker=(await next(1))!;
 const queued=start("queued").then(()=>undefined,error=>error);
 await wait(50);pool.handover(handover);
 expect(await queued).toBe(handover);
 worker.emit("exit",null,"SIGKILL");
 expect(await running.then(()=>undefined,error=>error)).toBe(handover);
 await pool.close();
});

test("an older generation whose pid was reused by another process is not alive: the identity is pid and start time",()=>{
 const descriptors=[{name:"host-aaaaaaaaaaaa.json",pid:41,startMs:5000,startedAt:1,busy:2,identity}],seen:[number,number|undefined][]=[];
 const list=()=>descriptors.map(row=>row.name),read=(name:string)=>descriptors.find(row=>row.name===name)!;
 const found=olderBusyServiceV1({directory:"/unused",tag:"bbbbbbbbbbbb",since:10,nowMs:10,identity,list,read,alive:(pid,startMs)=>{seen.push([pid,startMs]);return startMs===5000&&pid===41;}});
 expect(found?.pid).toBe(41);expect(seen).toEqual([[41,5000]]);
 expect(olderBusyServiceV1({directory:"/unused",tag:"bbbbbbbbbbbb",since:10,nowMs:10,identity,list,read,alive:(_pid,startMs)=>startMs!==5000})).toBeUndefined();
 expect(olderBusyServiceV1({directory:"/unused",tag:"bbbbbbbbbbbb",since:10,nowMs:10,identity:{root:"/other",state:""},list,read,alive:()=>true}),"a busy service of another checkout is not waited for").toBeUndefined();
});

test("predecessor witness is carried only for a valid instance and process birth",()=>{
 const row={pid:41,startMs:5000,startedAt:1,busy:1,identity,instance:"0123456789abcdef",workSequence:3};
 const get=(patch:Record<string,unknown>)=>olderBusyServiceV1({directory:"/unused",tag:"bbbbbbbbbbbb",since:10,identity,list:()=>["host-aaaaaaaaaaaa.json"],read:()=>({...row,...patch}),readWitness:()=>({...row,...patch}),alive:(pid,startMs)=>pid===41&&startMs===5000});
 expect(get({})).toMatchObject({pid:41,startMs:5000,instance:row.instance,workSequence:3});
 for(const patch of [{instance:"forged"},{workSequence:-1},{workSequence:1.2},{workSequence:undefined}])expect(get(patch)).toEqual({pid:41,busy:1});
 expect(get({startMs:5001})).toBeUndefined();
 expect(olderBusyServiceV1({directory:"/unused",tag:"bbbbbbbbbbbb",since:10,identity,list:()=>["host-aaaaaaaaaaaa.json"],read:()=>row,readWitness:()=>{throw Error("unverified custody");},alive:()=>true})).toEqual({pid:41,busy:1});
});

test("Windows witness credit requires the owner-verified directory and descriptor",()=>{
 for(const row of fixture.custody){let verified=false,reads=0;const windows=(_directory:string,_create:boolean,body:(guard:{verifyFile:(name:string)=>void})=>unknown)=>{if(!row.admitted)throw Error("untrusted ACL");return body({verifyFile:()=>{verified=true;}});};
  const options={directory:"C:\\private",name:"host-aaaaaaaaaaaa.json",platform:row.platform,windows,read:()=>{reads++;return{workSequence:1};}};
  if(row.admitted){expect(readCustodiedDescriptorV1(options)).toEqual({workSequence:1});expect(verified).toBe(true);expect(reads).toBe(1);}
  else{expect(()=>readCustodiedDescriptorV1(options)).toThrow();expect(verified).toBe(false);expect(reads).toBe(0);}
 }
});

test("a younger generation stops waiting for an older busy one after the declared bound and starts its worker (a held old generation never blocks it)",async()=>{
 const older={pid:77,busy:1},{pool,workers,decisions,start,next}=harness(()=>older,150),run=start("bounded");
 await wait(60);expect(workers.length).toBe(0);
 (await next(1))!.emit("message",{type:"done",graph:{ok:3}});
 expect(await run).toEqual({graph:{ok:3}});expect(decisions.some(row=>row.key==="predecessor"&&row.used===77)).toBe(true);await pool.close();
});

test("a younger generation waits for the older busy one before it starts a worker and says so",async()=>{
 let older:{pid:number;busy:number}|undefined={pid:77,busy:1};
 const{pool,workers,decisions,start,next}=harness(()=>older),run=start("waits");
 await wait(120);expect(workers.length).toBe(0);expect(decisions.some(row=>row.key==="predecessor"&&row.used===77)).toBe(true);
 older=undefined;(await next(1))!.emit("message",{type:"done",graph:{ok:1}});
 expect(await run).toEqual({graph:{ok:1}});await pool.close();
});

test("the declared wait for a busy older generation outlasts the longest graph plan seen on a loaded host (50+ minutes), so a younger generation never starts a second parallel worker beside a plan that is still reading",async()=>{
 expect(HOST_POLICY_V1.predecessorWaitMilliseconds).toBeGreaterThanOrEqual(3600000);
 const older={pid:77,busy:1},{pool,workers,decisions}=harness(()=>older,HOST_POLICY_V1.predecessorWaitMilliseconds),controller=new AbortController(),seen:string[]=[];
 const run=pool.run({root:"/tmp/long-plan"},{signal:controller.signal,onProgress:(_ms:number,detail:any)=>{if(detail?.decision)seen.push(detail.decision.key);}}).then(()=>undefined,error=>error);
 await wait(200);expect(workers.length).toBe(0);expect(seen.filter(key=>key==="predecessor").length).toBeGreaterThan(2);
 controller.abort(new Error("stop"));await run;await pool.close();expect(decisions.length).toBe(0);
});


test("held and predecessor heartbeats are not observed work, but a worker event is",async()=>{
  for(const {kind,observed:expected} of fixture.waitDecisions){
   const controller=new AbortController(),seen:{key:string;observed:unknown}[]=[];
   const waitingFixture=kind==="predecessor"?harness(()=>({pid:77,busy:1})):harness(undefined,undefined,()=>({level:"danger",trigger:"compressed"}));
   const run=waitingFixture.pool.run({root:"/tmp/hold-"+kind},{signal:controller.signal,onProgress:(_ms:number,detail:any,observed:unknown)=>{if(detail?.decision)seen.push({key:detail.decision.key,observed});}}).catch(()=>undefined);
   try{
    await wait(100);const waits=seen.filter(row=>row.key===kind);expect(waits.length).toBeGreaterThan(1);expect(waits.every(row=>row.observed===expected)).toBe(true);
    expect(supersededDrainDueV1({supersededSinceMs:0,nowMs:1000,connections:1,inFlight:1,graceMilliseconds:0})).toBe(false);
   }finally{controller.abort(new Error("stop"));await run;await waitingFixture.pool.close();}
  }
  const workerFixture=harness(),seen:unknown[]=[];
  const run=workerFixture.pool.run({root:"/tmp/observed-worker"},{onProgress:(_ms:number,_detail:unknown,observed:unknown)=>seen.push(observed)});
  try{
   const worker=(await workerFixture.next(1))!;worker.emit("message",{type:"progress",phase:"reading",done:1,total:2});await wait(80);
   expect(seen).toContain(true);
   expect(supersededDrainDueV1({supersededSinceMs:0,nowMs:1000,connections:1,inFlight:1,graceMilliseconds:0})).toBe(false);
   worker.emit("message",{type:"done",graph:{ok:true}});await run;
  }finally{await workerFixture.pool.close();}
});

test("a busy predecessor whose progress stamp stopped advancing is reported as stuck within the stale bound and still waited for, never ended",()=>{
 expect(HOST_POLICY_V1.predecessorStaleMilliseconds).toBeLessThanOrEqual(60000);
 const row={name:"host-aaaaaaaaaaaa.json",pid:41,startMs:5000,startedAt:1,busy:1,identity},now=1_000_000,stuck:string[]=[];
 const list=()=>[row.name],alive=(pid:number,startMs?:number)=>pid===41&&startMs===5000,report=(other:Record<string,unknown>)=>{stuck.push(String(other.pid));};
 expect(olderBusyServiceV1({directory:"/d",tag:"bbbbbbbbbbbb",since:10,identity,list,read:()=>({...row,progressAt:now-30000}),alive,nowMs:now,stuck:report})?.pid,"fresh progress keeps the wait").toBe(41);
 expect(stuck).toEqual([]);
 expect(olderBusyServiceV1({directory:"/d",tag:"bbbbbbbbbbbb",since:10,identity,list,read:()=>({...row,progressAt:now-61000}),alive,nowMs:now,stuck:report})?.pid,"a silent busy host is reported and still waited for").toBe(41);
 expect(stuck).toEqual(["41"]);
});
