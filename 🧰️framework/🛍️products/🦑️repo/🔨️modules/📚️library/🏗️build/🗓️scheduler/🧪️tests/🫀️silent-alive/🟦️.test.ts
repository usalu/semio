import Ajv from "ajv";
import scenarioSchema from "./🔣️schema.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};
import {expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {requirePinnedTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {HOST_LIVENESS_POLICY_V1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🫀️liveness/🟦️.ts";
import {SCHEDULER_POLICY_V1,applySchedulerEventV1,decideSubmitV1,decideTickV1,emptySchedulerStateV1,liveSilenceBoundMsV1,type JobRequestV1,type SchedulerOwnerStateV1,type SchedulerStateV1} from "../../🟦️.ts";
import {defaultSchedulerHostV1,schedulerOwnerStateV1,schedulerPidNamespaceV1} from "../../💾️store/🟦️.ts";

/** 🫀️ Contract: a runner whose process is alive is never declared lost for being silent before the load-scaled silence bound, a runner whose process is gone is lost within the dead-owner grace, whatever the load; the verdict equals an independent Python model.
 * @see ./🐍️.py */
const policy=SCHEDULER_POLICY_V1,oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url)),grace=HOST_LIVENESS_POLICY_V1.deadOwnerGraceMilliseconds;
const request:JobRequestV1={id:"t1",agent:"a",workspace:"w",class:"compile",priority:"agent",depth:0,key:"k",estimate:{class:"phase:compile",floorMegabytes:0,learnedPeakMegabytes:20,limitMegabytes:20},process:{pid:424242,start:"s1"}};
const running=():SchedulerStateV1=>{
 const state=emptySchedulerStateV1(),host={budgetMegabytes:10000};
 for(const event of decideSubmitV1(policy,state,request,0).events)applySchedulerEventV1(policy,state,event);
 for(const event of decideTickV1(policy,state,0,host))applySchedulerEventV1(policy,state,event);
 return state;
};
const lost=(age:number,owner:SchedulerOwnerStateV1|undefined,load?:number,awake?:number)=>decideTickV1(policy,running(),age,{budgetMegabytes:10000,...awake===undefined?{}:{awakeSinceMs:age-awake},...owner===undefined?{}:{ownerOf:()=>owner},...load===undefined?{}:{loadPerCore:()=>load}}).some(event=>event.type==="lost");
let seed=1204;const next=(limit:number)=>{seed=(seed*1103515245+12345)%2147483648;return Math.floor(seed/2147483648*limit);};
const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch{return false;}};

test("the lost verdict of 600 generated cases equals the Python model, and so does the silence bound",()=>{
 const owners:(SchedulerOwnerStateV1|null)[]=["gone","queued","alive","stopped",null],loads:(number|null)[]=[null,0,0.4,1,1.5,4.5,9,40];
 const cases=Array.from({length:600},()=>({age:next(2_000_000),owner:owners[next(5)]!,load:loads[next(8)]!,timeout:policy.heartbeatTimeoutMs,live:policy.liveSilenceMs,grace,stopped:policy.stoppedSilenceMs}));
 const result=spawnSync(requirePinnedTestToolV1("python"),["-I",oracle],{input:JSON.stringify({cases}),encoding:"utf8",maxBuffer:1<<26});
 expect(result.status,result.stderr).toBe(0);
 const answers=JSON.parse(result.stdout) as {lost:boolean;bound:number}[];
 cases.forEach((row,index)=>{
  expect(lost(row.age,row.owner??undefined,row.load??undefined),JSON.stringify(row)).toBe(answers[index]!.lost);
  expect(liveSilenceBoundMsV1(policy,row.load??undefined)).toBe(answers[index]!.bound);
 });
});

test("a runner silent for minutes at load 4.5 per core is not lost while its process lives, and is lost within seconds once its process is gone",()=>{
 const load=4.5,silent=300_000;
 expect(silent).toBeGreaterThan(policy.heartbeatTimeoutMs);
 expect(lost(silent,"alive",load)).toBe(false);
 expect(lost(silent,"alive")).toBe(false);
 expect(lost(silent,"gone",load)).toBe(true);
 expect(lost(grace-1,"gone",load)).toBe(false);
 expect(lost(grace,"gone",load)).toBe(true);
 expect(grace).toBeLessThan(policy.heartbeatTimeoutMs/10);
 expect(lost(policy.liveSilenceMs,"alive",load)).toBe(true);
});

test("the silence bound grows with the load per core, starts at the heartbeat timeout on an idle host and never passes liveSilenceMs",()=>{
 expect(liveSilenceBoundMsV1(policy,0)).toBe(policy.heartbeatTimeoutMs);
 expect(liveSilenceBoundMsV1(policy,1)).toBe(3*policy.heartbeatTimeoutMs);
 expect(liveSilenceBoundMsV1(policy,2)).toBe(5*policy.heartbeatTimeoutMs);
 expect(liveSilenceBoundMsV1(policy,1000)).toBe(policy.liveSilenceMs);
 expect(liveSilenceBoundMsV1(policy,undefined)).toBe(policy.liveSilenceMs);
 expect(liveSilenceBoundMsV1(policy,Number.NaN)).toBe(policy.liveSilenceMs);
 expect(lost(policy.heartbeatTimeoutMs,"alive",0)).toBe(true);
 expect(lost(policy.heartbeatTimeoutMs-1,"alive",0)).toBe(false);
});

