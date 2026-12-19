import {afterAll,expect,spyOn,test} from "bun:test";
import {Database} from "bun:sqlite";
import * as diskAdmission from "../💽️disk/🟦️.ts";
import * as fleetAdmission from "../../🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts";
import {EventEmitter} from "node:events";
import {existsSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {setTimeout as sleep} from "node:timers/promises";
import {estimateHostRatioV1,evaluateHostCapacityV1,hostFloorMegabytesV1,hostInteractiveReserveMegabytesV1,rampHostRequestV1,readHostCapacityPolicyV1,scaleHostRequestV1,type HostSampleV1,type HostWaiterV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import buildPolicy from "../../🔣️policy.json" with {type:"json"};
import catalog from "../../⚙️operations/🔣️catalog.json" with {type:"json"};
import admissionRows from "../🛂️admission/🔣️.json" with {type:"json"};
import {leasePriorityClassV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1,HOST_INSTALL_TARGET_V1,buildCapacityAskV1,createCapacityControlV1,grantedBuildArgumentsV1,withBuildCapacityV1} from "../🟦️.ts";
import {hostCapacityNotAdmittedV1,newHostCapacityIdV1,sizeHostRequestV1,withHostCapacityV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import {runCapacityCommandV1} from "../⌨️command/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";
import {retryAfterHostWardenCancelV1,requireNoHostWardenCancelBelowV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {mkdirSync} from "node:fs";
import toolRegistry from "../../../../../../../🔨️modules/🏃️process/🧰️tools/🔣️.json";
const rowsV1=(directory:string):string[]=>readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json"));

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"hb-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const host=(over:Partial<HostSampleV1>={}):HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null,...over});
const strip=(args:readonly string[])=>args.filter(argument=>!argument.startsWith("--tool")&&!argument.startsWith("--workers"));
const fast=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,sampleMaximumAgeMilliseconds:0}});

test("The authored host capacity policy is schema-valid and covers exactly the gated catalogue operations plus the ad-hoc command block",()=>{
 expect(BUILD_HOST_CAPACITY_POLICY_V1).toEqual(readHostCapacityPolicyV1(buildPolicy.hostCapacity));
 const names=new Set(catalog.operations.map(row=>row.name));
 const toolOperations=new Set([...JSON.stringify(toolRegistry).matchAll(/"operation":\s*"([^"]+)"/gu)].map(match=>match[1]!));
 for(const row of admissionRows.rows)toolOperations.add(row.operation);
 for(const row of BUILD_HOST_CAPACITY_POLICY_V1.operations)expect(names.has(row.name)||row.name==="command"||toolOperations.has(row.name),row.name).toBe(true);
 for(const light of ["tools","reset","cache","preflight","capacity"])expect(BUILD_HOST_CAPACITY_POLICY_V1.operations.some(row=>row.name===light),light).toBe(false);
 for(const heavy of ["run","run-many","affected","exec","watch","cargo","show","graph","dependencies"])expect(BUILD_HOST_CAPACITY_POLICY_V1.operations.some(row=>row.name===heavy),heavy).toBe(true);
});

test("Invocations ask for the operation, the jobs and the kinds of their targets, and light commands ask for nothing",()=>{
 for(const item of fixture.asks)expect(buildCapacityAskV1(item.args,item.environment)??null,item.name).toEqual(item.expect as never);
});

test("A grant rewrites the parallelism option and never touches what follows the separator",()=>{
 for(const item of fixture.rewrites)expect(grantedBuildArgumentsV1(item.args,item.operation,item.jobs),item.args.join(" ")).toEqual(item.expect);
});

test("a detached cache collector keeps a batch grant even on an interactive host",async()=>{
 const environment={LANG:"en_US.UTF-8",SEMIO_LEASE_PRIORITY:"interactive"},mock=spyOn(diskAdmission,"admitBuildDiskV1").mockResolvedValue(async()=>undefined);
 using db=new Database(":memory:");
 try{
  for(const background of [false,true]){
   const directory=fresh(),expected=db.query("select case when ? then 'batch' else 'interactive' end as priority").get(background) as {priority:string};
   const actual=await withBuildCapacityV1(["cache","gc","--area=graph-inference"],environment,async()=>JSON.parse(readFileSync(join(directory,"grants",rowsV1(directory)[0]!),"utf8")).priority,{directory,policy:fast,strip,sample:async()=>({host:host(),swappedOutMegabytes:0}),background});
   expect(actual).toBe(expected.priority);
  }
 }finally{mock.mockRestore();}
});

test("deferred disk relief runs after the owned grant ends on success and failure",async()=>{
 const rows=JSON.parse(readFileSync(join(import.meta.dir,"🧫️fixtures/deferred-relief.json"),"utf8")) as {id:string;fail:boolean;expected:string}[],db=new Database(":memory:");
 for(const row of rows){
  const directory=fresh(),environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8"},events:string[]=[],failure=Error("expected-body-failure");let grantAtRelief=-1;
  const mocked=spyOn(diskAdmission,"admitBuildDiskV1").mockImplementation(async()=>async()=>{events.push("relief");grantAtRelief=rowsV1(directory).length;});
  try{
   let result="done";try{await withBuildCapacityV1(["run","@x/y:build","--parallel=1"],environment,async()=>{events.push("body");if(row.fail)throw failure;return "done";},{directory,policy:fast,strip,sample:async()=>({host:host(),swappedOutMegabytes:0})});}catch(error){expect(error).toBe(failure);result="failed";}
   const oracle=(db.query("select case when ? then 'failed' else 'done' end as value").get(row.fail) as {value:string}).value;expect(result,row.id).toBe(oracle);expect(result,row.id).toBe(row.expected);expect(events,row.id).toEqual(["body","relief"]);expect(grantAtRelief,row.id).toBe(0);
  }finally{mocked.mockRestore();}
 }
 db.close();
});

test("deferred disk relief follows the fleet orchestration grant",async()=>{
 const directory=fresh(),environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8",SEMIO_OFFLOAD:"distribute"},events:string[]=[];let grantAtRelief=-1;
 const disk=spyOn(diskAdmission,"admitBuildDiskV1").mockImplementation(async()=>async()=>{events.push("relief");grantAtRelief=rowsV1(directory).length;}),fleet=spyOn(fleetAdmission,"offloadFanOutJobsV1").mockResolvedValue(1);
 try{const result=await withBuildCapacityV1(["cargo","--","test"],environment,async()=>{await sleep(20);events.push("body");return "done";},{directory,policy:fast,strip,sample:async()=>({host:host(),swappedOutMegabytes:0})});expect(result).toBe("done");expect(events).toEqual(["body","relief"]);expect(grantAtRelief).toBe(0);}finally{fleet.mockRestore();disk.mockRestore();}
});

test("deferred disk relief does not run when capacity acquisition fails",async()=>{
 const directory=fresh(),environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8"};let reliefs=0,bodies=0;
 const mocked=spyOn(diskAdmission,"admitBuildDiskV1").mockImplementation(async()=>async()=>{reliefs++;});
 try{await expect(withBuildCapacityV1(["run","@x/y:build","--parallel=1"],environment,async()=>{bodies++;},{directory,policy:fast,strip,sample:async()=>{throw Error("sample-failed");}})).rejects.toThrow("sample-failed");expect(bodies).toBe(0);expect(reliefs).toBe(0);}finally{mocked.mockRestore();}
});

test("disk admission refusal starts neither capacity body nor deferred relief",async()=>{
 const directory=fresh(),environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8"};let bodies=0;
 const mocked=spyOn(diskAdmission,"admitBuildDiskV1").mockRejectedValue(Error("disk-refused"));
 try{await expect(withBuildCapacityV1(["run","@x/y:build","--parallel=1"],environment,async()=>{bodies++;},{directory,policy:fast,strip,sample:async()=>({host:host(),swappedOutMegabytes:0})})).rejects.toThrow("disk-refused");expect(bodies).toBe(0);expect(existsSync(join(directory,"grants"))).toBe(false);}finally{mocked.mockRestore();}
});

test("A heavy invocation runs under a reduced grant with rewritten arguments and inherited environment, then restores the environment",async()=>{
 const directory=fresh(),environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8",SEMIO_BUILD_PARALLEL:"10"},lines:string[]=[];
 const result=await withBuildCapacityV1(["--tool=bazel","run","@x/y:typecheck","--parallel=10"],environment,async granted=>{
  expect(granted.handle).toMatchObject({jobs:2,inherited:false});
  expect(granted.args).toEqual(["--tool=bazel","run","@x/y:typecheck","--parallel=2"]);
  expect(environment.SEMIO_BUILD_PARALLEL).toBe("2");
  expect(environment.SEMIO_HOST_CAPACITY_GRANT).toBe(granted.handle!.id);
  expect(JSON.parse(environment.SEMIO_HOST_CAPACITY_PLAN!)).toMatchObject({jobs:2,cpu:2,memoryMegabytes:8192,fixedMegabytes:1536});
  expect(rowsV1(directory).length).toBe(1);
  return "done";
 },{directory,policy:fast,strip,write:line=>lines.push(line),sample:async()=>({host:host({availableMegabytes:14000}),swappedOutMegabytes:0})});
 expect(result).toBe("done");
 expect(environment.SEMIO_BUILD_PARALLEL).toBe("10");
 expect(environment.SEMIO_HOST_CAPACITY_GRANT).toBeUndefined();
 expect(environment.SEMIO_HOST_CAPACITY_PLAN).toBeUndefined();
 expect(readdirSync(join(directory,"grants"))).toEqual([]);
 expect(lines.at(-1)).toMatch(/admitted run with 2 of 10 job\(s\)/u);
});

test("Light commands and fixed-block operations leave the arguments and the parallelism alone, light ones without touching the gate",async()=>{
 const directory=join(fresh(),"gate"),environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8",SEMIO_BUILD_PARALLEL:"7"};
 await withBuildCapacityV1(["cache","status"],environment,async granted=>{expect(granted).toMatchObject({args:["cache","status"],handle:undefined,limit:undefined});},{directory,policy:fast,strip});
 expect(existsSync(directory)).toBe(false);
 await withBuildCapacityV1(["show","projects","--graph-policy=fresh"],environment,async granted=>{expect(granted.args).toEqual(["show","projects","--graph-policy=fresh"]);expect(environment.SEMIO_BUILD_PARALLEL).toBe("7");expect(granted.handle).toMatchObject({jobs:1,reservedMegabytes:3072});},{directory,policy:fast,strip,sample:async()=>({host:host(),swappedOutMegabytes:0})});
});

test("dependency checks and installs acquire the operation grant before entering their body",async()=>{
 using db=new Database(":memory:");
 const oracle=db.query("SELECT CASE WHEN EXISTS (SELECT 1 FROM json_each(?1) WHERE value = '--help') THEN 0 ELSE 3584 END AS booked");
 const environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8"},sample=async()=>({host:host(),swappedOutMegabytes:0});
 for(const row of fixture.dependencyAdmission){
  expect((oracle.get(JSON.stringify(row.args)) as {booked:number}).booked).toBe(row.reservedMegabytes);
  const directory=join(fresh(),"dependencies");
  await withBuildCapacityV1(row.args,environment,async granted=>{
   expect(granted.handle?.reservedMegabytes??0).toBe(row.reservedMegabytes);
  },{directory,policy:fast,strip,sample});
 }
});

test("Law: a native dashboard launch asks for no capacity (it only hands the terminal to the installed binary), a dashboard build still does",async()=>{
 const directory=join(fresh(),"gate"),environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8"},sample=async()=>({host:host(),swappedOutMegabytes:0});
 for(const args of fixture.nativeLaunch.free)await withBuildCapacityV1(args,environment,async granted=>{expect(granted,args.join(" ")).toMatchObject({args,handle:undefined,limit:undefined});},{directory,policy:fast,strip,sample});
 expect(existsSync(directory),"no gate entry for a launch").toBe(false);
 for(const args of fixture.nativeLaunch.asking)await withBuildCapacityV1(args,environment,async granted=>{expect(granted.handle,args.join(" ")).toBeDefined();},{directory,policy:fast,strip,sample});
});

test("A nested invocation inherits the grant of its parent through the environment and waits for nothing",async()=>{
 const directory=fresh(),environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8"};
 await withBuildCapacityV1(["run","@x/y:build","--parallel=2"],environment,async outer=>{
  const nested:NodeJS.ProcessEnv={...environment};
  await withBuildCapacityV1(["run","@x/z:build","--parallel=2"],nested,async inner=>expect(inner.handle).toMatchObject({inherited:true,id:outer.handle!.id}),{directory,policy:fast,strip,sample:async()=>({host:host({availableMegabytes:7000}),swappedOutMegabytes:0})});
 },{directory,policy:fast,strip,sample:async()=>({host:host(),swappedOutMegabytes:0})});
});

test("An interrupt while waiting cancels the wait and leaves nothing in the queue",async()=>{
 const directory=fresh(),environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8"},emitter=new EventEmitter();
 const sample=async()=>({host:host({availableMegabytes:hostFloorMegabytesV1(fast,host())}),swappedOutMegabytes:0}),control=createCapacityControlV1(emitter as never);
 const waiting=withBuildCapacityV1(["run","@x/y:build","--parallel=2"],environment,async()=>"never",{directory,policy:fast,strip,sample,control:control.control,write:()=>undefined});
 const queued=()=>existsSync(join(directory,"queue"))&&readdirSync(join(directory,"queue")).length===1;
 while(!queued())await sleep(10);
 emitter.emit("SIGINT");
 await expect(waiting).rejects.toMatchObject({code:"cancelled",key:"capacity.wait-cancelled",values:{signal:"SIGINT"}});
 expect(readdirSync(join(directory,"queue"))).toEqual([]);
 control.dispose();
 expect(emitter.listenerCount("SIGINT")).toBe(0);
});

test("repo capacity status prints one line per fact in English and German and a JSON snapshot on request",async()=>{
 const directory=fresh(),english:string[]=[],german:string[]=[],json:string[]=[];
 const sample=async()=>({host:host(),swappedOutMegabytes:0}),context=(environment:NodeJS.ProcessEnv,write:(line:string)=>void)=>({environment,write,directory,policy:fast,sample});
 await withBuildCapacityV1(["run","@x/y:build","--parallel=2"],{LANG:"en_US.UTF-8"},async()=>{
  expect(await runCapacityCommandV1(["status"],context({LANG:"en_US.UTF-8"},line=>english.push(line)))).toBe(0);
  expect(await runCapacityCommandV1(["status"],context({LANG:"de_DE.UTF-8"},line=>german.push(line)))).toBe(0);
  expect(await runCapacityCommandV1(["status","--json"],context({LANG:"en_US.UTF-8"},line=>json.push(line)))).toBe(0);
 },{directory,policy:fast,strip,sample:async()=>({host:host(),swappedOutMegabytes:0}),pid:process.pid});
 expect(english[0]).toMatch(/^\[capacity\] \d+ MB available of \d+ MB \(floor \d+ MB, -?\d+ MB spare\), pressure \w+, swap \S+ MB, load \S+, open files \S+; 1 running, 0 waiting$/u);
 expect(english.join("\n")).toMatch(/^\[capacity\]   running \S+ run: 2 job\(s\), \d+ MB reserved, \S+ MB observed, pid \d+, since \d+s$/mu);
 expect(german[0]).toMatch(/verfügbar von .* laufen, 0 warten$/u);
 expect(german.join("\n")).toMatch(/^\[capacity\]   läuft \S+ run:/mu);
 expect(JSON.parse(json.join("\n"))).toMatchObject({grants:[{operation:"run"}],waiters:[]});
});

test("repo capacity status marks a grant that is lent back in English and German and in the JSON snapshot",async()=>{
 const directory=fresh(),english:string[]=[],german:string[]=[],json:string[]=[];
 const sample=async()=>({host:host(),swappedOutMegabytes:0}),context=(environment:NodeJS.ProcessEnv,write:(line:string)=>void)=>({environment,write,directory,policy:fast,sample});
 await withBuildCapacityV1(["run","@x/y:build","--parallel=2"],{LANG:"en_US.UTF-8"},async()=>{
  const file=join(directory,"grants",rowsV1(directory)[0]!);writeFileSync(file,JSON.stringify({...JSON.parse(readFileSync(file,"utf8")),lentSinceMs:Date.now()}));
  await runCapacityCommandV1(["status"],context({LANG:"en_US.UTF-8"},line=>english.push(line)));await runCapacityCommandV1(["status"],context({LANG:"de_DE.UTF-8"},line=>german.push(line)));await runCapacityCommandV1(["status","--json"],context({LANG:"en_US.UTF-8"},line=>json.push(line)));
 },{directory,policy:fast,strip,sample,pid:process.pid});
 expect(english.join("\n")).toMatch(/^\[capacity\]   lent \S+ run: its process only waits in a queue, so the \d+ MB reserved and \d+ core\(s\) count for nobody/mu);
 expect(german.join("\n")).toMatch(/^\[capacity\]   verliehen \S+ run:/mu);expect(JSON.parse(json.join("\n")).grants[0].lentSinceMs).toBeGreaterThan(0);
});

test("repo capacity run admits an arbitrary command, hands it the grant and returns its exit code",async()=>{
 const directory=fresh(),lines:string[]=[],context={environment:{...process.env,LANG:"en_US.UTF-8"} as NodeJS.ProcessEnv,write:(line:string)=>lines.push(line),directory,policy:fast,sample:async()=>({host:host(),swappedOutMegabytes:0})};
 expect(await runCapacityCommandV1(["run","--memory=100","--","node","-e","process.exit(process.env.SEMIO_HOST_CAPACITY_GRANT&&JSON.parse(process.env.SEMIO_HOST_CAPACITY_PLAN).memoryMegabytes===100?0:3)"],context)).toBe(0);
 expect(await runCapacityCommandV1(["run","--memory=100","--","node","-e","process.exit(7)"],context)).toBe(7);
 expect(lines.some(line=>/admitted command/u.test(line))).toBe(false);
 expect(readdirSync(join(directory,"grants"))).toEqual([]);
 await expect(runCapacityCommandV1(["run","--memory=100"],context)).rejects.toThrow("capacity-run-requires-a-command-after");
 await expect(runCapacityCommandV1(["run","--memory=0","--","true"],context)).rejects.toThrow("positive integer");
 await expect(runCapacityCommandV1(["run","--operation=nonsense","--","true"],context)).rejects.toThrow("unknown-capacity-operation");
 await expect(runCapacityCommandV1(["frobnicate"],context)).rejects.toThrow("expected-repo-capacity-status-run");
});

test("repo capacity run --unit asks for the measured peak of the compile unit: the final-link grant of the policy, the learned ledger peak plus its margin, never less than --memory",async()=>{
 const directory=fresh(),lines:string[]=[],context={environment:{...process.env,LANG:"en_US.UTF-8"} as NodeJS.ProcessEnv,write:(line:string)=>lines.push(line),directory,policy:fast,sample:async()=>({host:host(),swappedOutMegabytes:0})};
 const granted=(memory:number)=>["-e",`process.exit(JSON.parse(process.env.SEMIO_HOST_CAPACITY_PLAN).memoryMegabytes===${memory}?0:3)`];
 expect(await runCapacityCommandV1(["run","--memory=3800","--unit=semio_hub_sourcing_component|wasm32-wasip2|final","--","node",...granted(5307)],context),"the hub component final link asks for 5307 MB although 3800 MB were requested").toBe(0);
 expect(await runCapacityCommandV1(["run","--memory=6000","--unit=semio_hub_sourcing_component|wasm32-wasip2|final","--","node",...granted(6000)],context),"--memory is a floor").toBe(0);
 expect(await runCapacityCommandV1(["run","--unit=semio_unknown_component|wasm32-wasip2|final","--","node",...granted(4096)],context),"a final unit never measured asks for the final budget").toBe(0);
 expect(await runCapacityCommandV1(["run","--unit=semio_unknown|host|library","--","node",...granted(1536)],context),"a library unit never measured asks for the library budget").toBe(0);
 const history=async()=>new Map([["p@semio_unknown_component|wasm32-wasip2|prototype|cdylib",[{v:1 as const,key:"p@semio_unknown_component|wasm32-wasip2|prototype|cdylib",peakRssBytes:5000*1048576,outputBytes:1,wallMs:1,cpuMs:1,remainingMs:0,atMs:1,lines:10}]]]);
 expect(await runCapacityCommandV1(["run","--unit=semio_unknown_component|wasm32-wasip2|final","--","node",...granted(5500)],{...context,unitHistory:history}),"the ledger peak of 5000 MB plus the 10 percent margin").toBe(0);
 await expect(runCapacityCommandV1(["run","--unit=semio_unknown","--","true"],context)).rejects.toThrow("requires <crate>|<target>|<final|library>");
 expect(readdirSync(join(directory,"grants"))).toEqual([]);
});

const capacityProbe=[process.execPath,"-e",`
 const [directory,memory,cpu,inherited]=process.argv.slice(1),id=process.env.SEMIO_HOST_CAPACITY_GRANT;
 const fs=require("node:fs"),path=require("node:path"),grant=JSON.parse(fs.readFileSync(path.join(directory,"grants",id+".json"),"utf8"));
 fs.writeFileSync(path.join(directory,"child"),id);
 fs.writeFileSync(path.join(directory,"held"),JSON.stringify({reserved:grant.reservedMegabytes,cpu:grant.cpu}));
 process.exit(grant.reservedMegabytes===Number(memory)&&grant.cpu===Number(cpu)&&(!inherited||inherited===id)?7:41);
`];

test("an explicit capacity command waits for its entire reservation while catalogue estimates can shrink",async()=>{
 const data=fixture.capacityCommand,policy=readHostCapacityPolicyV1({...fast,wait:{...fast.wait,bypassMilliseconds:0}});
 for(const row of data.fresh){
  let samples=0;
  const directory=fresh(),context={directory,policy,environment:{LANG:"en_US.UTF-8"},write:()=>undefined,
   sample:async()=>({host:host({availableMegabytes:++samples>=data.recoverySample?data.recoveredAvailable:data.lowAvailable}),swappedOutMegabytes:0})};
  expect(hostFloorMegabytesV1(policy,host())).toBe(data.floor);
  expect(await runCapacityCommandV1(["run",...row.flags,"--",...capacityProbe,directory,String(row.memory),String(row.cpu)],context),`${row.flags.join(" ")} held ${existsSync(join(directory,"held"))?readFileSync(join(directory,"held"),"utf8"):"nothing"}`).toBe(7);
  expect(samples>=data.recoverySample,row.flags.join(" ")).toBe(row.waitsForRecovery);
  expect(readdirSync(join(directory,"grants"))).toEqual([]);
 }
});

test("an explicit capacity command may reuse only a sufficient active inherited reservation",async()=>{
 for(const row of fixture.capacityCommand.inherited){
  const directory=fresh(),environment={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},sample=async()=>({host:host(),swappedOutMegabytes:0});
  const id=newHostCapacityIdV1(),request={...sizeHostRequestV1(fast,{id,operation:"command"})!,fixedMegabytes:row.memory,cpuPerJob:row.cpu,...row.condition==="forecast"?{}:{retainReservation:true}};
  const control=createCapacityControlV1();
  try{
   await withHostCapacityV1({directory,environment,sample,request,control:control.control,policy:fast,write:()=>undefined},async outer=>{
    const file=join(directory,"grants",outer.id+".json"),grant=JSON.parse(readFileSync(file,"utf8"));
    if(row.condition==="quiet")writeFileSync(file,JSON.stringify({...grant,quiet:true}));
    if(row.condition==="lent")writeFileSync(file,JSON.stringify({...grant,lentSinceMs:Date.now()}));
    const nested={...environment,...outer.environment,...row.condition==="disabled"?{SEMIO_HOST_CAPACITY:"off"}:{}},
     run=runCapacityCommandV1(["run","--memory=2048","--cpu=4","--",...capacityProbe,directory,String(row.memory),String(row.cpu),outer.id],{directory,environment:nested,sample,policy:fast,write:()=>undefined});
    if(row.starts)expect(await run).toBe(7);
    else await expect(run).rejects.toThrow("requires a live reservation");
    expect(existsSync(join(directory,"child")),JSON.stringify(row)).toBe(row.starts);
    expect(rowsV1(directory)).toEqual([outer.id+".json"]);
   });
  }finally{control.dispose();}
 }
});

test("Measured demand closes the loop: runs report their peak, the class learns it, and the next request of that class reserves its learned share while the build tool envelope stays at the default",async()=>{
 const directory=fresh(),learning=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,sampleMaximumAgeMilliseconds:0,heartbeatMilliseconds:20}});
 const reserved:number[]=[],envelopes:number[]=[],lines:string[]=[],ports={directory,policy:learning,strip,write:(line:string)=>lines.push(line),sample:async()=>({host:host({availableMegabytes:30000}),swappedOutMegabytes:0}),observe:async()=>600,now:Date.now};
 for(let index=0;index<5;index++)await withBuildCapacityV1(["run","@x/y:typecheck","--parallel=1"],{LANG:"en_US.UTF-8"},async granted=>{reserved.push(granted.handle!.reservedMegabytes);envelopes.push(granted.handle!.plan.memoryMegabytes);await sleep(120);},ports);
 expect(reserved[0]).toBe(1536+4096);
 expect(reserved.at(-1)!).toBeLessThan(reserved[0]!/2);
 expect(reserved.at(-1)!).toBeGreaterThanOrEqual(learning.estimates.minimumMegabytes);
 expect(reserved.at(-1)!).toBeGreaterThanOrEqual(learning.estimates.nestedPlanFloorMegabytes!);
 expect(new Set(envelopes)).toEqual(new Set([4096]));

 expect(lines.some(line=>/^\[capacity\] run: sized at \d+% of the default from \d+ earlier run\(s\) of its class$/u.test(line))).toBe(true);
 const german:string[]=[];
 await withBuildCapacityV1(["run","@x/y:typecheck","--parallel=1"],{LANG:"de_DE.UTF-8"},async()=>undefined,{...ports,write:line=>german.push(line)});
 expect(german.some(line=>/^\[capacity\] run: auf \d+ % des Standardwerts bemessen, aus \d+ früheren Läufen seiner Klasse$/u.test(line))).toBe(true);
 const other:number[]=[];
 await withBuildCapacityV1(["run","@x/other:typecheck","--parallel=1"],{LANG:"en_US.UTF-8"},async granted=>{other.push(granted.handle!.reservedMegabytes);},ports);
 expect(other[0]).toBeLessThan(reserved[0]!);
},60000);

