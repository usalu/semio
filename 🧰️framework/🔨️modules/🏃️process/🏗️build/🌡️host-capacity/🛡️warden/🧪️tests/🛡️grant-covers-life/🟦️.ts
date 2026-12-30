import {TEST_WARDEN_DOORS_V1} from "../🎛️policy/🟦️.ts";
import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{unadmittedWardenRootsV1,coveredUnadmittedWardenClaimsV1,type HostWardenGrantV1,type HostWardenRowV1,type HostWardenSubjectV1}from"../../🟦️.ts";
import{admitUnadmittedTreeV1,releaseUnadmittedTreeV1,wardenAdoptionDispositionV1,explicitGrantCoversWardenV1,readHostWardenWaitersV1,wardenProcessStartV1}from"../../🔁️loop/🟦️.ts";
import{readDarwinBootTimeV1,readProcessStartV1,type ProcessStartReadV1}from"../../../../../🔖️identity/🟦️.ts";
import{readHostCapacityPolicyV1,type HostRequestV1,type HostSampleV1}from"../../../📏️decision/🟦️.ts";
import{newHostCapacityIdV1,tryHoldHostCapacityV1}from"../../../🎫️gate/🟦️.ts";
import{readGrants}from"../../../🎫️gate/📖️status/🟦️.ts";
import{treeMegabytesV1}from"../../../📡️sampling/🟦️.ts";
import decisionFixture from "../../../🧪️tests/🧫️fixtures/🔣️.json";
import fixture from "./🔣️.json";
import handoff from "./handoff.json";

const row=(pid:number,parent:number,command:string):HostWardenRowV1=>({pid,parent,group:pid,memoryKilobytes:380000,stopped:false,elapsedSeconds:600,start:"Sun Nov 29 15:30:00 2026",command});
const subject=(pid:number,parent:number,extra:Partial<HostWardenSubjectV1>={}):HostWardenSubjectV1=>({id:"p"+pid,pid,kind:"bun-eval",rank:53,elapsedSeconds:600,megabytes:370,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true,parent,admission:512,...extra}as HostWardenSubjectV1);

test("a planner is admitted while a grant is on its wrapper, on itself, below it; it is unadmitted only when none ever was",()=>{
 const rows=[row(1,0,"/sbin/launchd"),row(10,1,"repo service host run"),row(11,10,"bun --eval"),row(12,11,"bun --eval slice")],host=[subject(11,10)],pids=(grants:readonly number[],subjects:readonly HostWardenSubjectV1[]=host)=>unadmittedWardenRootsV1(rows,subjects,grants.map(pid=>({pid})),undefined,TEST_WARDEN_DOORS_V1).map(found=>found.pid);
 expect(pids([10])).toEqual([]);
 expect(pids([11])).toEqual([]);
 expect(pids([12])).toEqual([]);
 expect(pids([],[subject(11,10,{grantMegabytes:1536})])).toEqual([]);
 expect(pids([])).toEqual([11]);
});

test("the gate rechecks the external holder's birth under the publisher's lock",async()=>{
 const database=new Database(":memory:"),verdict=database.query("SELECT $birth > 0 AND $birth = $observed AS admit");
 const policy=readHostCapacityPolicyV1(decisionFixture.policy);
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_ROOT??tmpdir(),"warden-holder-"));
 try{
  for(const entry of fixture.births){
   expect(Boolean((verdict.get({$birth:entry.startMs,$observed:entry.observed}) as {admit:number}).admit),entry.name).toBe(entry.admit);
   const pid=process.ppid,request:HostRequestV1={id:newHostCapacityIdV1(),operation:"unadmitted-run",priority:"lent",minimumJobs:1,preferredJobs:1,fixedMegabytes:512,perJobMegabytes:0,cpuPerJob:1,retainReservation:true};
   const host:HostSampleV1={...decisionFixture.cases[0]!.host as HostSampleV1,atMs:Date.now(),totalMegabytes:65536,availableMegabytes:49152};
   let entered=false,checked=false;
   const result=await tryHoldHostCapacityV1({
    directory,policy,request,pid,environment:{},control:{signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>undefined},
    sample:async()=>({host,swappedOutMegabytes:null}),observe:async()=>0,descends:()=>false,
    holder:{startMs:entry.startMs,read:()=>{
     checked=readFileSync(join(directory,"lock","owner"),"utf8").startsWith(process.pid+":");
     return entry.observed as number|"gone"|"unknown";
    }},
   },async()=>{
    entered=true;
    expect(JSON.parse(readFileSync(join(directory,"grants",request.id+".json"),"utf8"))).toMatchObject({pid,startMs:entry.startMs,reservedMegabytes:512});
   });
   expect(result.admit,entry.name).toBe(entry.admit);
   if(result.admit)await result.finished;
   expect(entered,entry.name).toBe(entry.admit);
   if(entry.startMs>0)expect(checked,entry.name).toBe(true);
   expect(readdirSync(join(directory,"grants"))).toEqual([]);
  }
  expect(await admitUnadmittedTreeV1({pid:process.pid,start:"stale process-table sample",kind:"bun-eval",megabytes:512,label:"test"}, {hostPolicy:policy,directory})).toBe("refused");
 }finally{database.close();rmSync(directory,{recursive:true,force:true});}
});

