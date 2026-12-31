import {afterEach,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {testScratchRootV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts";
import {readHostCapacityStatusV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import {hostFloorMegabytesV1,type HostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../🌡️host-capacity/🎛️control/🟦️.ts";
import {createRemoteExecutionLeaseV1,remoteExecutionLeaseRoomV1,remoteExecutionLeaseLabelV1,remoteExecutionLeaseLearnedV1,remoteExecutionLeaseMegabytesV1,remoteExecutionLeaseRefusalV1} from "../../🛰️agent/🎟️lease/🟦️.ts";
import {decideRemoteExecutionNeedV1,REMOTE_EXECUTION_NEED_POLICY_V1,remoteExecutionNeedInputV1,remoteExecutionNeedReportV1,type RemoteExecutionNeedClassV1} from "../../🌡️load/🧮️need/🟦️.ts";
import {admitRemoteExecutionActionV1,buildRemoteExecutionLoadReportV1,type RemoteExecutionHostViewV1} from "../../🌡️load/🟦️.ts";
import protocol from "../../../🏃️execution/🧬️schema/🌐️remote-execution.json" with {type:"json"};
import fixture from "./🔣️.json";
import ledgerSchema from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧬️schema/ledger.json" with {type:"json"};

const policy=BUILD_HOST_CAPACITY_POLICY_V1,scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const directory=():string=>{const path=mkdtempSync(join(testScratchRootV1("rexec-lease"),"gate-"));scratch.push(path);return path;};
const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>undefined};
const hostOf=(availableMegabytes:number,pressure:"normal"|"warn"|"critical"="normal",load=0.5):HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes,pressure,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load,openFiles:1000,openFilesMaximum:200000,attachedImages:null} as unknown as HostSampleV1);
const lease=(path:string,host:HostSampleV1)=>{
 const view=async():Promise<RemoteExecutionHostViewV1>=>({host:{...host,atMs:Date.now()},grants:[],waiters:[]});
 return createRemoteExecutionLeaseV1({directory:path,policy,environment:{SEMIO_HOST_CAPACITY_DIRECTORY:path},simulated:true,view,now:Date.now,control});
};
const status=(path:string,host:HostSampleV1)=>readHostCapacityStatusV1({directory:path,policy,control,environment:{SEMIO_HOST_CAPACITY_DIRECTORY:path},sample:async()=>({host:{...host,atMs:Date.now()},swappedOutMegabytes:null})});

test("the vectors are the output of the independent Python oracle",()=>{
 const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 expect(fixture.buildMegabytes).toBe(policy.kinds.build.megabytes);
});

test("the megabytes, the label and the refusal of a fleet lease equal the oracle on every vector",()=>{
 for(const row of fixture.cases){
  const task={megabytes:row.declared,...row.class===null?{}:{needClass:row.class as RemoteExecutionNeedClassV1}};
  expect(remoteExecutionLeaseMegabytesV1(task,policy,row.learned??undefined),JSON.stringify(row)).toBe(row.megabytes);
  expect(remoteExecutionLeaseLabelV1(task.needClass),JSON.stringify(row)).toBe(row.label);
 }
 for(const row of fixture.refusals)expect<string>(remoteExecutionLeaseRefusalV1(row.reason),row.reason).toBe(row.refusal);
});

test("an admitted fleet job, a gate action included, holds a grant of the local gate that repo capacity status lists, and gives it back when the job ends",async()=>{
 const path=directory(),host=hostOf(12000);
 let release!:()=>void,seen:string|undefined;
 const verdict=await lease(path,host)({megabytes:2048,needClass:"test-file",observedMegabytes:()=>300},async reservation=>{seen=reservation?.id;await new Promise<void>(resolve=>{release=resolve;});});
 expect(verdict.admit).toBe(true);
 const held=(await status(path,host)).grants.filter(grant=>grant.operation==="remote-execution");
 expect(held.length).toBe(1);
 expect(held[0]).toMatchObject({id:seen,label:"fleet:test-file",reservedMegabytes:2048,jobs:1});
 release();
 if(verdict.admit)await verdict.finished;
 expect((await status(path,host)).grants.filter(grant=>grant.operation==="remote-execution")).toEqual([]);
});

test("a job the gate cannot admit is declined with its reason, runs nothing, holds no grant, and the machine publishes no room for even the smallest gate action",async()=>{
 let ran=false;
 for(const [host,reason] of [[hostOf(12000,"normal",99),"load"],[hostOf(12000,"warn"),"pressure-warn"],[hostOf(12000,"critical"),"pressure-critical"]] as const){
  const path=directory(),verdict=await lease(path,host)({megabytes:2048,needClass:"typecheck",observedMegabytes:()=>0},async()=>{ran=true;});
  expect(verdict,reason).toEqual({admit:false,reason});
  expect((await status(path,host)).grants.filter(grant=>grant.operation==="remote-execution")).toEqual([]);
 }
 expect(ran).toBe(false);
 const starved=hostOf(1500),path=directory();
 const verdict=await lease(path,starved)({megabytes:2048,needClass:"test-file",observedMegabytes:()=>0},async()=>{ran=true;});
 expect(verdict).toMatchObject({admit:false,reason:"memory"});
 const view=(host:HostSampleV1):RemoteExecutionHostViewV1=>({host,grants:[],waiters:[]});
 expect(remoteExecutionLeaseRoomV1(view(starved),policy,Date.now()),"a starved machine is busy").toEqual({roomMegabytes:0,limit:"memory"});
 expect(remoteExecutionLeaseRoomV1(view(hostOf(12000)),policy,Date.now()).roomMegabytes,"a machine with room is available").toBeGreaterThan(1536);
 expect(remoteExecutionLeaseRoomV1(view(hostOf(12000,"normal",99)),policy,Date.now()),"a saturated machine is busy").toEqual({roomMegabytes:0,limit:"load"});
 expect(ran).toBe(false);
});

test("a class that finished jobs is sized from the peak it measured, never from the flat default, and a class never seen keeps the default",async()=>{
 const path=directory(),host=hostOf(12000),fast={...policy,wait:{...policy.wait,heartbeatMilliseconds:20,progressMilliseconds:20}},view=async():Promise<RemoteExecutionHostViewV1>=>({host:{...host,atMs:Date.now()},grants:[],waiters:[]});
 const fleet=createRemoteExecutionLeaseV1({directory:path,policy:fast,environment:{SEMIO_HOST_CAPACITY_DIRECTORY:path},simulated:true,view,now:Date.now,control});
 expect(remoteExecutionLeaseLearnedV1(path,fast,"test-file",Date.now())).toBeUndefined();
 for(let at=0;at<12;at++){
  const verdict=await fleet({megabytes:0,needClass:"test-file",observedMegabytes:()=>700},async()=>{await new Promise(resolve=>setTimeout(resolve,80));});
  if(verdict.admit)await verdict.finished;else throw Error("refused "+verdict.reason);
 }
 const learned=remoteExecutionLeaseLearnedV1(path,fast,"test-file",Date.now());
 expect(learned).toBeGreaterThanOrEqual(700);
 expect(learned).toBeLessThan(1200);
 expect(remoteExecutionLeaseMegabytesV1({megabytes:0,needClass:"test-file"},fast,learned)).toBe(learned!);
 expect(remoteExecutionLeaseMegabytesV1({megabytes:0,needClass:"test-file"},fast)).toBe(1536);
 expect(remoteExecutionLeaseLearnedV1(path,fast,"typecheck",Date.now())).toBeUndefined();
 let release!:()=>void;
 const verdict=await fleet({megabytes:0,needClass:"test-file",observedMegabytes:()=>300},async()=>{await new Promise<void>(resolve=>{release=resolve;});});
 expect(verdict.admit).toBe(true);
 expect((await status(path,host)).grants.find(grant=>grant.operation==="remote-execution")).toMatchObject({reservedMegabytes:learned,label:"fleet:test-file",admission:{rule:"lent"}});
 release();
 if(verdict.admit)await verdict.finished;
});

test("the load admission judges a job by the same learned need as its grant: the learned 700 MB admits what the 1536 MB default declines, as the oracle says",()=>{
 const total=16384,floor=2048;
 for(const row of fixture.admissions){
  const klass=row.class as RemoteExecutionNeedClassV1,report=remoteExecutionNeedReportV1({withheld:[],floorMegabytes:floor,host:{availableMegabytes:floor+row.room,swapOutMegabytesPerSecond:0},warden:null,nowMs:0,staleMilliseconds:1,...row.learned===null?{}:{learned:{[klass]:row.learned}}});
  const input=remoteExecutionNeedInputV1(klass,report,{totalMegabytes:total,pressure:"normal"});
  expect(input.need,JSON.stringify(row)).toBe(row.need);
  expect(input.need,JSON.stringify(row)).toBe(remoteExecutionLeaseMegabytesV1({megabytes:0,needClass:klass},policy,row.learned??undefined));
  expect<string>(decideRemoteExecutionNeedV1(input).verdict,JSON.stringify(row)).toBe(row.verdict);
 }
 const learned=fixture.admissions.find(row=>row.class==="test-file"&&row.learned===700&&row.room===1500)!,flat=fixture.admissions.find(row=>row.class==="test-file"&&row.learned===null&&row.room===1500)!;
 expect([learned.verdict,flat.verdict]).toEqual(["admit","refuse"]);
});

test("the published ledger room is the largest size the lease decision itself admits, as a linear scan over every step finds it, and names what refuses the next one",()=>{
 const nowMs=Date.now(),{declared,ledger:{stepMegabytes}}=REMOTE_EXECUTION_NEED_POLICY_V1;
 const grant=(id:string,operation:string,priority:"interactive"|"lent",reservedMegabytes:number,observedMegabytes:number|null,pid:number)=>({id,operation,priority,jobs:1,cpu:1,reservedMegabytes,observedMegabytes,admittedAtMs:nowMs-3_600_000,pid,startMs:1,bootAtMs:0,...operation==="remote-execution"?{retainReservation:true}:{}});
 const waiter=(id:string,fixedMegabytes:number)=>({request:{id,operation:"cargo",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:nowMs-1000,pid:1,startMs:1});
 const worlds=[hostOf(3400),hostOf(5000),hostOf(6200),hostOf(8000),hostOf(12000),hostOf(16000),hostOf(9000,"warn"),hostOf(9000,"critical")].flatMap(host=>[
  {host,grants:[],waiters:[]},
  {host,grants:[grant("local","build","interactive",3000,1000,1)],waiters:[]},
  {host,grants:[grant("lease","remote-execution","lent",2048,900,process.pid)],waiters:[]},
  {host,grants:[],waiters:[waiter("first",6000),waiter("second",3000),waiter("third",3000)]},
 ] as unknown as RemoteExecutionHostViewV1[]);
 const rooms=worlds.map(view=>{
  let expected=0,limit="none";
  const scanned={...view,grants:view.grants.map(row=>row.pid===process.pid?{...row,reservedMegabytes:row.observedMegabytes!}:row)};
  for(let megabytes=declared.minimumMegabytes;megabytes<=declared.maximumMegabytes;megabytes+=stepMegabytes){
   const answer=admitRemoteExecutionActionV1({view:scanned,running:0,concurrency:1,nowMs,policy,megabytes,held:[]});
   if(answer.admit)expected=megabytes;else{limit=answer.reason;break;}
  }
  expect(remoteExecutionLeaseRoomV1(view,policy,nowMs,process.pid),JSON.stringify([view.host.availableMegabytes,view.host.pressure,view.grants.length,view.waiters.length])).toEqual({roomMegabytes:expected,limit});
  return expected;
 });
 expect(rooms.some(room=>room>0&&room<1536),"a machine with less room than the default of a test file still lends that room").toBe(true);
 expect(new Set(rooms).size).toBeGreaterThan(4);
});

test("a load report carries the ledger room and the learned peak of a class through its closed schema",()=>{
 const host=hostOf(6000),view={host,grants:[],waiters:[]} as RemoteExecutionHostViewV1,ledger=remoteExecutionLeaseRoomV1(view,policy,Date.now());
 const need=remoteExecutionNeedReportV1({withheld:[],floorMegabytes:hostFloorMegabytesV1(policy,host),host,warden:null,nowMs:0,staleMilliseconds:1,learned:{"test-file":700},ledger});
 const report=buildRemoteExecutionLoadReportV1({origin:"g1-m13",identity:{key:"macos-arm64-none",os:"macos",arch:"arm64",toolchain:null,target:null},view,worker:{state:"idle",concurrency:4,running:0,sandbox:"isolated-root",confinement:"none",network:"unenforced"},counters:{unit:{localHit:0,remoteHit:0,miss:0,stored:0},offload:{out:0,refused:0,fellBack:0}},nowMs:Date.now(),need});
 expect(report.need).toMatchObject({learned:{"test-file":700},ledger});
 const verdict=(declared?:number)=>decideRemoteExecutionNeedV1(remoteExecutionNeedInputV1("test-file",report.need!,{totalMegabytes:16384,pressure:"normal"},0,declared)).verdict;
 expect(verdict()).toBe("admit");
 expect(verdict(ledger.roomMegabytes)).toBe("admit");
 expect(verdict(ledger.roomMegabytes+1)).toBe("refuse");
});

test("a machine whose ledger has more room than any lent job may ask for publishes the largest declared need, and the closed load report accepts it",()=>{
 const host={...hostOf(60000),totalMegabytes:65536},view={host,grants:[],waiters:[]} as RemoteExecutionHostViewV1,ledger=remoteExecutionLeaseRoomV1(view,policy,Date.now()),{maximumMegabytes}=REMOTE_EXECUTION_NEED_POLICY_V1.declared;
 expect(ledger).toEqual({roomMegabytes:maximumMegabytes,limit:"none"});
 expect(protocol.definitions.NeedReport.properties.ledger.properties.roomMegabytes.maximum).toBe(maximumMegabytes);
 const need=remoteExecutionNeedReportV1({withheld:[],floorMegabytes:3276,host,warden:null,nowMs:0,staleMilliseconds:1,learned:{},ledger});
 const report=buildRemoteExecutionLoadReportV1({origin:"g1-m13",identity:{key:"macos-arm64-none",os:"macos",arch:"arm64",toolchain:null,target:null},view,worker:{state:"idle",concurrency:4,running:0,sandbox:"isolated-root",confinement:"none",network:"unenforced"},counters:{unit:{localHit:0,remoteHit:0,miss:0,stored:0},offload:{out:0,refused:0,fellBack:0}},nowMs:Date.now(),need});
 expect(report.need).toMatchObject({ledger});
});

test("a ledger that another process writes for a moment never costs the job, one that stays taken refuses it after the declared pauses, and a waiting local request refuses it at once",async()=>{
 const host=hostOf(12000),task={megabytes:512,observedMegabytes:()=>0},pauses=REMOTE_EXECUTION_NEED_POLICY_V1.ledger.busyRetryMilliseconds,whole=pauses.reduce((sum,row)=>sum+row,0);
 const taken=(path:string)=>{const lock=join(path,ledgerSchema.const.writerDirectory);mkdirSync(lock,{recursive:true});writeFileSync(join(lock,ledgerSchema.const.writerOwnerFile),`${process.pid}:${Date.now()}:held`);return()=>rmSync(lock,{recursive:true,force:true});};
 const brief=directory(),free=taken(brief);setTimeout(free,pauses[0]!+pauses[1]!/2);
 let ran=0;
 const admitted=await lease(brief,host)(task,async()=>{ran++;});
 expect(admitted.admit).toBe(true);
 if(admitted.admit)await admitted.finished;
 expect(ran).toBe(1);
 const long=directory(),release=taken(long);let started=performance.now();
 expect(await lease(long,host)(task,async()=>{ran++;})).toEqual({admit:false,reason:"queue-order"});
 expect(performance.now()-started).toBeGreaterThanOrEqual(whole-5);
 release();
 const queued=directory(),held=taken(queued),waiter={request:{id:"local",operation:"cargo",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:9000,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:Date.now()-5000,pid:process.pid,startMs:0};
 const view=async()=>({host:{...hostOf(9000),atMs:Date.now()},grants:[],waiters:[waiter]}) as unknown as RemoteExecutionHostViewV1;
 started=performance.now();
 expect(await createRemoteExecutionLeaseV1({directory:queued,policy,environment:{SEMIO_HOST_CAPACITY_DIRECTORY:queued},simulated:true,view,now:Date.now,control})(task,async()=>{ran++;})).toMatchObject({admit:false,reason:"queue-order"});
 expect(performance.now()-started).toBeLessThan(whole);
 held();
 expect(ran).toBe(1);
});