test("Law: failed, cancelled and non-zero-exit runs teach a class nothing, however high their partial peak, and a completed run records when it peaked",async()=>{
 const directory=fresh(),learning=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,sampleMaximumAgeMilliseconds:0,heartbeatMilliseconds:20}});
 let peak=3000,code:number|undefined=0;
 const ports=()=>({directory,policy:learning,strip,write:()=>undefined,sample:async()=>({host:host({availableMegabytes:30000}),swappedOutMegabytes:0}),observe:async()=>peak,now:Date.now,exitCode:()=>code}),args=["run","@x/y:typecheck","--parallel=1"],samples=()=>(JSON.parse(readFileSync(join(directory,"estimates.json"),"utf8")).classes["run"].samples as {ratioBasisPoints:number;peakAtMilliseconds?:number;activeMilliseconds:number}[]);
 for(let index=0;index<4;index++)await withBuildCapacityV1(args,{LANG:"en_US.UTF-8"},async()=>{await sleep(100);},ports());
 expect(samples().length).toBe(4);
 expect(samples().every(row=>row.peakAtMilliseconds!==undefined&&row.peakAtMilliseconds<=row.activeMilliseconds),"every completed run records when it peaked").toBe(true);
 peak=200;code=1;
 await withBuildCapacityV1(args,{LANG:"en_US.UTF-8"},async()=>{await sleep(100);},ports());
 expect(samples().length,"a run that exited non-zero with a small peak teaches nothing").toBe(4);
 code=0;
 await expect(withBuildCapacityV1(args,{LANG:"en_US.UTF-8"},async()=>{await sleep(100);throw Error("died");},ports())).rejects.toThrow("died");
 expect(samples().length,"a run that threw with a small peak teaches nothing").toBe(4);
 await expect(withBuildCapacityV1(args,{LANG:"en_US.UTF-8"},async()=>{await sleep(60);throw Object.assign(Error("stopped"),{code:"cancelled"});},ports())).rejects.toThrow("stopped");
 expect(samples().length,"a cancelled run with a small peak teaches nothing").toBe(4);
 peak=16000;
 await expect(withBuildCapacityV1(args,{LANG:"en_US.UTF-8"},async()=>{await sleep(100);throw Error("died late");},ports())).rejects.toThrow("died late");
 expect(samples().length,"a failed run whose partial peak exceeds the estimate teaches nothing: no early death can inflate a reservation").toBe(4);
 code=1;
 await withBuildCapacityV1(args,{LANG:"en_US.UTF-8"},async()=>{await sleep(100);},ports());
 expect(samples().length,"a run with a high peak that exited non-zero teaches nothing").toBe(4);
 code=0;peak=3000;
 await withBuildCapacityV1(args,{LANG:"en_US.UTF-8"},async()=>{await sleep(100);},ports());
 expect(samples().length,"a completed run teaches again").toBe(5);
},30000);