test("the resident and attached graph worker are priced as disjoint trees",()=>{
 const database=new Database(":memory:"),{members,resident,worker,residentMegabytes,workerMegabytes,wholeMegabytes}=fixture.graphScopes;
 try{
  database.exec("CREATE TABLE processes(pid INTEGER PRIMARY KEY,parent INTEGER,kilobytes INTEGER)");
  const insert=database.query("INSERT INTO processes VALUES (?,?,?)");
  database.transaction(()=>{for(const row of members)insert.run(row.pid,row.parent,row.rssKilobytes);})();
  const split=database.query(`WITH RECURSIVE tree(pid,kind) AS (
   SELECT $root,'resident' UNION ALL SELECT $worker,'worker'
   UNION ALL SELECT p.pid,t.kind FROM processes p JOIN tree t ON t.pid=p.parent WHERE p.pid!=$worker
  ) SELECT kind, SUM(kilobytes)/1024 AS megabytes FROM tree JOIN processes USING (pid) GROUP BY kind ORDER BY kind`);
  expect(split.all({$root:resident,$worker:worker})).toEqual([{kind:"resident",megabytes:residentMegabytes},{kind:"worker",megabytes:workerMegabytes}]);
  expect(treeMegabytesV1(members,resident,{attached:[],excluded:new Set([worker])})).toBe(residentMegabytes);
  expect(treeMegabytesV1(members,worker)).toBe(workerMegabytes);
  expect(treeMegabytesV1(members,resident)).toBe(wholeMegabytes);
 }finally{database.close();}
});

test("the warden keeps its synthetic grant while its exact spawned holder lives and releases on exit",async()=>{
 const policy=readHostCapacityPolicyV1(decisionFixture.policy);
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_ROOT??tmpdir(),"warden-process-"));
 const child=Bun.spawn([process.execPath,"--eval","await Bun.stdin.text()"],{stdin:"pipe",stdout:"ignore",stderr:"ignore"});
 const other=Bun.spawn([process.execPath,"--eval","await Bun.stdin.text()"],{stdin:"pipe",stdout:"ignore",stderr:"ignore"});
 const wakes:Array<()=>void>=[],wake=()=>{for(const resolve of wakes.splice(0))resolve();};
 try{
  const pid=child.pid,start=wardenProcessStartV1(pid),startMs=readProcessStartV1(pid);
  expect(typeof startMs).toBe("number");
  const sample=async()=>({host:{...decisionFixture.cases[0]!.host as HostSampleV1,atMs:Date.now(),totalMegabytes:65536,availableMegabytes:49152},swappedOutMegabytes:null});
  const sleep=()=>new Promise<void>(resolve=>{wakes.push(resolve);});
  const concurrent=await Promise.all([0,1].map(()=>admitUnadmittedTreeV1({pid,start,kind:"bun-eval",megabytes:512,label:"test"},{hostPolicy:policy,directory,sample,sleep})));
  expect(concurrent.filter(value=>value==="granted").length).toBeGreaterThanOrEqual(1);
  expect(concurrent.every(value=>value==="granted"||value==="refused")).toBe(true);
  expect(await admitUnadmittedTreeV1({pid,start,kind:"bun-eval",megabytes:512,label:"test"},{hostPolicy:policy,directory,sample,sleep})).toBe("granted");
  expect(await admitUnadmittedTreeV1({pid,start,kind:"bun-eval",megabytes:1024,label:"test"},{hostPolicy:policy,directory,sample,sleep})).toBe("refused");
  const grants=join(directory,"grants"),rows=readdirSync(grants).filter(name=>name.endsWith(".json"));
  expect(rows).toHaveLength(1);
  expect(JSON.parse(readFileSync(join(grants,rows[0]!),"utf8"))).toMatchObject({pid,startMs,reservedMegabytes:512});
  expect(await admitUnadmittedTreeV1({pid:other.pid,start:wardenProcessStartV1(other.pid),kind:"bun-eval",megabytes:512,label:"test"},{hostPolicy:policy,directory,sample,sleep})).toBe("granted");
  expect(readdirSync(grants).filter(name=>name.endsWith(".json"))).toHaveLength(2);
  child.stdin.end();other.stdin.end();await Promise.all([child.exited,other.exited]);wake();
  for(let turn=0;turn<40&&readdirSync(grants).length>0;turn++)await Bun.sleep(5);
  expect(readdirSync(grants)).toEqual([]);
 }finally{child.stdin.end();other.stdin.end();await Promise.all([child.exited,other.exited]);wake();rmSync(directory,{recursive:true,force:true});}
});