test("a real child process is alive for the store while it runs and gone once it ended, and the host reads its load per core",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"silent-alive-")),child=spawn(process.execPath,["-e","setTimeout(()=>{},60000)"],{stdio:"ignore"});
 try{
  const pid=child.pid!,owner=schedulerOwnerStateV1(directory,()=>"");
  expect(alive(pid)).toBe(true);
  expect(owner({pid,pidNamespace:schedulerPidNamespaceV1()})).toBe("alive");
  expect(lost(300_000,owner({pid,pidNamespace:schedulerPidNamespaceV1()}),4.5)).toBe(false);
  const ended=new Promise<void>(resolve=>child.once("exit",()=>resolve()));
  child.kill("SIGKILL");await ended;
  expect(owner({pid,pidNamespace:schedulerPidNamespaceV1()})).toBe("gone");
  expect(lost(grace,owner({pid,pidNamespace:schedulerPidNamespaceV1()}),4.5)).toBe(true);
  const load=defaultSchedulerHostV1().loadPerCore?.();
  if(process.platform==="win32")expect(load).toBeUndefined();else expect(Number.isFinite(load)&&load!>=0).toBe(true);
 }finally{child.kill("SIGKILL");rmSync(directory,{recursive:true,force:true});}
});


test("foreign and unproven Linux PIDs expire by heartbeat without impersonating a local process",()=>{
 if(process.platform!=="linux")return;
 const directory=mkdtempSync(join(tmpdir(),"silent-foreign-"));
 try{
  const local=schedulerPidNamespaceV1();
  expect(local).toBeDefined();
  const foreign=local==="1"?"2":"1";
  const owner=schedulerOwnerStateV1(directory);
  expect(owner({pid:process.pid,pidNamespace:local})).toBe("alive");
  expect(owner({pid:process.pid,pidNamespace:foreign})).toBeUndefined();
  expect(owner({pid:process.pid})).toBeUndefined();
  expect(owner({pid:4294967295,pidNamespace:foreign})).toBeUndefined();
  expect(lost(grace,owner({pid:process.pid,pidNamespace:foreign}),0)).toBe(false);
  expect(lost(policy.heartbeatTimeoutMs,owner({pid:process.pid,pidNamespace:foreign}),0)).toBe(true);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("shared native and TypeScript liveness scenarios match the Python oracle",()=>{
 expect(new Ajv().validate(scenarioSchema,cases)).toBe(true);
 const result=spawnSync(requirePinnedTestToolV1("python"),["-I",oracle],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 const answers=JSON.parse(result.stdout) as {lost:boolean}[];
 cases.cases.forEach((row,index)=>{
  expect(row.timeout).toBe(policy.heartbeatTimeoutMs);expect(row.live).toBe(policy.liveSilenceMs);expect(row.grace).toBe(grace);
  expect(lost(row.age,row.owner as SchedulerOwnerStateV1|null??undefined,row.load??undefined,(row as {awake?:number|null}).awake??undefined)).toBe(row.lost);
  expect(answers[index]!.lost).toBe(row.lost);
 });
});

test("a host that slept for 53 minutes does not lose its healthy runner: the silence counts from the wake, and a runner silent or gone after the wake is still lost",()=>{
 const slept=53*60_000;
 expect(lost(slept,"alive",1)).toBe(true);
 expect(lost(slept,"alive",1,1000)).toBe(false);
 expect(lost(slept,"alive",0,policy.heartbeatTimeoutMs)).toBe(true);
 expect(lost(slept,"gone",1,grace-1)).toBe(false);
 expect(lost(slept,"gone",1,grace)).toBe(true);
});

test("a runner the kernel reports as stopped is never lost for its silence without any Warden receipt, and a real SIGSTOPped child reads as stopped",async()=>{
 expect(lost(policy.liveSilenceMs*2,"stopped",1)).toBe(false);
 expect(lost(policy.stoppedSilenceMs-1,"stopped",1)).toBe(false);
 expect(lost(policy.stoppedSilenceMs,"stopped",1)).toBe(true);
 if(process.platform==="win32")return;
 const directory=mkdtempSync(join(tmpdir(),"silent-stopped-")),child=spawn(process.execPath,["-e","setTimeout(()=>{},60000)"],{stdio:"ignore"});
 try{
  const pid=child.pid!,owner=schedulerOwnerStateV1(directory,()=>"",Date.now,0);
  expect(owner({pid,pidNamespace:schedulerPidNamespaceV1()})).toBe("alive");
  process.kill(pid,"SIGSTOP");
  const until=Date.now()+5000;while(owner({pid,pidNamespace:schedulerPidNamespaceV1()})!=="stopped"&&Date.now()<until)await new Promise(resolve=>setTimeout(resolve,50));
  expect(owner({pid,pidNamespace:schedulerPidNamespaceV1()})).toBe("stopped");
  expect(lost(policy.liveSilenceMs*2,owner({pid,pidNamespace:schedulerPidNamespaceV1()}),4.5)).toBe(false);
  process.kill(pid,"SIGCONT");
 }finally{child.kill("SIGKILL");rmSync(directory,{recursive:true,force:true});}
});