test("The floor scales with the memory of the machine, and a 16 GB machine carries several measured runs where the fixed 20 % floor of before admitted one",()=>{
 const floors=Object.fromEntries([8192,16384,32768,65536,131072].map(total=>[total,hostFloorMegabytesV1(BUILD_HOST_CAPACITY_POLICY_V1,{totalMegabytes:total})]));
 const declared=buildPolicy.hostCapacity.memory,derived=Object.fromEntries([8192,16384,32768,65536,131072].map(total=>[total,Math.min(declared.floorMaximumMegabytes,Math.max(declared.floorMinimumMegabytes,Math.floor(total*declared.floorBasisPoints/10000)))]));
 expect(floors).toEqual(derived);
 const totals=Object.keys(floors).map(Number).sort((left,right)=>left-right);
 for(let index=1;index<totals.length;index++)expect(floors[totals[index]!]!).toBeGreaterThanOrEqual(floors[totals[index-1]!]!);
 for(const total of totals)expect(floors[total]!/total).toBeLessThanOrEqual(0.2);
 const before=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,memory:{...buildPolicy.hostCapacity.memory,floorBasisPoints:2000,floorMinimumMegabytes:4096,floorMaximumMegabytes:8192}});
 const sample:HostSampleV1=host({totalMegabytes:16384,availableMegabytes:9000,cores:8,load:null}),ask=buildCapacityAskV1(["run","@x/y:build","--parallel=1"],{},BUILD_HOST_CAPACITY_POLICY_V1)!;
 const base=sizeHostRequestV1(BUILD_HOST_CAPACITY_POLICY_V1,{id:"aaaaaaaa1",operation:ask.operation,preferredJobs:1,kinds:ask.kinds})!;
 const queue=(ratio:number):HostWaiterV1[]=>Array.from({length:6},(_,index)=>({request:{...rampHostRequestV1(base,scaleHostRequestV1(BUILD_HOST_CAPACITY_POLICY_V1,{...base,id:`req${index}aaaaaa`},ratio,16384-2048),{ratioBasisPoints:ratio,rampMilliseconds:300000,samples:5,quick:false})},arrivedAtMs:index,pid:1,startMs:1}));
 const admitted=(policy:typeof before,ratio:number)=>evaluateHostCapacityV1(policy,sample,[],queue(ratio),1_000_000).decisions.filter(row=>row.verdict==="admit").length;
 expect(admitted(before,10000)).toBe(1);
 expect(admitted(BUILD_HOST_CAPACITY_POLICY_V1,10000)).toBe(1);
 expect(admitted(BUILD_HOST_CAPACITY_POLICY_V1,3000),"a learned 30 % reservation admits exactly the ramp slots at once, not the whole burst (the memory those runs really reach is the law in memory-fit)").toBe(BUILD_HOST_CAPACITY_POLICY_V1.memory.maximumRamping);
 const unshrunk=(ratio:number)=>queue(ratio).map(waiter=>({...waiter,request:{...waiter.request,rampSlot:false}}));
 const policy=BUILD_HOST_CAPACITY_POLICY_V1,each=unshrunk(3000)[0]!.request,floor=hostFloorMegabytesV1(policy,sample),budget=Math.floor((sample.totalMegabytes-floor-hostInteractiveReserveMegabytesV1(policy,sample))*policy.memory.budgetBasisPoints/10000);
 const fits=Math.floor(Math.min(sample.availableMegabytes-floor,budget)/(each.fixedMegabytes+each.minimumJobs*each.perJobMegabytes));
 expect(evaluateHostCapacityV1(policy,sample,[],unshrunk(3000),1_000_000).decisions.filter(row=>row.verdict==="admit").length,"without slots the memory above the floor and beside the interactive reserve decides, as far as the queue is long").toBe(Math.min(6,fits));
});