test.skipIf(process.platform!=="darwin"||!process.versions.bun)("concurrent reuse and refusal cannot replace the acquiring hold's release controller",async()=>{
 const {reservedMegabytes,largerMegabytes,concurrentAttempts}=fixture.holdCustody,policy=readHostCapacityPolicyV1(decisionFixture.policy);
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_ROOT??tmpdir(),"warden-custody-"));
 const child=Bun.spawn([process.execPath,"--eval","await Bun.stdin.text()"],{stdin:"pipe",stdout:"ignore",stderr:"ignore"});
 const pid=child.pid,start=wardenProcessStartV1(pid),request={pid,start,kind:"bun-eval",megabytes:reservedMegabytes,label:"test"};
 const sample=async()=>({host:{...decisionFixture.cases[0]!.host as HostSampleV1,atMs:Date.now(),totalMegabytes:65536,availableMegabytes:49152},swappedOutMegabytes:null});
 try{
  const outcomes=await Promise.all(Array.from({length:concurrentAttempts},()=>admitUnadmittedTreeV1(request,{hostPolicy:policy,directory,sample})));
  expect(outcomes).toContain("granted");
  const reuse=await admitUnadmittedTreeV1(request,{hostPolicy:policy,directory,sample}),refused=await admitUnadmittedTreeV1({...request,megabytes:largerMegabytes},{hostPolicy:policy,directory,sample});
  const released=releaseUnadmittedTreeV1({pid,start}),again=releaseUnadmittedTreeV1({pid,start});
  const actual:(string|boolean)[]=[reuse,refused,released,again];
  expect(actual).toEqual(fixture.holdCustody.outcomes);
  using database=new Database(":memory:");
  const model=database.query("select case when ?1>=?1 then 'granted' else 'refused' end reuse, case when ?1>=?2 then 'granted' else 'refused' end refused, 1 released, 0 again").get(reservedMegabytes,largerMegabytes) as {reuse:string;refused:string;released:number;again:number};
  expect(actual).toEqual([model.reuse,model.refused,Boolean(model.released),Boolean(model.again)]);
  const grants=join(directory,"grants");
  for(let turn=0;turn<100&&readdirSync(grants).some(name=>name.endsWith(".json"));turn++)await Bun.sleep(10);
  expect(readdirSync(grants).filter(name=>name.endsWith(".json"))).toEqual([]);
  expect(child.exitCode).toBeNull();
 }finally{releaseUnadmittedTreeV1({pid,start});child.stdin.end();await child.exited;rmSync(directory,{recursive:true,force:true});}
});

