import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{mkdtempSync,readFileSync,readdirSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{unadmittedWardenRootsV1,type HostWardenRowV1,type HostWardenSubjectV1}from"../../🟦️.ts";
import{admitUnadmittedTreeV1,wardenProcessStartV1}from"../../🔁️loop/🟦️.ts";
import{readProcessStartV1}from"../../../../../🔖️identity/🟦️.ts";
import{readHostCapacityPolicyV1,type HostRequestV1,type HostSampleV1}from"../../../📏️decision/🟦️.ts";
import{newHostCapacityIdV1,tryHoldHostCapacityV1}from"../../../🎫️gate/🟦️.ts";
import{treeMegabytesV1}from"../../../📡️sampling/🟦️.ts";
import decisionFixture from "../../../🧪️tests/🧫️fixtures/🔣️.json";
import fixture from "./🔣️.json";

const row=(pid:number,parent:number,command:string):HostWardenRowV1=>({pid,parent,group:pid,memoryKilobytes:380000,stopped:false,elapsedSeconds:600,start:"Sun Nov 29 15:30:00 2026",command});
const subject=(pid:number,parent:number,extra:Partial<HostWardenSubjectV1>={}):HostWardenSubjectV1=>({id:"p"+pid,pid,kind:"bun-eval",rank:53,elapsedSeconds:600,megabytes:370,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true,parent,admission:512,...extra}as HostWardenSubjectV1);

test("a planner is admitted while a grant is on its wrapper, on itself, below it; it is unadmitted only when none ever was",()=>{
 const rows=[row(1,0,"/sbin/launchd"),row(10,1,"repo service host run"),row(11,10,"bun --eval"),row(12,11,"bun --eval slice")],host=[subject(11,10)],pids=(grants:readonly number[],subjects:readonly HostWardenSubjectV1[]=host)=>unadmittedWardenRootsV1(rows,subjects,grants.map(pid=>({pid}))).map(found=>found.pid);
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
 let wake=()=>{};
 try{
  const pid=child.pid,start=wardenProcessStartV1(pid),startMs=readProcessStartV1(pid);
  expect(typeof startMs).toBe("number");
  const sample=async()=>({host:{...decisionFixture.cases[0]!.host as HostSampleV1,atMs:Date.now(),totalMegabytes:65536,availableMegabytes:49152},swappedOutMegabytes:null});
  const sleep=()=>new Promise<void>(resolve=>{wake=resolve;});
  expect(await admitUnadmittedTreeV1({pid,start,kind:"bun-eval",megabytes:512,label:"test"},{hostPolicy:policy,directory,sample,sleep})).toBe("granted");
  const grants=join(directory,"grants"),rows=readdirSync(grants).filter(name=>name.endsWith(".json"));
  expect(rows).toHaveLength(1);
  expect(JSON.parse(readFileSync(join(grants,rows[0]!),"utf8"))).toMatchObject({pid,startMs,reservedMegabytes:512});
  child.stdin.end();await child.exited;wake();
  for(let turn=0;turn<40&&readdirSync(grants).length>0;turn++)await Bun.sleep(5);
  expect(readdirSync(grants)).toEqual([]);
 }finally{child.stdin.end();await child.exited;wake();rmSync(directory,{recursive:true,force:true});}
});