test("A person at a terminal and an explicit interactive standing rank first, agents rank as agents, and the capacity queue reads the one function of the lease queue",()=>{
 const standing=(environment:Record<string,string>,client:string)=>leasePriorityClassV1(environment,{agentSession:client!=="human",interactiveTerminal:client==="human"});
 expect(standing({},"human")).toBe("interactive");
 expect(standing({},"claude")).toBe("agent");
 expect(standing({SEMIO_LEASE_PRIORITY:"interactive"},"codex")).toBe("interactive");
 expect(standing({SEMIO_LEASE_PRIORITY:"background"},"human")).toBe("background");
 expect(standing({SEMIO_LEASE_PRIORITY:"urgent"},"human")).toBe("interactive");
});

test("The grant carries a memory limit equal to its reservation, and a job stopped at that limit makes the next reservation of its class larger instead of smaller",async()=>{
 const learning=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,sampleMaximumAgeMilliseconds:0,heartbeatMilliseconds:20}});
 const sequence=async(kill:boolean)=>{
  const directory=fresh(),reserved:number[]=[],limits:number[]=[],ports={directory,policy:learning,strip,write:()=>undefined,sample:async()=>({host:host({availableMegabytes:30000}),swappedOutMegabytes:0}),observe:async()=>600,now:Date.now};
  for(let index=0;index<5;index++)await withBuildCapacityV1(["run","@x/y:typecheck","--parallel=1"],{LANG:"en_US.UTF-8"},async granted=>{
   reserved.push(granted.handle!.reservedMegabytes);limits.push(granted.limit!.memoryMegabytes);
   expect(granted.limit).toMatchObject({kind:"job",swapMegabytes:0,memoryMegabytes:granted.handle!.reservedMegabytes});
   if(kill)granted.report({kind:"memory-exceeded",enforcement:"cgroup-v2",limitMegabytes:granted.limit!.memoryMegabytes,peakMegabytes:granted.limit!.memoryMegabytes,exitCode:null,signal:"SIGKILL",durationMilliseconds:1});
   await sleep(120);
  },ports);
  expect(limits).toEqual(reserved);
  return reserved;
 };
 const measured=await sequence(false),killed=await sequence(true);
 expect(measured.at(-1)!).toBeLessThan(measured[0]!/2);
 expect(killed.at(-1)!).toBeGreaterThan(measured.at(-1)!*2);
 await withBuildCapacityV1(["cache","status"],{LANG:"en_US.UTF-8"},async granted=>{expect(granted.limit).toBeUndefined();expect(granted.handle).toBeUndefined();granted.report({kind:"ok",enforcement:"fake",limitMegabytes:1,peakMegabytes:1,exitCode:0,signal:null,durationMilliseconds:1});},{directory:fresh(),policy:fast,strip});
},60000);