test("only an exact active explicit owner covers a Warden adoption",()=>{
 const db=new Database(":memory:");
 try{
  const oracle=db.query("SELECT $pid = 42 AND $start = 1001 AND $boot = 900 AND $operation != 'unadmitted-run' AND $active = 1 AND $foreign = 0 AS covered");
  for(const row of fixture.coverage){
   const got=explicitGrantCoversWardenV1({pid:42,startMs:1001,bootAtMs:900},{pid:row.pid,startMs:row.startMs,bootAtMs:row.bootAtMs,operation:row.operation,...row.active?{}:{lentSinceMs:1},...row.foreign?{foreign:{}}:{}} as never);
   expect(got,row.name).toBe(row.expected);
   expect(Boolean((oracle.get({$pid:row.pid,$start:row.startMs,$boot:row.bootAtMs,$operation:row.operation,$active:+row.active,$foreign:+row.foreign}) as {covered:number}).covered),row.name).toBe(row.expected);
  }
 }finally{db.close();}
});

test.skipIf(process.platform!=="darwin"||!process.versions.bun)("a grant arriving after the unadmitted scan prevents the second booking",async()=>{
 const policy=readHostCapacityPolicyV1(decisionFixture.policy),directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_ROOT??tmpdir(),"warden-race-"));
 const child=Bun.spawn([process.execPath,"--eval","await Bun.stdin.text()"],{stdin:"pipe",stdout:"ignore",stderr:"ignore"});
 let release!:()=>void;const hold=new Promise<void>(resolve=>{release=resolve;});
 try{
  const pid=child.pid,start=wardenProcessStartV1(pid),startMs=readProcessStartV1(pid);if(typeof startMs!=="number")throw Error("child birth required");
  expect(unadmittedWardenRootsV1([row(pid,1,"bun --eval")],[subject(pid,1)],[],undefined,TEST_WARDEN_DOORS_V1).map(found=>found.pid)).toEqual([pid]);
  const sample=async()=>({host:{...decisionFixture.cases[0]!.host as HostSampleV1,atMs:Date.now(),totalMegabytes:65536,availableMegabytes:49152},swappedOutMegabytes:null});
  const request:HostRequestV1={id:newHostCapacityIdV1(),operation:"command",priority:"lent",minimumJobs:1,preferredJobs:1,fixedMegabytes:512,perJobMegabytes:0,cpuPerJob:1,retainReservation:true};
  const explicit=await tryHoldHostCapacityV1({directory,policy,request,pid,holder:{startMs,read:()=>readProcessStartV1(pid)},environment:{},sample,observe:async()=>0,descends:()=>false,control:{signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>undefined}},async()=>hold);
  expect(explicit.admit).toBe(true);
  expect(await admitUnadmittedTreeV1({pid,start,kind:"bun-eval",megabytes:512,label:"test"},{hostPolicy:policy,directory,sample})).toBe("covered");
  expect(readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json"))).toHaveLength(1);
  release();if(explicit.admit)await explicit.finished;
 }finally{release();child.stdin.end();await child.exited;rmSync(directory,{recursive:true,force:true});}
});

test.skipIf(process.platform!=="darwin"||!process.versions.bun)("an explicit grant replaces the synthetic charge while both records are live",async()=>{
 const {syntheticMegabytes,explicitMegabytes,expectedMegabytes}=fixture.replacement;
 const policy=readHostCapacityPolicyV1(decisionFixture.policy);
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_ROOT??tmpdir(),"warden-replace-"));
 const child=Bun.spawn([process.execPath,"--eval","await Bun.stdin.text()"],{stdin:"pipe",stdout:"ignore",stderr:"ignore"});
 let release!:()=>void;
 const hold=new Promise<void>(resolve=>{release=resolve;});
 let wake=()=>{};
 const sleep=()=>new Promise<void>(resolve=>{wake=resolve;});
 try{
  const pid=child.pid,start=wardenProcessStartV1(pid),startMs=readProcessStartV1(pid);
  if(typeof startMs!=="number")throw Error("child birth required");
  const sample=async()=>({host:{...decisionFixture.cases[0]!.host as HostSampleV1,atMs:Date.now(),totalMegabytes:65536,availableMegabytes:49152},swappedOutMegabytes:null});
  const charged=()=>readGrants(directory,Date.now(),policy,undefined,undefined,false).reduce((sum,grant)=>sum+grant.reservedMegabytes,0);
  expect(await admitUnadmittedTreeV1({pid,start,kind:"bun-eval",megabytes:syntheticMegabytes,label:"test"},{hostPolicy:policy,directory,sample,sleep})).toBe("granted");
  const before=charged();
  const request:HostRequestV1={id:newHostCapacityIdV1(),operation:"command",priority:"lent",minimumJobs:1,preferredJobs:1,fixedMegabytes:explicitMegabytes,perJobMegabytes:0,cpuPerJob:1,retainReservation:true};
  const explicit=await tryHoldHostCapacityV1({directory,policy,request,pid,holder:{startMs,read:()=>readProcessStartV1(pid)},environment:{},sample,observe:async()=>0,descends:()=>false,control:{signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>undefined}},async()=>hold);
  expect(explicit.admit).toBe(true);
  const during=charged();
  release();
  if(explicit.admit)await explicit.finished;
  const after=charged();
  using database=new Database(":memory:");
  const oracle=database.query("select coalesce(?1, ?2) as charged");
  const independentlyCharged=[null,explicitMegabytes,null].map(explicit=>(oracle.get(explicit,syntheticMegabytes) as {charged:number}).charged);
  expect([before,during,after]).toEqual(expectedMegabytes);
  expect([before,during,after]).toEqual(independentlyCharged);
 }finally{
  release();
  child.stdin.end();
  await child.exited;
  wake();
  const grants=join(directory,"grants");
  for(let turn=0;turn<40&&readdirSync(grants).length>0;turn++)await Bun.sleep(5);
  rmSync(directory,{recursive:true,force:true});
 }
});


