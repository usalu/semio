import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {ownProcessIdentityV1} from "../../../../🔖️identity/🟦️.ts";
import {spawn,spawnSync} from "node:child_process";
import {existsSync,mkdirSync,statSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {setTimeout as sleep} from "node:timers/promises";
import {enterScriptProcessWaitV1,liveChildPidsV1} from "../../../../🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import {attachHostCapacityProcessV1,hostCapacityNotAdmittedV1,bindHostCapacityWaitMarkerV1,hostCapacityDirectoryV1,hostTreeWaitsV1,processChildrenTableV1,processStartV1,readHostCapacityWaitMarkersV1,newHostCapacityIdV1,readHostCapacityPolicyV1,readHostCapacityStatusV1,takeHostLockV1,withHostCapacityV1,type HostCapacityOptionsV1,type HostSampleV1} from "../../🟦️.ts";
import {holderStartV1,readWaiters,requesterOfV1} from "../../🎫️gate/📖️status/🟦️.ts";
import {hostRampSlotsV1} from "../../📏️decision/🟦️.ts";
import decisionFixture from "../🧫️fixtures/🔣️.json";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {manualHostScheduleV1} from "../⏱️manual-schedule/🟦️.ts";
import requesterFixture from "./requester.json" with {type:"json"};

const base=readHostCapacityPolicyV1(decisionFixture.policy),policy=readHostCapacityPolicyV1({...decisionFixture.policy,load:{...decisionFixture.policy.load,overrideAfterMilliseconds:150},wait:{...decisionFixture.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
const entries=(directory:string,folder:string):number=>{try{return readdirSync(join(directory,folder)).filter(name=>name.endsWith(".json")).length;}catch{return 0;}};
const until=async(condition:()=>boolean,milliseconds=20000):Promise<void>=>{const limit=Date.now()+milliseconds;while(!condition()){if(Date.now()>limit)throw Error("condition not reached");await sleep(5);}};
const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"hc-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const host=(over:Partial<HostSampleV1>={}):HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:10,...over});
const sampler=(current:()=>Partial<HostSampleV1>)=>async()=>({host:host({...current()}),swappedOutMegabytes:0});
const control=(signal=new AbortController().signal,remaining:()=>number|null=()=>null)=>{const published:unknown[]=[];return {published,value:{signal,remainingMilliseconds:remaining,publish:async(row:unknown)=>{published.push(row);},yieldContinuation:async()=>undefined}};};
const request=(over:object={})=>({id:newHostCapacityIdV1(),operation:"run",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:8000,perJobMegabytes:0,cpuPerJob:1,...over});
const options=(directory:string,over:Partial<HostCapacityOptionsV1>={}):HostCapacityOptionsV1=>({directory,policy,request:request(),control:control().value,environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:sampler(()=>({})),...over});

test("Requests that do not fit together run one after the other in arrival order and the machine never holds more than its budget",async()=>{
 const directory=fresh(),order:string[]=[];let running=0,peak=0;
 const jobs=[0,1,2,3].map(async index=>{await sleep(index*15);return withHostCapacityV1(options(directory),async handle=>{running++;peak=Math.max(peak,running);order.push(handle.id);await sleep(40);running--;});});
 const ids=await Promise.all(jobs).then(()=>order);
 expect(peak).toBe(1);
 expect(ids.length).toBe(4);
 expect(readdirSync(join(directory,"grants"))).toEqual([]);
 expect(readdirSync(join(directory,"queue"))).toEqual([]);
},30000);

test("A lock that a stale-lock breaker removes between creation and the owner write is lost without a crash, and the lock of a dead owner is broken once and then taken",()=>{
 const directory=fresh(),lock=join(directory,"lock");
 expect(takeHostLockV1(directory,Date.now(),base,process.pid,()=>rmSync(lock,{recursive:true,force:true}))).toBe(false);
 expect(takeHostLockV1(directory,Date.now(),base,process.pid)).toBe(true);
 expect(readFileSync(join(lock,"owner"),"utf8")).toMatch(new RegExp("^"+process.pid+":\\d+:[A-Za-z0-9_-]{22}$"));
 expect(takeHostLockV1(directory,Date.now(),base,process.pid)).toBe(false);
 expect(existsSync(lock)).toBe(true);
 rmSync(lock,{recursive:true,force:true});
 const dead=spawnSync(process.execPath,["-e","0"]).pid;
 mkdirSync(lock);writeFileSync(join(lock,"owner"),`${dead}:${Date.now()}:${newHostCapacityIdV1()}`);
 expect(takeHostLockV1(directory,Date.now(),base,process.pid)).toBe(false);
 expect(existsSync(lock)).toBe(false);
 expect(takeHostLockV1(directory,Date.now(),base,process.pid)).toBe(true);
});

test("Two requests that fit together run together and a third waits for one of them",async()=>{
 const directory=fresh();let running=0,peak=0;
 await Promise.all([0,1,2].map(async index=>{await sleep(index*15);return withHostCapacityV1(options(directory,{request:request({fixedMegabytes:5000})}),async()=>{running++;peak=Math.max(peak,running);await sleep(120);running--;});}));
 expect(peak).toBe(2);
},30000);

test("Waiting reports progress lines in English and German and publishes to the caller control",async()=>{
 const directory=fresh(),english:string[]=[],german:string[]=[],holder=control(),waiting=control();
 let release!:()=>void;const hold=new Promise<void>(resolve=>{release=resolve;});
 const first=withHostCapacityV1(options(directory,{control:holder.value}),async()=>hold);
 await until(()=>entries(directory,"grants")===1);
 const second=withHostCapacityV1(options(directory,{control:waiting.value,write:line=>english.push(line),environment:{LANG:"en_US.UTF-8"}}),async()=>undefined);
 const third=withHostCapacityV1(options(directory,{write:line=>german.push(line),environment:{LANG:"de_DE.UTF-8"}}),async()=>undefined);
 await until(()=>english.some(line=>/waiting \d+s for run/u.test(line))&&german.some(line=>/wartet seit \d+ s auf run/u.test(line))&&waiting.published.length>0);release();await Promise.all([first,second,third]);
 expect(english.some(line=>/^\[capacity\] waiting \d+s for run: (?:an earlier request has priority for the next reservation|not enough free memory)/u.test(line))).toBe(true);
 expect(english.at(-1)).toMatch(/^\[capacity\] admitted run: 1 job\(s\), 8000 MB reserved/u);
 expect(german.some(line=>/^\[capacity\] wartet seit \d+ s auf run: (?:eine frühere Anfrage hat Vorrang bei der nächsten Reservierung|nicht genug freier Speicher)/u.test(line))).toBe(true);
 expect(german.at(-1)).toMatch(/^\[capacity\] zugelassen run: 1 Job\(s\), 8000 MB reserviert/u);
 expect(waiting.published.length).toBeGreaterThan(0);
 expect(waiting.published[0]).toMatchObject({resource:"semio.host.capacity/v1",mode:"shared"});
},30000);

test("Cancelling a waiting request removes it from the queue, rejects with the caller's reason and leaves the holder alone",async()=>{
 const directory=fresh();let release!:()=>void;const hold=new Promise<void>(resolve=>{release=resolve;});
 const first=withHostCapacityV1(options(directory),async()=>hold);
 await sleep(60);
 const controller=new AbortController(),waiting=withHostCapacityV1(options(directory,{control:control(controller.signal).value}),async()=>"never");
 await sleep(80);
 expect(readdirSync(join(directory,"queue")).length).toBe(1);
 controller.abort(Error("stop waiting"));
 await expect(waiting).rejects.toThrow("stop waiting");
 expect(readdirSync(join(directory,"queue")).length).toBe(0);
 expect(readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json")).length).toBe(1);
 release();await first;
 expect(readdirSync(join(directory,"grants"))).toEqual([]);
},30000);

test("An immediate request is admitted at once when there is room and, when the machine is full, refuses without ever queueing or disturbing the holder",async()=>{
 const directory=fresh();let release!:()=>void;const hold=new Promise<void>(resolve=>{release=resolve;});
 expect(await withHostCapacityV1(options(directory,{immediate:true}),async handle=>handle.reservedMegabytes)).toBeGreaterThan(0);
 const first=withHostCapacityV1(options(directory),async()=>hold);
 await sleep(60);
 const started=Date.now(),refusal=await withHostCapacityV1(options(directory,{immediate:true}),async()=>"never").then(()=>undefined,error=>error as Error);
 expect(refusal).toBeDefined();
 expect(hostCapacityNotAdmittedV1(refusal)).toBe(true);
 expect(refusal!.message).toContain("not free at once");
 expect(Date.now()-started).toBeLessThan(5000);
 expect(readdirSync(join(directory,"queue"))).toEqual([]);
 expect(readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json")).length).toBe(1);
 const german=await withHostCapacityV1(options(directory,{immediate:true,environment:{LANG:"de_DE.UTF-8",SEMIO_LANGUAGE:"de"}}),async()=>"never").then(()=>undefined,error=>error as Error);
 expect(german?.message).toContain("nicht sofort frei");
 expect(hostCapacityNotAdmittedV1(new Error("other"))).toBe(false);
 release();await first;
 expect(readdirSync(join(directory,"grants"))).toEqual([]);
},30000);

test("An exhausted caller deadline stops the wait",async()=>{
 const directory=fresh();let release!:()=>void;const hold=new Promise<void>(resolve=>{release=resolve;});
 const first=withHostCapacityV1(options(directory),async()=>hold);
 await sleep(60);
 const started=Date.now();
 await expect(withHostCapacityV1(options(directory,{control:control(new AbortController().signal,()=>150-(Date.now()-started)).value}),async()=>"never")).rejects.toThrow("deadline exhausted");
 release();await first;
});

test("A failing body still gives its reservation back",async()=>{
 const directory=fresh();
 await expect(withHostCapacityV1(options(directory),async()=>{throw Error("body failed");})).rejects.toThrow("body failed");
 expect(readdirSync(join(directory,"grants"))).toEqual([]);
 await withHostCapacityV1(options(directory),async()=>undefined);
});

test("A grant of a dead process is reclaimed instead of blocking the machine",async()=>{
 const directory=fresh(),dead=spawnSync(process.execPath,["--eval","process.exit(0)"]),id=newHostCapacityIdV1();
 mkdirSync(join(directory,"grants"),{recursive:true});
 const bootAt=Math.round((Date.now()-require("node:os").uptime()*1000)/1000)*1000;
 writeFileSync(join(directory,"grants",`${id}.format`),JSON.stringify({format:schema.definitions.Protocol.const.grantFormat}));writeFileSync(join(directory,"grants",`${id}.json`),JSON.stringify({id,operation:"run",jobs:1,cpu:1,reservedMegabytes:13000,admittedAtMs:Date.now(),observedMegabytes:null,priority:"interactive",pid:dead.pid,startMs:Date.now()-60000,bootAtMs:bootAt}));
 const started=Date.now();
 await withHostCapacityV1(options(directory),async()=>undefined);
 expect(Date.now()-started).toBeLessThan(2000);
 expect(existsSync(join(directory,"grants",`${id}.json`))).toBe(false);
});

test("A grant from before a reboot is reclaimed even when its pid is alive again",async()=>{
 const directory=fresh(),id=newHostCapacityIdV1();
 mkdirSync(join(directory,"grants"),{recursive:true});
 writeFileSync(join(directory,"grants",`${id}.format`),JSON.stringify({format:schema.definitions.Protocol.const.grantFormat}));writeFileSync(join(directory,"grants",`${id}.json`),JSON.stringify({id,operation:"run",jobs:1,cpu:1,reservedMegabytes:13000,admittedAtMs:1,observedMegabytes:null,priority:"interactive",pid:process.pid,startMs:ownProcessIdentityV1().startMs,bootAtMs:1000}));
 await withHostCapacityV1(options(directory),async()=>undefined);
 expect(existsSync(join(directory,"grants",`${id}.json`))).toBe(false);
});

test("Status excludes a stale grant and leaves its file for admission to reclaim",async()=>{
 const directory=fresh(),id=newHostCapacityIdV1(),path=join(directory,"grants",`${id}.json`);
 mkdirSync(join(directory,"grants"),{recursive:true});
 writeFileSync(path,JSON.stringify({id,operation:"run",jobs:1,cpu:1,reservedMegabytes:13000,admittedAtMs:1,observedMegabytes:null,priority:"interactive",pid:process.pid,startMs:ownProcessIdentityV1().startMs,bootAtMs:1000}));
 expect((await readHostCapacityStatusV1(options(directory))).grants).toEqual([]);
 expect(existsSync(path)).toBe(true);
 await withHostCapacityV1(options(directory),async()=>undefined);
 expect(existsSync(path)).toBe(false);
});

test("A stale waiter cannot exhaust the queue before admission reclaims it",async()=>{
 const directory=fresh(),stale=request(),path=join(directory,"queue",`${stale.id}.json`);
 const dead=spawnSync(process.execPath,["--eval","0"]),small=readHostCapacityPolicyV1({...policy,wait:{...policy.wait,maximumWaiters:1}});
 expect(dead.status).toBe(0);
 mkdirSync(join(directory,"queue"),{recursive:true});
 writeFileSync(path,JSON.stringify({request:stale,arrivedAtMs:Date.now(),pid:dead.pid,startMs:Date.now()-60000}));
 await expect(withHostCapacityV1(options(directory,{policy:small}),async()=>"admitted")).resolves.toBe("admitted");
 expect(existsSync(path)).toBe(false);
});

test.skipIf(process.platform!=="win32")("Admission ignores a stale grant held open without Windows delete sharing",async()=>{
 const directory=fresh(),id=newHostCapacityIdV1(),path=join(directory,"grants",`${id}.json`);
 mkdirSync(join(directory,"grants"),{recursive:true});
 writeFileSync(path,JSON.stringify({id,operation:"run",jobs:1,cpu:1,reservedMegabytes:13000,admittedAtMs:1,observedMegabytes:null,priority:"interactive",pid:process.pid,startMs:ownProcessIdentityV1().startMs,bootAtMs:1000}));
 const powershell=String.raw`$file=[IO.File]::Open($env:SEMIO_CAPACITY_TEST_RECORD,'Open','Read','ReadWrite'); try { [Console]::WriteLine('held'); [Console]::Out.Flush(); [Console]::ReadLine() | Out-Null } finally { $file.Dispose() }`;
 const reader=Bun.spawn(["powershell.exe","-NoProfile","-NonInteractive","-Command",powershell],{
  env:{...process.env,SEMIO_CAPACITY_TEST_RECORD:path},stdin:"pipe",stdout:"pipe",stderr:"inherit",
 });
 try{
  const ready=await reader.stdout.getReader().read();
  expect(Buffer.from(ready.value??[]).toString()).toContain("held");
  await withHostCapacityV1(options(directory),async()=>undefined);
  expect(existsSync(path)).toBe(true);
 }finally{
  reader.stdin.end();
  await reader.exited;
 }
 await withHostCapacityV1(options(directory),async()=>undefined);
 expect(existsSync(path)).toBe(false);
},20000);

test("A child inside a grant inherits it without queueing even when the machine is full",async()=>{
 const directory=fresh();let seen:unknown;
 await withHostCapacityV1(options(directory,{request:request({fixedMegabytes:13000})}),async outer=>{
  expect(outer.environment.SEMIO_HOST_CAPACITY_GRANT).toBe(outer.id);
  const inner=await withHostCapacityV1(options(directory,{environment:{LANG:"en_US.UTF-8",...outer.environment},request:request({fixedMegabytes:13000})}),async handle=>handle);
  seen=inner;expect(inner).toMatchObject({inherited:true,id:outer.id,jobs:outer.jobs});
 });
 expect(seen).toBeDefined();
 expect(readdirSync(join(directory,"queue"))).toEqual([]);
});

test("A process started outside the owner's tree (a build server) is attached to the grant, counted by the heartbeat and learned with the run, and its record goes with the grant",async()=>{
 const directory=fresh(),runs:{peakMegabytes:number}[]=[],trees:Record<number,number>={[process.pid]:1000,777:600,778:50};
 await withHostCapacityV1(options(directory,{observe:async pid=>trees[pid]??null,learn:run=>{runs.push(run);}}),async handle=>{
  const environment={...handle.environment,SEMIO_HOST_CAPACITY_DIRECTORY:directory};
  expect(attachHostCapacityProcessV1({},777),"no grant in the environment: nothing to attach to").toBe(false);
  expect(attachHostCapacityProcessV1(environment,777)).toBe(true);expect(attachHostCapacityProcessV1(environment,777)).toBe(true);expect(attachHostCapacityProcessV1(environment,778)).toBe(true);expect(attachHostCapacityProcessV1(environment,0)).toBe(false);
  expect(readFileSync(join(directory,"grants",`${handle.id}.attached`),"utf8")).toBe("777\n778\n");
  await sleep(150);
  expect(JSON.parse(readFileSync(join(directory,"grants",`${handle.id}.json`),"utf8")).observedMegabytes,"own tree 1000 + attached 600 + 50").toBe(1650);
  const status=await readHostCapacityStatusV1({directory,policy,control:control().value,sample:sampler(()=>({}))});expect(status.grants.length,"the attached record is not a grant").toBe(1);
  trees[777]=-1;delete trees[778];await sleep(100);
 });
 expect(readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".attached"))).toEqual([]);expect(runs.length).toBe(1);expect(runs[0]!.peakMegabytes).toBe(1650);
});

test("The governor can be switched off explicitly or by policy and says so",async()=>{
 const directory=fresh(),lines:string[]=[];
 await withHostCapacityV1(options(directory,{environment:{LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY:"off"},write:line=>lines.push(line),sample:async()=>{throw Error("must not sample");}}),async handle=>expect(handle).toMatchObject({bypassed:true,reservedMegabytes:0}));
 expect(lines[0]).toContain("SEMIO_HOST_CAPACITY=off");
 await withHostCapacityV1(options(directory,{policy:{...policy,enabled:false}}),async handle=>expect(handle.bypassed).toBe(true));
});

test("The heartbeat records what the owner's process tree holds",async()=>{
 const directory=fresh();
 await withHostCapacityV1(options(directory,{observe:async()=>4321}),async handle=>{
  await sleep(120);
  const row=JSON.parse(readFileSync(join(directory,"grants",`${handle.id}.json`),"utf8"));
  expect(row.observedMegabytes).toBe(4321);
  const status=await readHostCapacityStatusV1({directory,policy,control:control().value,sample:sampler(()=>({}))});
  expect(status.grants.map(grant=>grant.observedMegabytes)).toEqual([4321]);
  expect(status.evaluation.unrealizedMegabytes).toBe(8000-4321);
 });
});

test("Foreign load never makes a request wait: it scales jobs down",async()=>{
 const directory=fresh(),lines:string[]=[],clock=manualHostScheduleV1(),stepped=(over:Partial<HostCapacityOptionsV1>)=>options(directory,{schedule:clock.schedule,now:clock.now,...over});
 const started=clock.now();
 await clock.drive(withHostCapacityV1(stepped({sample:sampler(()=>({load:33})),write:line=>lines.push(line),request:request({fixedMegabytes:5120,cpuPerJob:2})}),async handle=>expect(handle).toMatchObject({jobs:1,reservedMegabytes:5120})));
 expect(clock.now()-started).toBeLessThan(140);
 expect(lines.at(-1)).toMatch(/^\[capacity\] admitted run: 1 job\(s\), 5120 MB reserved/u);
});

test("Foreign load: a request wider than the core ceiling still overrides when nothing of ours runs",async()=>{
 const directory=fresh(),lines:string[]=[],clock=manualHostScheduleV1(),stepped=(over:Partial<HostCapacityOptionsV1>)=>options(directory,{schedule:clock.schedule,now:clock.now,...over});
 const wide=clock.now();
 await clock.drive(withHostCapacityV1(stepped({sample:sampler(()=>({load:1})),write:line=>lines.push(line),request:request({cpuPerJob:25})}),async handle=>expect(handle.jobs).toBe(1)));
 expect(clock.now()-wide).toBeGreaterThanOrEqual(140);
 expect(lines.some(line=>line.includes("waiting")&&line.includes("the cores are busy: the processes we observe use them, or our running grants book them"))).toBe(true);
 expect(lines.at(-1)).toMatch(/admitted run after \d+s although the cores are busy: the processes we observe use them, or our running grants book them/u);
});

test("Foreign load: memory pressure at the hard level blocks",async()=>{
 const directory=fresh(),lines:string[]=[],clock=manualHostScheduleV1(),stepped=(over:Partial<HostCapacityOptionsV1>)=>options(directory,{schedule:clock.schedule,now:clock.now,...over});
 const controller=new AbortController();clock.schedule.after(()=>controller.abort(Error("gave up")),250);
 await expect(clock.drive(withHostCapacityV1(stepped({control:control(controller.signal).value,sample:sampler(()=>({pressure:"critical"}))}),async()=>"never"))).rejects.toThrow("gave up");
});

test("Leaked disk images and an exhausted file table hold a request back, say why, and are overridden only when nothing of ours runs",async()=>{
 const directory=fresh(),lines:string[]=[];
 for(const [over,sentence] of [[{attachedImages:40},"too many disk images are attached"],[{openFiles:240000},"the machine has too many open files"]] as const){
  lines.length=0;
  const started=Date.now();
  await withHostCapacityV1(options(directory,{sample:sampler(()=>over),sweepImages:async()=>({total:0,ours:0,leaked:0,foreign:0,detached:0}),write:line=>lines.push(line)}),async handle=>expect(handle.jobs).toBe(1));
  expect(Date.now()-started).toBeGreaterThanOrEqual(140);
  expect(lines.some(line=>line.includes(`waiting`)&&line.includes(sentence)),sentence).toBe(true);
  expect(lines.at(-1),sentence).toContain(`although ${sentence}`);
 }
 let release!:()=>void;const hold=new Promise<void>(resolve=>{release=resolve;});
 const first=withHostCapacityV1(options(directory,{request:request({fixedMegabytes:100})}),async()=>hold);
 await until(()=>entries(directory,"grants")===1);
 const controller=new AbortController(),said:string[]=[],outcome=withHostCapacityV1(options(directory,{control:control(controller.signal).value,sample:sampler(()=>({attachedImages:40})),sweepImages:async()=>({total:0,ours:0,leaked:0,foreign:0,detached:0}),request:request({fixedMegabytes:100}),write:line=>said.push(line)}),async()=>"never").then(()=>undefined,error=>error as Error);
 await until(()=>said.some(line=>line.includes("waiting")&&line.includes("too many disk images are attached")));controller.abort(Error("gave up"));expect((await outcome)?.message).toBe("gave up");
 release();await first;
},30000);

test("A waiter that cannot fit yet does not hold back a smaller one behind it, unless finishing our own grants would admit it and it has waited its patience",async()=>{
 const directory=fresh(),order:string[]=[];let release!:()=>void;const hold=new Promise<void>(resolve=>{release=resolve;});
 const holder=withHostCapacityV1(options(directory),async()=>hold);
 await until(()=>entries(directory,"grants")===1);
 const head=withHostCapacityV1(options(directory,{request:request({fixedMegabytes:13000})}),async()=>{order.push("head");});
 await until(()=>entries(directory,"queue")===1);
 await withHostCapacityV1(options(directory,{request:request({fixedMegabytes:1000})}),async()=>{order.push("small");});
 expect(order).toEqual(["small"]);
 await until(()=>entries(directory,"queue")===1);
 release();await holder;await head;
 expect(order).toEqual(["small","head"]);
 const strict=fresh(),patient={...policy,wait:{...policy.wait,bypassMilliseconds:0}};let free!:()=>void;const kept=new Promise<void>(resolve=>{free=resolve;});
 const first=withHostCapacityV1(options(strict,{policy:patient}),async()=>kept);
 await until(()=>entries(strict,"grants")===1);
 const big=withHostCapacityV1(options(strict,{policy:patient,request:request({fixedMegabytes:13000})}),async()=>"big");
 await until(()=>entries(strict,"queue")===1);
 const controller=new AbortController();
 const small=withHostCapacityV1(options(strict,{policy:patient,control:control(controller.signal).value,request:request({fixedMegabytes:1000})}),async()=>"never");
 await until(()=>entries(strict,"queue")===2);
 controller.abort(Error("gave up"));
 await expect(small).rejects.toThrow("gave up");
 free();await first;await big;
},30000);

test("The directory is per user and shared by every checkout, with an explicit override",()=>{
 expect(hostCapacityDirectoryV1({},"darwin","/Users/x")).toBe(resolve("/Users/x/Library/Caches/semio/host-capacity"));
 expect(hostCapacityDirectoryV1({XDG_CACHE_HOME:"/c"},"linux","/home/x")).toBe(resolve("/c/semio/host-capacity"));
 expect(hostCapacityDirectoryV1({},"linux","/home/x")).toBe(resolve("/home/x/.cache/semio/host-capacity"));
 expect(hostCapacityDirectoryV1({SEMIO_HOST_CAPACITY_DIRECTORY:"/tmp/g"},"darwin","/Users/x")).toBe(resolve("/tmp/g"));
 expect(hostCapacityDirectoryV1({LOCALAPPDATA:"C:\\L"},"win32","C:\\Users\\x")).toBe(resolve("C:\\L","semio","host-capacity"));
});

test("Separate operating-system processes share one budget, a killed holder frees its reservation, and a killed holder or waiter leaves nothing behind",async()=>{
 const directory=fresh(),log=join(directory,"log.jsonl"),moduleUrl=new URL("../../🟦️.ts",import.meta.url).href,hostFile=join(directory,"host.json");
 writeFileSync(hostFile,JSON.stringify(host()));
 const script=join(directory,"child.ts");
 writeFileSync(script,`import {appendFileSync,readFileSync} from "node:fs";
import {setTimeout as sleep} from "node:timers/promises";
import {withHostCapacityV1} from ${JSON.stringify(moduleUrl)};
const [directory,logFile,hostFile,policyText,mode]=process.argv.slice(2);
const policy=JSON.parse(policyText);
const id=process.env.CHILD_ID;
await withHostCapacityV1({directory,policy,request:{id,operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:8000,perJobMegabytes:0,cpuPerJob:1},control:{signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined},environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:{...JSON.parse(readFileSync(hostFile,"utf8")),atMs:Date.now()},swappedOutMegabytes:0})},async()=>{
 appendFileSync(logFile,JSON.stringify({id,event:"start",at:Date.now()})+"\\n");
 await sleep(mode==="hold"?600000:250);
 appendFileSync(logFile,JSON.stringify({id,event:"end",at:Date.now()})+"\\n");
});`);
 const child=(id:string,mode:string)=>spawn(process.execPath,[script,directory,log,hostFile,JSON.stringify(policy),mode],{env:{...process.env,CHILD_ID:id},stdio:"ignore"});
 const ids=[newHostCapacityIdV1(),newHostCapacityIdV1(),newHostCapacityIdV1()],children=ids.map((id,index)=>{const row=child(id,"short");return sleep(0).then(()=>row);});
 const spawned=await Promise.all(children);
 await Promise.all(spawned.map(row=>new Promise(resolve=>row.once("exit",resolve))));
 const events=readFileSync(log,"utf8").trim().split("\n").map(line=>JSON.parse(line)),intervals=ids.map(id=>({start:events.find(row=>row.id===id&&row.event==="start")!.at as number,end:events.find(row=>row.id===id&&row.event==="end")!.at as number})).sort((left,right)=>left.start-right.start);
 for(let index=1;index<intervals.length;index++)expect(intervals[index]!.start,`process ${index} starts after process ${index-1} ends`).toBeGreaterThanOrEqual(intervals[index-1]!.end);
 const holderId=newHostCapacityIdV1(),holder=child(holderId,"hold");
 for(let waited=0;waited<200&&!existsSync(join(directory,"grants",`${holderId}.json`));waited++)await sleep(25);
 expect(existsSync(join(directory,"grants",`${holderId}.json`))).toBe(true);
 const waiterId=newHostCapacityIdV1(),waiter=child(waiterId,"short");
 for(let waited=0;waited<400&&!readdirSync(join(directory,"queue")).some(name=>name.includes(waiterId));waited++)await sleep(25);
 expect(readdirSync(join(directory,"queue")).some(name=>name.includes(waiterId))).toBe(true);
 holder.kill("SIGKILL");
 await new Promise(resolve=>waiter.once("exit",resolve));
 const after=readFileSync(log,"utf8").trim().split("\n").map(line=>JSON.parse(line));
 expect(after.some(row=>row.id===waiterId&&row.event==="end")).toBe(true);
 const sleeper=child(newHostCapacityIdV1(),"hold");
 for(let waited=0;waited<400&&readdirSync(join(directory,"grants")).length<1;waited++)await sleep(25);
 const queued=child(newHostCapacityIdV1(),"short");
 for(let waited=0;waited<400&&readdirSync(join(directory,"queue")).length<1;waited++)await sleep(25);
 expect(readdirSync(join(directory,"queue")).length).toBe(1);
 queued.kill("SIGKILL");sleeper.kill("SIGKILL");
 await sleep(150);
 const status=await readHostCapacityStatusV1({directory,policy,control:control().value,sample:sampler(()=>({}))});
 expect(status.waiters).toEqual([]);
 expect(status.grants).toEqual([]);
},60000);

test("A grant whose process only waits in queues is lent back so a blocked admission gets through, and it ramps again when the process continues",async()=>{
 const directory=fresh();let episode=0,skew=0;
 await withHostCapacityV1(options(directory,{request:request({fixedMegabytes:8000}),observe:async()=>100,waited:()=>episode,children:()=>[],now:()=>Date.now()+skew}),async first=>{
  let second="pending";const waiting=withHostCapacityV1(options(directory,{pid:process.ppid}),async()=>{second="admitted";});
  await sleep(200);expect(second,"while the first grant works, its unrealized ramp keeps the second out").toBe("pending");
  expect(JSON.parse(readFileSync(join(directory,"grants",`${first.id}.json`),"utf8")).lentSinceMs).toBeUndefined();
  episode=40000;await sleep(150);expect(JSON.parse(readFileSync(join(directory,"grants",`${first.id}.json`),"utf8")).lentSinceMs,"a wait that began before the grant does not lend it at once").toBeUndefined();skew=40000;await waiting;expect(second).toBe("admitted");
  const lent=JSON.parse(readFileSync(join(directory,"grants",`${first.id}.json`),"utf8"));expect(typeof lent.lentSinceMs).toBe("number");expect(lent.resumedAtMs).toBeUndefined();
  const during=await readHostCapacityStatusV1({directory,policy,control:control().value,sample:sampler(()=>({}))});expect(during.evaluation.unrealizedMegabytes).toBe(0);
  episode=0;await sleep(150);
  const resumed=JSON.parse(readFileSync(join(directory,"grants",`${first.id}.json`),"utf8"));expect(resumed.lentSinceMs).toBeUndefined();expect(typeof resumed.resumedAtMs).toBe("number");
  const after=await readHostCapacityStatusV1({directory,policy,control:control().value,sample:sampler(()=>({}))});expect(after.evaluation.unrealizedMegabytes).toBe(8000-100);
 });
},30000);

test("A retained grant (a graph plan) whose child is blocked in a declared wait (image attach, lease queue) lends its reservation until the wait ends, then takes it back; a retained grant that is only idle or only queued itself is never lent",async()=>{
 const directory=fresh();let markers=new Map<number,number>(),skew=0;const children=[4242],tree=()=>new Map<number,readonly number[]>([[process.pid,[...children]]]);
 await withHostCapacityV1(options(directory,{request:request({operation:"graph-plan",fixedMegabytes:8000,minimumMegabytes:8000,retainReservation:true}),observe:async()=>100,waited:()=>40000,children:()=>children,tree,markers:()=>markers,now:()=>Date.now()+skew}),async first=>{
  const read=()=>JSON.parse(readFileSync(join(directory,"grants",`${first.id}.json`),"utf8"));
  skew=40000;await sleep(250);expect(read().lentSinceMs,"its own queue wait or an idle child is no declared wait: the reservation stays").toBeUndefined();
  let second="pending";const waiting=withHostCapacityV1(options(directory,{pid:process.ppid}),async()=>{second="admitted";});
  await sleep(200);expect(second).toBe("pending");
  markers=new Map([[4242,Date.now()+skew-30000]]);await waiting;expect(second,"the blocked attach of the child lends the reservation to the queue").toBe("admitted");
  expect(typeof read().lentSinceMs).toBe("number");
  markers=new Map();await sleep(250);
  expect(read().lentSinceMs).toBeUndefined();expect(typeof read().resumedAtMs,"the holder takes its reservation back when the wait ends").toBe("number");
 });
},30000);

test("A waiting process that still has a child process is not lent, one that lost its children is",async()=>{
 const directory=fresh();let children:readonly number[]=[4242],skew=0;
 await withHostCapacityV1(options(directory,{observe:async()=>100,waited:()=>40000,children:()=>children,now:()=>Date.now()+skew}),async handle=>{skew=40000;
  const read=()=>JSON.parse(readFileSync(join(directory,"grants",`${handle.id}.json`),"utf8"));
  await sleep(200);expect(read().lentSinceMs).toBeUndefined();
  children=[];await sleep(200);expect(typeof read().lentSinceMs).toBe("number");
  children=[4243];await sleep(200);expect(read().lentSinceMs).toBeUndefined();expect(typeof read().resumedAtMs).toBe("number");
 });
},30000);

test("An exact reservation is still charged when its childless owner waits past the ramp",async()=>{
 const directory=fresh(),durable=readHostCapacityPolicyV1({...policy,memory:{...policy.memory,rampMilliseconds:20000},wait:{...policy.wait,lendAfterMilliseconds:1000}});
 let skew=0;
 const now=()=>Date.now()+skew;
 await withHostCapacityV1(options(directory,{policy:durable,request:request({retainReservation:true}),observe:async()=>100,waited:()=>40000,children:()=>[],now}),async handle=>{
  skew=40000;
  await sleep(150);
  const status=await readHostCapacityStatusV1({directory,policy:durable,control:control().value,sample:sampler(()=>({})),now});
  expect(status.grants).toEqual([expect.objectContaining({id:handle.id,retainReservation:true,observedMegabytes:100})]);
  expect(status.grants[0]!.lentSinceMs).toBeUndefined();
  expect(status.evaluation.unrealizedMegabytes).toBe(7900);
 });
 expect(readdirSync(join(directory,"grants"))).toEqual([]);
});

/** 🛡️ An unreadable process table counts as a live child, so a grant is never lent on a guess (the host cannot run `ps`, as inside the macOS `sandbox-exec` seal of the mirror tool). */
test("A waiting process whose process table cannot be read is never lent",async()=>{
 const directory=fresh();let skew=0;
 await withHostCapacityV1(options(directory,{observe:async()=>100,waited:()=>40000,children:()=>undefined,now:()=>Date.now()+skew}),async handle=>{skew=40000;
  const read=()=>JSON.parse(readFileSync(join(directory,"grants",`${handle.id}.json`),"utf8"));
  await sleep(400);expect(read().lentSinceMs).toBeUndefined();expect(read().resumedAtMs).toBeUndefined();
 });
},30000);

/** 🧪️ A child process that takes a grant and then either waits through the process watchdog's declared waits (`waiting`) or lives on a plain timer (`working`) for four seconds. */
function lendingChild(directory:string,mode:"waiting"|"working",authored:object):string{
 const script=join(directory,`lending-${mode}.ts`),gate=JSON.stringify(join(import.meta.dir,"../../🟦️.ts")),watchdog=JSON.stringify(join(import.meta.dir,"../../../../🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts"));
 writeFileSync(script,`import {withHostCapacityV1} from ${gate};import {waitingDelayV1} from ${watchdog};
const host={version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:10};
const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
const request={id:"${mode}-aaaaaaaa",operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:1000,perJobMegabytes:0,cpuPerJob:1};
await withHostCapacityV1({directory:${JSON.stringify(directory)},policy:${JSON.stringify(authored)},request,control,environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:{...host,atMs:Date.now()},swappedOutMegabytes:0}),observe:async()=>100},async()=>{const end=Date.now()+4000;while(Date.now()<end)${mode==="waiting"?"await waitingDelayV1(50);":"await new Promise(done=>setTimeout(done,50));"}});`);
 return script;
}

test("In a real process a grant is lent only while the process is inside declared queue waits with no child, and taken back when it stops waiting",async()=>{
 const directory=fresh(),short=readHostCapacityPolicyV1({...policy,wait:{...policy.wait,lendAfterMilliseconds:1000}});
 const run=async(mode:"waiting"|"working"):Promise<boolean>=>{
  const child=spawn(process.execPath,[lendingChild(directory,mode,short)],{stdio:["ignore","inherit","inherit"]}),exited=new Promise<void>(done=>child.on("exit",()=>done())),file=join(directory,"grants",`${mode}-aaaaaaaa.json`);let lent=false;
  try{for(let attempt=0;attempt<60&&child.exitCode===null;attempt++){await sleep(100);try{if(typeof JSON.parse(readFileSync(file,"utf8")).lentSinceMs==="number"){lent=true;break;}}catch{}}}finally{child.kill();await exited;}
  return lent;
 };
 expect(await run("working"),"a process that works on a plain timer is never lent").toBe(false);
 const ps=["/bin/ps","/usr/bin/ps"].find(path=>existsSync(path)),readable=process.platform==="win32"||ps!==undefined&&spawnSync(ps,["-o","pid=","-p",String(process.pid)],{encoding:"utf8",timeout:10000}).status===0;
 expect(liveChildPidsV1()!==undefined,"the production process-table reader answers exactly where an independent ps call can read the table").toBe(readable);
 expect(await run("waiting"),readable?"a process that only waits is lent after the authored time":"a process whose process table cannot be read is never lent").toBe(readable);
},60000);

test("A finished grant reports its peak tree megabytes and its active time without the time it was lent to a queue wait, and a grant that was never observed reports nothing",async()=>{
 const directory=fresh(),runs:{jobs:number;peakMegabytes:number;activeMilliseconds:number;endedAtMs:number}[]=[];
 const clock=manualHostScheduleV1(),pace=(milliseconds:number)=>clock.schedule.delay(milliseconds,new AbortController().signal);let step=0;const series=[400,2600,900];
 await clock.drive(withHostCapacityV1(options(directory,{schedule:clock.schedule,now:clock.now,policy:readHostCapacityPolicyV1({...policy,wait:{...policy.wait,lendAfterMilliseconds:1000}}),request:request({fixedMegabytes:100}),learn:run=>{runs.push(run);},observe:async()=>series[Math.min(step++,series.length-1)]!,waited:()=>1_000_000,children:()=>[]}),async()=>pace(1800)));
 expect(runs.length).toBe(1);
 expect(runs[0]).toMatchObject({jobs:1,peakMegabytes:2600});
 expect(runs[0]!.activeMilliseconds).toBeGreaterThan(800);expect(runs[0]!.activeMilliseconds).toBeLessThan(1400);
 const silent:unknown[]=[];
 await clock.drive(withHostCapacityV1(options(directory,{schedule:clock.schedule,now:clock.now,request:request({fixedMegabytes:100}),learn:run=>{silent.push(run);},observe:async()=>null}),async()=>pace(80)));
 expect(silent).toEqual([]);
 await expect(clock.drive(withHostCapacityV1(options(directory,{schedule:clock.schedule,now:clock.now,request:request({fixedMegabytes:100}),learn:()=>{throw Error("store gone");},observe:async()=>500}),async()=>{await pace(80);return "kept";}))).resolves.toBe("kept");
});

test("Law: a finished grant reports when its tree first came within 5 % of its peak, so a late peak is learned as late, and how its body ended",async()=>{
 const directory=fresh(),runs:{peakMegabytes:number;peakAtMilliseconds:number;activeMilliseconds:number;status:string}[]=[];
 let step=0;const series=[300,500,900,2000,2560,2600,2640,2400];
 await withHostCapacityV1(options(directory,{request:request({fixedMegabytes:100}),learn:run=>{runs.push(run);},observe:async()=>series[Math.min(step++,series.length-1)]!}),async()=>until(()=>step>=series.length+2));
 expect(runs.length).toBe(1);
 expect(runs[0]).toMatchObject({peakMegabytes:2640,status:"ok"});
 const reached=policy.wait.heartbeatMilliseconds*series.findIndex(value=>value*10000>=2640*9500);
 expect(runs[0]!.peakAtMilliseconds,"the first reading at or above 95 % of the peak, not the last one").toBeGreaterThanOrEqual(reached-policy.wait.heartbeatMilliseconds);
 expect(runs[0]!.peakAtMilliseconds).toBeLessThan(runs[0]!.activeMilliseconds);
 expect(runs[0]!.peakAtMilliseconds,"a gradual climb is not a late peak: the peak is read in the first four fifths of the run, whatever the load of the machine").toBeLessThan(runs[0]!.activeMilliseconds*0.8);
 const ended:string[]=[];
 const failing=options(directory,{request:request({fixedMegabytes:100}),learn:run=>{ended.push(run.status);},observe:async()=>500});
 await expect(withHostCapacityV1(failing,async()=>{await sleep(80);throw Error("build failed");})).rejects.toThrow("build failed");
 const abort=new AbortController(),aborted=options(directory,{request:request({fixedMegabytes:100}),control:control(abort.signal).value,learn:run=>{ended.push(run.status);},observe:async()=>500});
 await expect(withHostCapacityV1(aborted,async()=>{await sleep(60);abort.abort();throw Error("stopped");})).rejects.toThrow("stopped");
 await expect(withHostCapacityV1(options(directory,{request:request({fixedMegabytes:100}),learn:run=>{ended.push(run.status);},observe:async()=>500}),async()=>{await sleep(80);throw Object.assign(Error("cancelled by the user"),{code:"cancelled"});})).rejects.toThrow("cancelled");
 expect(ended).toEqual(["failed","cancelled","cancelled"]);
},30000);

test("Law: the grant carries the time to peak and the ramp slot of its request, the request is refused for a slot while the slots are taken, and the status line says why in English and German",async()=>{
 const directory=fresh(),clock=manualHostScheduleV1(),st=(over:Partial<HostCapacityOptionsV1>)=>options(directory,{schedule:clock.schedule,now:clock.now,...over}),shrunk={rampMilliseconds:900000,rampSlot:true};
 const hold=(index:number)=>withHostCapacityV1(st({request:request({fixedMegabytes:100,...shrunk}),pid:process.pid}),async handle=>{
  const grant=JSON.parse(readFileSync(join(directory,"grants",`${handle.id}.json`),"utf8"));
  expect(grant,`grant ${index}`).toMatchObject(shrunk);
  return handle.id;
 });
 await clock.drive(hold(0));
 const lines:string[]=[],taken=hostRampSlotsV1(policy,host());
 const running=Array.from({length:taken},()=>{let release=()=>{};const done=new Promise<void>(accept=>{release=accept;});const started=new Promise<void>(accept=>{void withHostCapacityV1(st({request:request({fixedMegabytes:100,...shrunk})}),async()=>{accept();await done;});});return {started,release,done};});
 await clock.drive(Promise.all(running.map(row=>row.started)));
 const abort=new AbortController(),waiting=withHostCapacityV1(st({request:request({fixedMegabytes:100,...shrunk}),control:control(abort.signal).value,write:line=>lines.push(line)}),async()=>"never").catch(error=>error);
 const settle=async(ready:()=>boolean|Promise<boolean>)=>{for(let round=0;round<100000&&!(await ready());round++){clock.step();await new Promise<void>(next=>setImmediate(next));}};
 const read=()=>readHostCapacityStatusV1({directory,policy,control:control().value,sample:sampler(()=>({}))});
 let status=await read();
 await settle(async()=>{status=await read();return lines.length>0&&status.evaluation.decisions.length>0;});
 expect(status.evaluation.decisions.map(row=>row.reason)).toEqual(["ramp"]);
 expect(lines.at(-1)).toContain("too many learned reservations are still growing to their peak");
 const german:string[]=[];
 const abortGerman=new AbortController(),waitingGerman=withHostCapacityV1(st({request:request({fixedMegabytes:100,...shrunk}),environment:{SEMIO_LANGUAGE:"de"},control:control(abortGerman.signal).value,write:line=>german.push(line)}),async()=>"never").catch(error=>error);
 await settle(()=>german.length>0);
 expect(german.at(-1)).toContain("zu viele gelernte Reservierungen wachsen noch auf ihren Spitzenwert an");
 abort.abort();abortGerman.abort();await clock.drive(waiting);await clock.drive(waitingGerman);
 for(const row of running)row.release();await clock.drive(Promise.all(running.map(row=>row.done)));
 const plain:string[]=[];
 await withHostCapacityV1(st({request:request({fixedMegabytes:100,rampMilliseconds:300000}),write:line=>plain.push(line)}),async handle=>{expect(JSON.parse(readFileSync(join(directory,"grants",`${handle.id}.json`),"utf8")).rampSlot,"an unshrunk request takes no slot").toBeUndefined();});
},30000);


/** 🛌️ The two-level admission convoy: a run holds its memory grant while its child sits at an inner gate (image headroom, lease queue). The child publishes its wait to the grant, the holder sees that the whole tree only waits and lends the reservation, so the blocked admissions at the door get through. */
test("A grant whose whole process tree waits at an inner gate (the child publishes it) is lent back and resumes when the child runs again",async()=>{
 const directory=fresh();let markers=new Map<number,number>(),skew=0;const children=[4242],tree=()=>new Map<number,readonly number[]>([[process.pid,[...children]]]);
 await withHostCapacityV1(options(directory,{observe:async()=>100,waited:()=>0,children:()=>children,tree,markers:()=>markers,now:()=>Date.now()+skew}),async handle=>{
  const read=()=>JSON.parse(readFileSync(join(directory,"grants",`${handle.id}.json`),"utf8"));
  await sleep(200);expect(read().lentSinceMs,"a child that does not wait keeps the grant").toBeUndefined();
  skew=40000;markers=new Map([[4242,Date.now()+skew-30000]]);await sleep(250);expect(typeof read().lentSinceMs,"every descendant waits: lent").toBe("number");
  const during=await readHostCapacityStatusV1({directory,policy,control:control().value,sample:sampler(()=>({}))});expect(during.evaluation.unrealizedMegabytes).toBe(0);
  children.push(4243);await sleep(250);expect(read().lentSinceMs,"a descendant that does not wait takes the grant back").toBeUndefined();expect(typeof read().resumedAtMs).toBe("number");
  children.pop();markers=new Map();await sleep(250);expect(read().lentSinceMs,"the child stopped waiting").toBeUndefined();
 });
},30000);

test("A process under a grant publishes its waits as a marker, drops it a moment after the wait ends and a dead process leaves none",async()=>{
 const directory=fresh(),id=newHostCapacityIdV1();mkdirSync(join(directory,"grants"),{recursive:true});writeFileSync(join(directory,"grants",`${id}.json`),"{}");
 const unbind=bindHostCapacityWaitMarkerV1({SEMIO_HOST_CAPACITY_GRANT:id,SEMIO_HOST_CAPACITY_DIRECTORY:directory},process.pid);
 expect(readHostCapacityWaitMarkersV1(directory,id).size).toBe(0);
 const leave=enterScriptProcessWaitV1();expect([...readHostCapacityWaitMarkersV1(directory,id).keys()]).toEqual([process.pid]);
 leave();expect(readHostCapacityWaitMarkersV1(directory,id).has(process.pid),"kept through the gap between two polls").toBe(true);
 await sleep(3500);expect(readHostCapacityWaitMarkersV1(directory,id).size).toBe(0);
 const again=enterScriptProcessWaitV1();expect(readHostCapacityWaitMarkersV1(directory,id).has(process.pid)).toBe(true);
 {const row=JSON.parse(readFileSync(join(directory,"grants",`${id}.wait.${process.pid}`),"utf8")) as {startMs?:number};expect(row.startMs,"the native holder tells the process by its numeric start").toBe(ownProcessIdentityV1().startMs);}expect(readHostCapacityWaitMarkersV1(directory,id,()=>false).size,"a dead process is ignored").toBe(0);
 again();unbind();expect(readHostCapacityWaitMarkersV1(directory,id).size).toBe(0);
 expect(bindHostCapacityWaitMarkerV1({},process.pid)()).toBeUndefined();
});


test("The tree rule lends through wrappers that only await a waiting child, refuses a tree with one working descendant and ignores markers of a pid that a later process reuses",async()=>{
 const tree=new Map<number,readonly number[]>([[1,[10]],[10,[11]],[11,[12,13]]]);
 expect(hostTreeWaitsV1(tree,1,new Map([[12,500],[13,300]])),"wrapper 10 and 11 wait through their waiting leaves, the earliest wait counts").toBe(300);
 expect(hostTreeWaitsV1(tree,1,new Map([[12,500]])),"leaf 13 works").toBe(0);expect(hostTreeWaitsV1(tree,1,new Map()),"nobody waits").toBe(0);
 expect(hostTreeWaitsV1(new Map([[1,[]]]),1,new Map([[1,5]])),"a holder without children is decided by its own episode").toBe(0);
 expect(hostTreeWaitsV1(new Map([[1,[10]],[10,[11]]]),1,new Map([[10,7]])),"a marked process with a working child does not wait").toBe(0);
 expect(hostTreeWaitsV1(undefined,1,new Map([[10,7]])),"an unreadable process table lends nothing").toBe(0);
 const directory=fresh(),id=newHostCapacityIdV1();mkdirSync(join(directory,"grants"),{recursive:true});
 const own=processStartV1(process.pid)!;expect(own.length).toBeGreaterThan(8);
 writeFileSync(join(directory,"grants",`${id}.wait.${process.pid}`),JSON.stringify({since:5,start:"Mon Jan  1 00:00:00 1990"}));
 expect(readHostCapacityWaitMarkersV1(directory,id).size,"a marker of another incarnation of the pid is ignored").toBe(0);
 writeFileSync(join(directory,"grants",`${id}.wait.${process.pid}`),JSON.stringify({since:5,start:own}));
 expect([...readHostCapacityWaitMarkersV1(directory,id)]).toEqual([[process.pid,5]]);
 writeFileSync(join(directory,"grants",`${id}.wait.${process.pid}`),"5");expect(readHostCapacityWaitMarkersV1(directory,id).size,"an unreadable marker counts for nothing").toBe(0);
 expect(processStartV1(2147483000)).toBeUndefined();
});

test("wait markers are written once per episode through temp+rename, need the grant, survive a torn sibling and never fork ps again for a known pid",async()=>{
 const directory=fresh(),id=newHostCapacityIdV1(),grants=join(directory,"grants");mkdirSync(grants,{recursive:true});
 const environment={SEMIO_HOST_CAPACITY_GRANT:id,SEMIO_HOST_CAPACITY_DIRECTORY:directory},unbind=bindHostCapacityWaitMarkerV1(environment,process.pid);
 let leave=enterScriptProcessWaitV1();expect(readdirSync(grants).filter(name=>name.includes(".wait.")),"no marker without a live grant").toEqual([]);leave();
 writeFileSync(join(grants,`${id}.json`),"{}");
 leave=enterScriptProcessWaitV1();const marker=join(grants,`${id}.wait.${process.pid}`),first=statSync(marker,{bigint:true});
 const started=performance.now();for(let poll=0;poll<200;poll++){const again=enterScriptProcessWaitV1();again();}
 expect(statSync(marker,{bigint:true}).ino,"one marker file for the whole episode").toBe(first.ino);expect(statSync(marker,{bigint:true}).mtimeNs).toBe(first.mtimeNs);
 expect(performance.now()-started,"200 polls fork nothing").toBeLessThan(500);expect(readdirSync(grants).filter(name=>name.endsWith(".tmp"))).toEqual([]);
 writeFileSync(join(grants,`${id}.wait.1`),"");writeFileSync(join(grants,`${id}.wait.2`),"{");
 expect([...readHostCapacityWaitMarkersV1(directory,id).keys()],"torn siblings do not hide the live marker").toEqual([process.pid]);
 leave();unbind();
});

test("the holder of a grant removes every wait marker of its id when it ends",async()=>{
 const directory=fresh();mkdirSync(join(directory,"grants"),{recursive:true});
 let seen:string[]=[];
 await withHostCapacityV1(options(directory),async handle=>{const grants=join(directory,"grants"),id=handle.id;writeFileSync(join(grants,`${id}.wait.4242`),"{}");seen=readdirSync(grants).filter(name=>name.includes(".wait."));});
 expect(seen.length).toBe(1);expect(readdirSync(join(directory,"grants")).filter(name=>name.includes(".wait."))).toEqual([]);
});

test("the process table lists a spawned child under this process on every platform without busybox-only ps options",async()=>{
 const child=spawn(process.execPath,["-e","setTimeout(()=>{},3000)"],{stdio:"ignore"});
 try{await sleep(300);const table=processChildrenTableV1();expect(table).toBeDefined();expect(table!.get(process.pid)).toContain(child.pid!);expect(table!.get(process.ppid)).toContain(process.pid);}
 finally{child.kill();}
},20000);

test("The process table that decides a lend does not list its own listing process: the children of the caller are exactly its real children",()=>{
 if(process.platform==="win32")return;
 const child=spawn("sleep",["30"],{stdio:"ignore"});
 try{
  const table=processChildrenTableV1()!,kids=table.get(process.pid)??[];
  expect(kids).toContain(child.pid!);
  for(const kid of kids)expect(spawnSync("ps",["-o","command=","-p",String(kid)],{encoding:"utf8"}).stdout.trim(),`child ${kid}`).not.toMatch(/(^|\/)ps\s+-axo/u);
 }finally{child.kill();}
});

const waiterRow=(over:object={})=>({request:request({fixedMegabytes:1}),arrivedAtMs:Date.now(),pid:process.pid,startMs:ownProcessIdentityV1().startMs,...over});
const putWaiter=(directory:string,row:object)=>{mkdirSync(join(directory,"queue"),{recursive:true});writeFileSync(join(directory,"queue",`${Date.now()}-${(row as {request:{id:string}}).request.id}.json`),JSON.stringify(row));};

test("A session cannot queue more requests than its cap, with a clear refusal, and another session is unaffected",async()=>{
 const directory=fresh(),capped=readHostCapacityPolicyV1({...policy,wait:{...policy.wait,maximumWaitersPerSession:2}}),mine="0123456789ab.a",other="0123456789ab.b",small=()=>request({fixedMegabytes:1});
 for(let index=0;index<2;index++)putWaiter(directory,waiterRow({session:mine,weight:1}));
 const refused=await withHostCapacityV1(options(directory,{policy:capped,request:small(),session:{address:mine,weight:1}} as never),async()=>"admitted").catch((error:Error)=>error);
 expect(refused).toBeInstanceOf(Error);
 expect((refused as Error).message).toContain("2");
 expect((refused as Error).message).toContain(schema.definitions.Messages.const.en.errors.queueSessionFull.split("{")[0]!);
 expect(entries(directory,"queue")).toBe(2);
 await expect(withHostCapacityV1(options(directory,{policy:capped,request:small(),session:{address:other,weight:1}} as never),async()=>"admitted")).resolves.toBe("admitted");
});

test("the requester wire matches the closed identity schema",()=>{
 const accepts=new Ajv().compile(schema.definitions.Requester);
 for(const {wire,requester} of requesterFixture){
  const parts=wire.split(":");
  const [pid,startMs]=parts.map(Number);
  const decoded={pid,startMs};
  const canonical=parts.length===2&&wire===`${pid}:${startMs}`;
  expect(canonical&&accepts(decoded)?decoded:null).toEqual(requester);
  expect(requesterOfV1({[schema.definitions.Protocol.const.requesterEnvironment]:wire})??null).toEqual(requester);
 }
});

test("A request whose requesting process is gone is refused before it queues, and a queued one cancels itself and leaves no waiter",async()=>{
 const directory=fresh(),dead=spawnSync(process.execPath,["--eval","0"]),variable=schema.definitions.Protocol.const.requesterEnvironment;
 const gone={LANG:"en_US.UTF-8",[variable]:`${dead.pid}:${Date.now()-60000}`};
 await expect(withHostCapacityV1(options(directory,{environment:gone,request:request({fixedMegabytes:1})}),async()=>"admitted")).rejects.toThrow(schema.definitions.Messages.const.en.errors.abandoned);
 expect(entries(directory,"queue")).toBe(0);
 const requester=spawn(process.execPath,["--eval","setTimeout(()=>{},60000)"],{stdio:"ignore"});
 await until(()=>processStartV1(requester.pid!)!==undefined);
 const live={LANG:"en_US.UTF-8",[variable]:`${requester.pid}:${holderStartV1(requester.pid!).startMs}`};
 const waiting=withHostCapacityV1(options(directory,{environment:live,request:request(),sample:sampler(()=>({availableMegabytes:100}))}),async()=>"admitted").catch((error:Error)=>error);
 await until(()=>entries(directory,"queue")===1);
 requester.kill("SIGKILL");
 const result=await waiting;
 expect((result as Error).message).toContain(schema.definitions.Messages.const.en.errors.abandoned);
 expect(entries(directory,"queue")).toBe(0);
},30000);

test("A waiter whose requesting process is gone is not counted and is reclaimed by the next reader",()=>{
 const directory=fresh(),dead=spawnSync(process.execPath,["--eval","0"]);
 putWaiter(directory,waiterRow({requester:{pid:dead.pid,startMs:Date.now()-60000}}));
 putWaiter(directory,waiterRow({requester:{pid:process.pid,startMs:ownProcessIdentityV1().startMs}}));
 putWaiter(directory,waiterRow());
 expect(readWaiters(directory,Date.now(),policy)).toHaveLength(2);
 expect(entries(directory,"queue")).toBe(2);
});