test("A build whose process the host warden cancelled for memory releases its grant and is admitted again through the gate, instead of failing",async()=>{
 const directory=fresh(),environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8",SEMIO_BUILD_PARALLEL:"10"},lines:string[]=[],reports:string[]=[],grants:number[]=[];
 const folder=join(directory,"warden","cancelled");mkdirSync(folder,{recursive:true});
 const sample=async()=>({host:host({availableMegabytes:14000}),swappedOutMegabytes:0});
 const result=await retryAfterHostWardenCancelV1((attempt,startedMs)=>withBuildCapacityV1(["--tool=bazel","run","@x/y:typecheck","--parallel=10"],environment,async granted=>{
  grants.push(rowsV1(directory).length);
  expect(granted.handle).toBeDefined();
  if(attempt===1){writeFileSync(join(folder,`4711.${startedMs}.json`),JSON.stringify({version:1,pid:4711,start:"s",kind:"cargo",owner:"o",command:"bun ./script.ts generate",megabytes:216,atMs:startedMs+1,reason:"danger",ancestors:[process.pid]}));requireNoHostWardenCancelBelowV1(process.pid,startedMs,directory);}
  return "built";
 },{directory,policy:fast,strip,write:line=>lines.push(line),sample}),{directory,report:line=>reports.push(line),sleep:async()=>undefined});
 expect(result).toBe("built");
 expect(grants,"each attempt held exactly one grant, the first was released before the second").toEqual([1,1]);
 expect(lines.filter(line=>/admitted run with/u.test(line))).toHaveLength(2);
 expect(reports[0]).toContain("queued again for capacity admission");
 expect(readdirSync(join(directory,"grants"))).toHaveLength(0);
});