test("adoption reserves at most once per verified process birth",()=>{
 const rows=JSON.parse(readFileSync(new URL("📐️adoption.json",import.meta.url),"utf8"));
 const db=new Database(":memory:");
 try{for(const entry of rows){
  const query=db.query("SELECT CASE WHEN EXISTS (SELECT 1 FROM json_each($rows) WHERE json_extract(value, '$.pid')=42 AND json_type(value, '$.foreign') IS NOT NULL) THEN 'refused' WHEN EXISTS (SELECT 1 FROM json_each($rows) WHERE json_extract(value, '$.pid')=42 AND json_extract(value, '$.startMs')=1001 AND json_extract(value, '$.bootAtMs')=900 AND json_type(value, '$.lentSinceMs') IS NULL AND json_extract(value, '$.operation')!='unadmitted-run') THEN 'covered' WHEN EXISTS (SELECT 1 FROM json_each($rows) WHERE json_extract(value, '$.pid')=42 AND json_extract(value, '$.startMs')=1001 AND json_extract(value, '$.bootAtMs')=900 AND json_type(value, '$.lentSinceMs') IS NULL AND json_extract(value, '$.operation')='unadmitted-run') THEN CASE WHEN EXISTS (SELECT 1 FROM json_each($rows) WHERE json_extract(value, '$.pid')=42 AND json_extract(value, '$.startMs')=1001 AND json_extract(value, '$.bootAtMs')=900 AND json_type(value, '$.lentSinceMs') IS NULL AND json_extract(value, '$.operation')='unadmitted-run' AND json_extract(value, '$.reservedMegabytes')>=512) THEN 'granted' ELSE 'refused' END ELSE 'new' END AS result");
  expect(wardenAdoptionDispositionV1({pid:42,startMs:1001,bootAtMs:900},entry.rows,512),entry.name).toBe(entry.result);
  expect((query.get({$rows:JSON.stringify(entry.rows)}) as {result:string}).result,entry.name).toBe(entry.result);
 }}finally{db.close();}
});


test.skipIf(process.platform!=="darwin"||!process.versions.bun)("an unmarked row never becomes a reused adoption or produces another",async()=>{
 const policy=readHostCapacityPolicyV1(decisionFixture.policy),directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_ROOT??tmpdir(),"warden-foreign-"));
 const child=Bun.spawn([process.execPath,"--eval","await Bun.stdin.text()"],{stdin:"pipe",stdout:"ignore",stderr:"ignore"});
 try{
  const pid=child.pid,start=wardenProcessStartV1(pid),startMs=readProcessStartV1(pid),bootAtMs=readDarwinBootTimeV1();
  if(typeof startMs!=="number"||typeof bootAtMs!=="number")throw Error("exact process identity required");
  const folder=join(directory,"grants");mkdirSync(folder,{recursive:true});
  writeFileSync(join(folder,"foreign.json"),JSON.stringify({id:"foreign",operation:"unadmitted-run",jobs:1,cpu:1,reservedMegabytes:1024,admittedAtMs:Date.now(),observedMegabytes:null,pid,startMs,bootAtMs,retainReservation:true}));
  const sample=async()=>({host:{...decisionFixture.cases[0]!.host as HostSampleV1,atMs:Date.now(),totalMegabytes:65536,availableMegabytes:49152},swappedOutMegabytes:null});
  const foreign=readGrants(directory,Date.now(),policy,undefined,undefined,false).find(row=>row.id==="foreign");
  expect(foreign?.foreign).toBeDefined();
  expect(foreign?.operation==="unadmitted-run"&&foreign.pid===pid&&foreign.startMs===startMs&&foreign.lentSinceMs===undefined&&foreign.reservedMegabytes>=512).toBe(true);
  expect(await admitUnadmittedTreeV1({pid,start,kind:"bun-eval",megabytes:512,label:"test"},{hostPolicy:policy,directory,sample})).toBe("refused");
  expect(readdirSync(folder).filter(name=>name.endsWith(".json"))).toEqual(["foreign.json"]);
 }finally{child.stdin.end();await child.exited;rmSync(directory,{recursive:true,force:true});}
});

test("an admitted or queued child replaces its exact dispatch wrapper's synthetic reservation",()=>{
 const db=new Database(":memory:");
 try{
  const oracle=db.query("select (coalesce(?1='explicit',0) or ?7=1) and ?2 and ?3 and ?4=1 and ?5<=?6 as eligible");
  for(const vector of handoff.cases){
   const wrapper={...row(10,1,"repo run"),memoryKilobytes:("wrapperKilobytes" in vector?vector.wrapperKilobytes:undefined)??handoff.wrapperKilobytes},child=row(11,10,"repo build task");
   const rows=[wrapper,child,...(vector.children===2?[row(12,10,"repo sibling")]:[])];
   const grants:HostWardenGrantV1[]=[{id:"wrapper",pid:10,startMs:handoff.wrapperStartMs,reservedMegabytes:1024,custody:"synthetic"}];
   if(vector.child!==null)grants.push({id:"child",pid:11,startMs:handoff.childStartMs,reservedMegabytes:2048,custody:vector.child==="explicit"?"explicit":"synthetic"});
   const starts=new Map<number,ProcessStartReadV1>([
    [10,"wrapperGone" in vector&&vector.wrapperGone?"gone":handoff.wrapperStartMs+Number(!vector.wrapperExact)],
    [11,"childGone" in vector&&vector.childGone?"gone":handoff.childStartMs+Number(!vector.childExact)],
   ]);
   const expected=oracle.get(vector.child,Number(vector.childExact),Number(vector.wrapperExact),vector.children,wrapper.memoryKilobytes,handoff.maximumWrapperKilobytes,Number("waiting" in vector && vector.waiting)) as {eligible:number};
   expect(Boolean(expected.eligible),vector.name).toBe(vector.expected);
   const waiters = "waiting" in vector && vector.waiting ? [{pid:11,startMs:handoff.childStartMs}] : [];
   expect(coveredUnadmittedWardenClaimsV1(rows,grants,handoff.maximumWrapperKilobytes,pid=>starts.get(pid),waiters),vector.name).toEqual(vector.expected?[{pid:wrapper.pid,start:wrapper.start}]:[]);
  }
 }finally{db.close();}
});

test("the queue reader preserves birth evidence only for valid ordinary requests",()=>{
 const directory=mkdtempSync(join(process.env.SEMIO_TICKET_DIR??tmpdir(),"warden-queue-"));
 try{
  const queue=join(directory,"queue");mkdirSync(queue);
  const request:HostRequestV1={id:newHostCapacityIdV1(),operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:2048,perJobMegabytes:0,cpuPerJob:1};
  writeFileSync(join(queue,"001.json"),JSON.stringify({request,arrivedAtMs:10002,pid:11,startMs:10001}));
  writeFileSync(join(queue,"002.json"),JSON.stringify({request:{operation:"run"},pid:12,startMs:10001}));
  writeFileSync(join(queue,"003.json"),JSON.stringify({request:{...request,operation:"unadmitted-run"},arrivedAtMs:10002,pid:13,startMs:10001}));
  expect([...readHostWardenWaitersV1(join(directory,"warden"))].sort((a,b)=>a.pid-b.pid)).toEqual([{pid:11,startMs:10001},{pid:12}]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