test("optional disk recovery leaves the capacity queue when its collector cannot run",async()=>{
 const schema=JSON.parse(readFileSync(join(import.meta.dir,"🧫️fixtures/deferred-recovery-capacity.schema.json"),"utf8"));
 using db=new Database(":memory:");
 for(const row of schema.const as readonly {id:string;args:string[];recoveryChild:boolean;deferred:boolean;startsWithCapacity:boolean;outcome:string}[]){
  const directory=fresh(),environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8",...row.recoveryChild?{SEMIO_DISK_RECOVERY_CHILD:"1"}:{},...row.deferred?{SEMIO_DISK_RECOVERY_DEFERRED:"1"}:{}};
  const oracle=db.query("select case when ?1 and ?2 and not ?3 then 'not-admitted' else 'admitted' end outcome").get(row.recoveryChild,row.deferred,row.startsWithCapacity) as {outcome:string};
  let bodies=0,samples=0,outcome="admitted";
  const relief=spyOn(diskAdmission,"admitBuildDiskV1").mockResolvedValue(async()=>{});
  try{
   await withBuildCapacityV1(row.args,environment,async()=>{bodies++;},{directory,policy:fast,strip,write:()=>{},sample:async()=>({host:host({availableMegabytes:samples++>0||row.startsWithCapacity?20000:0}),swappedOutMegabytes:0})});
  }catch(error){if(!hostCapacityNotAdmittedV1(error))throw error;outcome="not-admitted";}
  finally{relief.mockRestore();}
  expect(outcome,row.id).toBe(oracle.outcome);
  expect(outcome,row.id).toBe(row.outcome);
  expect(bodies,row.id).toBe(outcome==="admitted"?1:0);
  expect(readdirSync(join(directory,"queue")),row.id).toEqual([]);
 }
});

test("Law: the install of the repo binary is booked at its own floor however little earlier runs of other classes measured, so its nested build is not starved to one compiler unit",async()=>{
 const directory=fresh(),learning=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,sampleMaximumAgeMilliseconds:0,heartbeatMilliseconds:20}});
 const reserved:Record<string,number[]>={install:[],other:[]},ports={directory,policy:learning,strip,write:()=>undefined,sample:async()=>({host:host({availableMegabytes:30000}),swappedOutMegabytes:0}),observe:async()=>600,now:Date.now};
 for(let index=0;index<6;index++)for(const [name,target] of [["install",HOST_INSTALL_TARGET_V1],["other","@x/y:typecheck"]] as const)await withBuildCapacityV1(["run",target,"--parallel=1"],{LANG:"en_US.UTF-8"},async granted=>{reserved[name]!.push(granted.handle!.reservedMegabytes);await sleep(60);},ports);
 expect(learning.estimates.installFloorMegabytes).toBeGreaterThan(learning.estimates.nestedPlanFloorMegabytes!);
 expect(reserved.install!.at(-1)!).toBeGreaterThanOrEqual(learning.estimates.installFloorMegabytes!);
 expect(reserved.other!.at(-1)!).toBeLessThan(learning.estimates.installFloorMegabytes!);
});
