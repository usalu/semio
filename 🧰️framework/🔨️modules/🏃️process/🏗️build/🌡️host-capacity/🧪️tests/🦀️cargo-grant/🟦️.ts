/** 🦀️ Contract of the Cargo grant: an ad-hoc Cargo invocation of the tool registry is admitted into the one machine-wide ledger, sized by what its subcommand and package really peaked at, limited in jobs by the memory that is left, waits with cancellation and teaches its class only when it succeeded.
 * @see ../../🦀️cargo-grant/🧬️schema/🔣️.json
 * @see ./🐍️oracle/🐍️.py */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {chmodSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {setTimeout as sleep} from "node:timers/promises";
import {estimateHostRatioV1,hostFloorMegabytesV1,evaluateHostCapacityV1,readHostCapacityPolicyV1,readHostEstimateStoreV1,type HostSampleV1} from "../../🟦️.ts";
import {createToolAdmissionV1} from "../../../../🧰️tools/🏃️run/🟦️.ts";
import {CARGO_GRANT_POLICY_V1,boundCargoRequestV1,cargoUnitMegabytesV1,cargoPeakHintOfLineageV1,cargoManifestDirectoryV1,cargoLargestPeakHintV1,cargoRecordedPeakMegabytesV1,cargoReducedStartMegabytesV1,readCargoPeakHintV1,writeCargoPeakHintV1,capCargoGrantJobsV1,cargoMemoryJobsV1,cargoUnitsFittingV1,cargoGrantEnvironmentV1,cargoGrantJobsV1,cargoGrantLineageV1,cargoHostTripleV1,cargoPinnedToolchainV1,readCargoPinnedToolchainV1}from"../../🦀️cargo-grant/🟦️.ts";
import {requirePinnedTestToolV1}from"../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import schema from"../../🦀️cargo-grant/🧬️schema/🔣️.json";
import decision from"../🧫️fixtures/🔣️.json";
import graphCases from "./🧫️fixtures/graph.json";
import cases from"./🧫️fixtures/🔣️.json";

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"cg-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const policy=readHostCapacityPolicyV1({...decision.policy,wait:{...decision.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
const oracle=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url));
const python=(input:unknown):any=>{const result=spawnSync(requirePinnedTestToolV1("python"),["-I",oracle],{input:JSON.stringify(input),encoding:"utf8",maxBuffer:1<<26});expect(result.status,result.stderr).toBe(0);return JSON.parse(result.stdout);};
const triple="aarch64-apple-darwin";

test("the fixtures are valid against the schema",()=>{
 const ajv=new Ajv({strict:false});ajv.addSchema(schema,"grant");
 const check=(definition:string,rows:readonly unknown[])=>{const validate=ajv.getSchema(`grant#/definitions/${definition}`)!;for(const row of rows)expect(validate(row),JSON.stringify(validate.errors)).toBe(true);};
 check("LineageCase",cases.lineage);check("JobsCase",cases.jobs);check("CapCase",cases.caps);check("Toolchain",cases.toolchains);
});

test("lineage, jobs, caps and toolchains are written down exactly",()=>{
 for(const row of cases.lineage)expect(cargoGrantLineageV1(row.arguments),row.name).toEqual(row.lineage);
 for(const row of cases.jobs)expect(cargoGrantJobsV1(row.arguments,row.environment,row.cores),row.name).toBe(row.jobs);
 for(const row of cases.caps)expect(capCargoGrantJobsV1(row.arguments,row.granted),row.name).toEqual(row.capped);
 for(const row of cases.toolchains)expect(cargoPinnedToolchainV1(row.file,row.triple),row.name).toBe(row.toolchain);
});

test("every case and a generated grid agree with the independent Python model, whose TOML parser is a third-party implementation",()=>{
 const environments:Record<string,string>[]=[{},{CARGO_BUILD_JOBS:"5"},{CARGO_BUILD_JOBS:"zero"}];
 const grid:{arguments:string[];environment:Record<string,string>;cores:number;granted:number}[]=[];
 for(const subcommand of["check","test","build","+nightly check"])for(const packageFlag of[[],["-p","a"],["--package=b"],["--workspace"]])for(const jobsFlag of[[],["-j","3"],["-j7"],["--jobs=9"],["--jobs","0"],["--jobs=x"]])for(const tail of[[],["--","-j","2"]])for(const environment of environments)for(const cores of[1,10])for(const granted of[1,4])grid.push({arguments:[...subcommand.split(" "),...packageFlag,...jobsFlag,...tail],environment,cores,granted});
 const answer=python({lineage:[...cases.lineage,...grid],jobs:[...cases.jobs,...grid],caps:[...cases.caps,...grid],toolchains:cases.toolchains});
 [...cases.lineage,...grid].forEach((row,index)=>expect(cargoGrantLineageV1(row.arguments),JSON.stringify(row)).toEqual(answer.lineage[index]));
 [...cases.jobs,...grid].forEach((row,index)=>expect(cargoGrantJobsV1(row.arguments,row.environment,row.cores),JSON.stringify(row)).toBe(answer.jobs[index]));
 [...cases.caps,...grid].forEach((row,index)=>expect(capCargoGrantJobsV1(row.arguments,row.granted),JSON.stringify(row)).toEqual(answer.caps[index]));
 cases.toolchains.forEach((row,index)=>expect(cargoPinnedToolchainV1(row.file,row.triple),row.name).toBe(answer.toolchains[index]));
 expect(grid.length).toBeGreaterThan(1000);
});

test("a build fits its grant: the units follow the memory at the worst case of the largest rustc classes, as the Python model and as written down",()=>{
 const classes={peaks:CARGO_GRANT_POLICY_V1.unitPeakClasses.map(row=>row.megabytes),typical:CARGO_GRANT_POLICY_V1.typicalUnitMegabytes},grid=Array.from({length:240},(_,index)=>({name:String(index),megabytes:index*100,units:1})),answer=python({memory:[...cases.memory,...grid],classes});
 [...cases.memory,...grid].forEach((row,index)=>expect(cargoUnitsFittingV1(row.megabytes),row.name).toBe(answer.memory[index]));
 for(const row of cases.memory)expect(cargoUnitsFittingV1(row.megabytes),row.name).toBe(row.units);
 for(let megabytes=0;megabytes<24000;megabytes+=50)expect(cargoUnitsFittingV1(megabytes)).toBeGreaterThanOrEqual(cargoUnitsFittingV1(Math.max(0,megabytes-50)));
 expect(cargoUnitsFittingV1(3300-1536),"an 8 GB host builds with one rustc at a time").toBe(1);
 expect(cargoMemoryJobsV1(10,5632,0),"ten cores, a 16 GB share").toBe(3);
 expect(cargoMemoryJobsV1(2,20000,1536),"never more than the granted jobs").toBe(2);
 expect(cargoMemoryJobsV1(8,1000,1536),"never below one").toBe(1);
});

test("the authored peak class of a unit is looked up by package, crate with underscores and the kind of its crate types",()=>{
 for(const row of cases.recordedPeaks)expect(cargoRecordedPeakMegabytesV1(row.package,row.crate,row.crateTypes),row.name).toBe(row.megabytes??undefined);
});

test("a peak hint is remembered per package, the largest wins, and never raises what a sizing requires to start",()=>{
 const directory=mkdtempSync(join(tmpdir(),"peak-hints-"));
 try{
  for(const row of cases.peakHints){
   for(const megabytes of row.writes)writeCargoPeakHintV1(directory,"linked",row.package,megabytes);
   expect(readCargoPeakHintV1(directory,"linked",row.package),row.name).toBe(row.read??undefined);
  }
  expect(cargoPeakHintOfLineageV1(directory,["cargo","cargo:test","cargo:test:semio-largest"],"")).toBe(4096);
  const request={fixedMegabytes:1536,perJobMegabytes:300,preferredJobs:4,minimumJobs:1};
  expect(boundCargoRequestV1(request,20000,4096).perJobMegabytes).toBe(4096);
  expect(boundCargoRequestV1(request,20000,4096).minimumMegabytes).toBe(cargoReducedStartMegabytesV1());
  expect(boundCargoRequestV1(request,20000).perJobMegabytes).toBe(1088);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

/** 🏔️ Peak hints stay inside the workspace of the manifest and inside one unit kind, a unit larger than the initial parent grant still sizes the grant, equal to the independent oracle and the Rust twin.
 * @see ./🐍️oracle/peak-hint.py */
test("a class is priced at the largest measured unit of its own workspace and unit kind",()=>{
 const fixture=JSON.parse(readFileSync(fileURLToPath(new URL("./🧫️fixtures/peak-hint-lineage.json",import.meta.url)),"utf8"));
 const directory=mkdtempSync(join(tmpdir(),"lineage-hint-"));
 try{
  for(const row of fixture.records)writeCargoPeakHintV1(directory,row.kind,row.package,row.megabytes);
  const oracle=spawnSync(requirePinnedTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️oracle/peak-hint.py",import.meta.url))],{encoding:"utf8"});
  expect(oracle.status,oracle.stdout+oracle.stderr).toBe(0);
  const expected=JSON.parse(oracle.stdout);
  fixture.cases.forEach((row:any,index:number)=>{
   const hint=cargoPeakHintOfLineageV1(directory,row.lineage,row.locked===false?"":fixture.lock),bounded=boundCargoRequestV1({fixedMegabytes:row.fixedMegabytes,perJobMegabytes:row.declaredPerJobMegabytes,preferredJobs:4,minimumJobs:1},20000,hint,row.subcommand??undefined);
   expect({hintMegabytes:hint??null,perJobMegabytes:bounded.perJobMegabytes,minimumMegabytes:row.fixedMegabytes+bounded.perJobMegabytes},row.name).toEqual(row.expected);
   expect(expected[index],row.name).toEqual(row.expected);
  });
  for(const row of fixture.manifests)expect(cargoManifestDirectoryV1(row.arguments,row.cwd),row.name).toBe(resolve(row.directory));
  const workspace=fixture.cases.find((row:any)=>row.lineage[2]==="cargo:test:workspace").expected;
  expect(workspace.hintMegabytes,"the unit is larger than the initial grant").toBeGreaterThan(fixture.initialGrantMegabytes);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the largest peak hint of a directory is the biggest record any broker left, none for an empty directory",()=>{
 const directory=mkdtempSync(join(tmpdir(),"largest-hint-"));
 try{
  expect(cargoLargestPeakHintV1(directory)).toBeUndefined();
  for(const row of cases.largestPeakHint.writes)writeCargoPeakHintV1(directory,"linked",row.package,row.megabytes);
  expect(cargoLargestPeakHintV1(directory)).toBe(cases.largestPeakHint.largest);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a cargo request is priced and limited by memory: every job at least the typical rustc, the preferred jobs at most the units the ceiling carries, never below the minimum",()=>{
 const request={fixedMegabytes:1536,perJobMegabytes:300,preferredJobs:10,minimumJobs:1};
 const reduced=cargoReducedStartMegabytesV1(),least=(row:{fixedMegabytes:number;perJobMegabytes:number})=>({unitPeakMegabytes:CARGO_GRANT_POLICY_V1.typicalUnitMegabytes,minimumMegabytes:reduced});
 expect(reduced).toBe(CARGO_GRANT_POLICY_V1.orchestration.floorMegabytes+CARGO_GRANT_POLICY_V1.typicalUnitMegabytes);
 expect(boundCargoRequestV1(request,3300)).toEqual({...request,perJobMegabytes:1088,preferredJobs:1,...least({fixedMegabytes:1536,perJobMegabytes:1088})});
 expect(boundCargoRequestV1(request,7168)).toEqual({...request,perJobMegabytes:1088,preferredJobs:3,...least({fixedMegabytes:1536,perJobMegabytes:1088})});
 expect(boundCargoRequestV1({...request,perJobMegabytes:2048,preferredJobs:2},64000)).toEqual({...request,perJobMegabytes:2048,preferredJobs:2,...least({fixedMegabytes:1536,perJobMegabytes:2048})});
 expect(boundCargoRequestV1({...request,fixedMegabytes:500},3300),"a request no larger than its first unit requires all of itself").not.toHaveProperty("minimumMegabytes");
 expect(boundCargoRequestV1(request,0).preferredJobs).toBe(1);
});

test("a run requires only its first unit, however much its class forecasts (vector shared with the Rust sizing and the Python oracle)",()=>{
 const cases=JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)),"🧫️fixtures","reduced-start.json"),"utf8")).cases as readonly {name:string;subcommand:string;fixedMegabytes:number;declaredPerJobMegabytes:number;roomMegabytes:number;expected:{perJobMegabytes:number;minimumMegabytes:number;verdict:string;reservedMegabytes?:number}}[];
 const policy=readHostCapacityPolicyV1(decision.policy as never),now=1_000_000,total=16384;
 for(const row of cases){
  const bound=boundCargoRequestV1({id:"cargo-first-0001",operation:"cargo",priority:"batch" as const,cpuPerJob:1,fixedMegabytes:row.fixedMegabytes,perJobMegabytes:row.declaredPerJobMegabytes,preferredJobs:1,minimumJobs:1},1<<30,undefined,row.subcommand);
  const sample={version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:total,availableMegabytes:hostFloorMegabytesV1(policy,{totalMegabytes:total})+row.roomMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null} as unknown as HostSampleV1;
  const decided=evaluateHostCapacityV1(policy,sample,[],[{request:bound,arrivedAtMs:now-1000,pid:1,startMs:1} as never],now).decisions[0]!;
  expect({perJobMegabytes:bound.perJobMegabytes,minimumMegabytes:bound.minimumMegabytes,verdict:decided.verdict,...decided.verdict==="admit"?{reservedMegabytes:decided.reservedMegabytes}:{}},row.name).toEqual(row.expected);
 }
});

test("a cap never exceeds the grant and never touches the arguments of the test binary",()=>{
 for(const granted of[1,2,5])for(const flag of[["-j","99"],["-j99"],["--jobs=99"],["--jobs","99"]]){
  const capped=capCargoGrantJobsV1(["test",...flag,"--","-j","99"],granted);
  expect(cargoGrantJobsV1(capped,{},10)).toBe(granted);
  expect(capped.slice(capped.indexOf("--"))).toEqual(["--","-j","99"]);
 }
});

test("the pinned toolchain of this repository is resolved, from any directory below it, like the rustup proxy would, and a caller's own choice wins",()=>{
 const here=dirname(fileURLToPath(import.meta.url)),pinned=readCargoPinnedToolchainV1(here,triple);
 expect(pinned).toMatch(/^nightly-\d{4}-\d{2}-\d{2}-aarch64-apple-darwin$/u);
 expect(cargoGrantEnvironmentV1(3,{},here,triple)).toEqual({CARGO_BUILD_JOBS:"3",RUSTUP_TOOLCHAIN:pinned!});
 expect(cargoGrantEnvironmentV1(3,{RUSTUP_TOOLCHAIN:"stable"},here,triple)).toEqual({CARGO_BUILD_JOBS:"3"});
 const bare=fresh();mkdirSync(join(bare,"a","b"),{recursive:true});writeFileSync(join(bare,"rust-toolchain.toml"),'[toolchain]\nchannel = "nightly-2030-01-01"\n');
 expect(readCargoPinnedToolchainV1(join(bare,"a","b"),"x86_64-unknown-linux-gnu")).toBe("nightly-2030-01-01-x86_64-unknown-linux-gnu");
 expect(cargoHostTripleV1("darwin","arm64")).toBe(triple);expect(cargoHostTripleV1("linux","x64")).toBe("x86_64-unknown-linux-gnu");expect(cargoHostTripleV1("win32","x64")).toBe("x86_64-pc-windows-msvc");
 expect(CARGO_GRANT_POLICY_V1.operation).toBe("cargo");
});

const sample=(available:number)=>async()=>({host:{version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:available,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null} as HostSampleV1,swappedOutMegabytes:0});
const ask=(args:readonly string[])=>({tool:"cargo",operation:"cargo",kind:"build" as const,label:"cargo",arguments:args,cwd:dirname(fileURLToPath(import.meta.url))});
const logged:string[]=[],admission=(directory:string,available:number,peak=0)=>createToolAdmissionV1(policy,{directory,environment:{SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"},write:line=>{logged.push(line);},gate:{sample:sample(available),observe:async()=>peak}});

test("the jobs follow the memory that is left above the floor: a roomy host grants more jobs than a tight one, never fewer than one, and the grant is handed over as CARGO_BUILD_JOBS",async()=>{
 const granted:number[]=[];
 for(const available of[16000,12000,8500]){
  await admission(fresh(),available)(ask(["check","-p","a","-j","10"]),async grant=>{granted.push(grant.jobs);expect(grant.environment.CARGO_BUILD_JOBS).toBe(String(grant.jobs));expect(grant.environment.RUSTUP_TOOLCHAIN).toMatch(/^nightly-/u);return{status:0};});
 }
 expect(granted[0]!).toBeGreaterThan(granted[2]!);expect(granted[0]!).toBeGreaterThanOrEqual(granted[1]!);expect(granted[1]!).toBeGreaterThanOrEqual(granted[2]!);expect(granted[2]!).toBeGreaterThanOrEqual(1);expect(granted[0]!).toBeLessThanOrEqual(10);
},30000);

test("a build fits its grant on every host: an 8 GB machine builds with one rustc job whatever -j asks, a 16 GB one with at most three, and the grant is the CARGO_BUILD_JOBS handed over",async()=>{
 const sized=(total:number,cores:number)=>createToolAdmissionV1(policy,{directory:fresh(),environment:{SEMIO_HOST_CAPACITY_DIRECTORY:fresh(),SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:String(total),SEMIO_HOST_CAPACITY_CORES:String(cores),LANG:"en_US.UTF-8"},write:line=>{logged.push(line);},gate:{sample:async()=>({host:{version:1,atMs:Date.now(),platform:"darwin",cores,totalMegabytes:total,availableMegabytes:total,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:8000,openFilesMaximum:245760,attachedImages:null} as HostSampleV1,swappedOutMegabytes:0}),observe:async()=>0}});
 const jobs:Record<string,number>={};
 for(const [name,total,cores] of [["8gb",8192,4],["16gb",16384,10],["64gb",65536,16]] as const)await sized(total,cores)(ask(["check","-p","a","-j","16"]),async grant=>{jobs[name]=grant.jobs;expect(grant.environment.CARGO_BUILD_JOBS).toBe(String(grant.jobs));return{status:0};});
 expect(jobs["8gb"]).toBe(1);
 expect(jobs["16gb"]).toBeGreaterThanOrEqual(2);expect(jobs["16gb"]).toBeLessThanOrEqual(3);
 expect(jobs["64gb"]).toBeGreaterThanOrEqual(jobs["16gb"]!);expect(jobs["64gb"]).toBeLessThanOrEqual(16);
},30000);

test("a grant writes what it measured about itself beside its row, not into it: older readers still read the row, the sidecar goes with the grant",async()=>{
 const directory=fresh();let row:Record<string,unknown>={},stats:Record<string,unknown>={},path="";
 await admission(directory,16000,3000)(ask(["check","-p","a","-j","1"]),async grant=>{
  const id=grant.environment.SEMIO_HOST_CAPACITY_GRANT!;path=join(directory,"grants",`${id}.stats`);
  for(let wait=0;wait<100&&!(()=>{try{stats=JSON.parse(readFileSync(path,"utf8"));return (stats.observations as number)>=2;}catch{return false;}})();wait++)await sleep(20);
  row=JSON.parse(readFileSync(join(directory,"grants",`${id}.json`),"utf8"));return{status:0};
 });
 expect(stats).toMatchObject({peakMegabytes:3000,deviationMegabytes:0});expect(stats.observations as number).toBeGreaterThanOrEqual(2);
 expect(Object.keys(row)).not.toContain("peakMegabytes");expect(Object.keys(row)).not.toContain("observations");expect(Object.keys(row)).not.toContain("deviationMegabytes");
 expect(()=>readFileSync(path,"utf8")).toThrow();
},30000);

test("a successful run teaches the class of its own package, a failed or a signalled run teaches nothing, and another package borrows only the class above it",async()=>{
 const directory=fresh(),now=Date.now();
 await admission(directory,16000,3000)(ask(["check","-p","heavy"]),async()=>{await sleep(80);return{status:0};});
 await admission(directory,16000,90)(ask(["check","-p","light"]),async()=>{await sleep(80);return{status:0};});
 await admission(directory,16000,9000)(ask(["check","-p","broken"]),async()=>{await sleep(80);return{status:101};});
 await admission(directory,16000,9000)(ask(["check","-p","killed"]),async()=>{await sleep(80);return{status:null,signal:"SIGKILL"};});
 const store=readHostEstimateStoreV1(directory);
 expect(Object.keys(store.classes).filter(name=>name.startsWith("cargo")).sort()).toEqual(["cargo","cargo:check","cargo:check:heavy","cargo:check:light"]);
 const ratio=(lineage:readonly string[])=>estimateHostRatioV1(policy,store,lineage,now).ratioBasisPoints;
 expect(ratio(["cargo","cargo:check","cargo:check:heavy"])).toBeGreaterThan(ratio(["cargo","cargo:check","cargo:check:light"]));
},30000);

test("a learned heavy crate starts beside a light one as soon as its first unit fits, however much it forecasts",async()=>{
 const directory=fresh();
 for(let index=0;index<4;index++){logged.length=0;await admission(directory,16000,3500)(ask(["check","-p","heavy","-j","1"]),async()=>{await sleep(80);return{status:0};});await admission(directory,16000,120)(ask(["check","-p","light","-j","1"]),async()=>{await sleep(80);return{status:0};});}
 const order:string[]=[];
 const light=admission(directory,8900)(ask(["check","-p","light","-j","1"]),async()=>{order.push("light:start");await sleep(120);order.push("light:end");return{status:0};});
 await sleep(40);
 const heavy=admission(directory,8900)(ask(["check","-p","heavy","-j","1"]),async()=>{order.push("heavy:start");await sleep(10);order.push("heavy:end");return{status:0};});
 await Promise.all([light,heavy]);
 expect(order.indexOf("heavy:start"),logged.join("\n")).toBeLessThan(order.indexOf("light:end"));
},30000);

test("admission waits while memory is short, reports progress, and a cancellation stops the wait without starting the work",async()=>{
 const directory=fresh(),abort=new AbortController(),lines:string[]=[];let started=false;
 const wait=createToolAdmissionV1(policy,{directory,environment:{SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"},write:line=>{lines.push(line);},gate:{sample:sample(500),observe:async()=>0}})(ask(["check"]),async()=>{started=true;return{status:0};},abort.signal);
 const outcome=wait.then(()=>"done",()=>"stopped");
 await sleep(150);abort.abort();
 expect(await outcome).toBe("stopped");expect(started).toBe(false);expect(lines.some(line=>/waiting|wait/iu.test(line))).toBe(true);
},30000);

test("two independent invocations share one ledger: while one holds most of the memory the other waits, and both finish",async()=>{
 const directory=fresh(),order:string[]=[];
 const one=admission(directory,9000)(ask(["check","-p","one","-j","10"]),async grant=>{order.push(`one:start:${grant.jobs}`);await sleep(150);order.push("one:end");return{status:0};});
 await sleep(40);
 const two=admission(directory,9000)(ask(["check","-p","two","-j","10"]),async grant=>{order.push(`two:start:${grant.jobs}`);order.push("two:end");return{status:0};});
 await Promise.all([one,two]);
 expect(order.filter(row=>row.endsWith(":end")).length).toBe(2);
 const oneStarted=Number(order[0]!.split(":")[2]);expect(oneStarted).toBeLessThan(10);
},30000);

test.skipIf(process.platform==="win32")("the managed cargo entry sends every compiling subcommand through the Cargo ingress gate and every other one through the tool registry, whatever its arguments",()=>{
 const shim=fileURLToPath(new URL("../../../../../../🛍️products/🦑️repo/🔨️modules/🚀️launcher/🚪️shims/cargo",import.meta.url)),directory=fresh(),record=join(directory,"called.json");
 writeFileSync(join(directory,"repo"),`#!/bin/sh\n"${process.execPath}" -e 'require("fs").writeFileSync(process.argv[1],JSON.stringify(process.argv.slice(2)))' "${record}" "$@"\n`);chmodSync(join(directory,"repo"),0o755);
 for(const row of cases.shims){
  const result=spawnSync(shim,row.arguments,{env:{PATH:`${directory}:${process.env.PATH}`},encoding:"utf8"});
  expect(result.status,result.stderr).toBe(0);expect(JSON.parse(readFileSync(record,"utf8")),row.name).toEqual(row.called);
 }
});

const shimDirectory=fileURLToPath(new URL("../../../../../../🛍️products/🦑️repo/🔨️modules/🚀️launcher/🚪️shims/",import.meta.url));
const compilingOf=(posix:string):string[]=>/^\s*([a-z|]+)\)\s*$/mu.exec(posix)![1]!.split("|");

test("the Windows entry maps every command line like the POSIX entry: same compiling subcommands, same two targets, read with cmd's own rules (percent expansion, quote stripping, case-sensitive string comparison)",()=>{
 const posix=readFileSync(join(shimDirectory,"cargo"),"utf8"),batch=readFileSync(join(shimDirectory,"cargo.cmd"),"utf8");
 const listed=/for %%c in \(([^)]*)\) do if "%~1"=="%%c"/u.exec(batch)![1]!.split(" ").filter(Boolean);
 expect([...listed].sort()).toEqual([...compilingOf(posix)].sort());
 expect(batch).toContain("set SEMIO_CARGO_STORE=isolated");expect(batch).toContain("set SEMIO_BUILD_MODE=prototype");
 const gate=/^\s*(repo cargo [^\r\n]*)$/mu.exec(batch)![1]!,registry=/^(repo tools exec cargo [^\r\n]*)$/mu.exec(batch)![1]!;
 expect(gate).toBe('repo cargo "--store=%SEMIO_CARGO_STORE%" "--configuration=%SEMIO_BUILD_MODE%" -- %*');expect(registry).toBe("repo tools exec cargo -- %*");
 const run=(line:readonly string[]):readonly string[]=>{
  const first=(line[0]??"").replace(/^"(.*)"$/u,"$1"),expand=(template:string):string[]=>template.replace(/^repo /u,"").split(" ").flatMap(token=>token==="%*"?[...line]:[token.replace(/^"(.*)"$/u,"$1").replace("%SEMIO_CARGO_STORE%","isolated").replace("%SEMIO_BUILD_MODE%","prototype")]);
  return expand(listed.includes(first)?gate:registry);
 };
 for(const row of cases.shims)expect(run(row.arguments),row.name).toEqual(row.called);
 expect(run(["Build"]),"cmd compares strings case-sensitively without /i, like the POSIX case").toEqual(["tools","exec","cargo","--","Build"]);
 expect(run(['"build"']),"quotes around the first argument are stripped by %~1").toEqual(["cargo","--store=isolated","--configuration=prototype","--",'"build"']);
});

test.skipIf(process.platform!=="win32")("on Windows the batch entry itself calls repo with the mapped arguments",()=>{
 const directory=fresh(),record=join(directory,"called.json");
 writeFileSync(join(directory,"repo.cmd"),`@"${process.execPath}" -e "require('fs').writeFileSync(process.argv[1],JSON.stringify(process.argv.slice(2)))" "${record}" %*\r\n`);
 for(const row of cases.shims){
  const result=spawnSync("cmd.exe",["/d","/c",join(shimDirectory,"cargo.cmd"),...row.arguments],{env:{...process.env,PATH:`${directory};${process.env.PATH}`},encoding:"utf8"});
  expect(result.status,result.stderr).toBe(0);expect(JSON.parse(readFileSync(record,"utf8")),row.name).toEqual(row.called);
 }
});


test("an admitted graph reserves the largest runnable compiler targets including duplicate variants",()=>{
 const oracle=python({graphs:graphCases,policy:CARGO_GRANT_POLICY_V1});
 for(const [index,row] of graphCases.entries()){
  expect(oracle.graphs[index],row.case).toBe(row.jobs);
  expect(cargoUnitsFittingV1(row.budget,row.targets),row.case).toBe(row.jobs);
 }
});

test("a cargo build whose learned class reserves more than the host can ever give is admitted with a reduced start instead of queueing for ever, while a build that fits is admitted in full",()=>{
 const policy=readHostCapacityPolicyV1(decision.policy as never),now=1_000_000,total=16384;
 const sample=(availableMegabytes:number,unmanagedMegabytes?:number):HostSampleV1=>({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:total,availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null,...unmanagedMegabytes===undefined?{}:{unmanagedMegabytes}}) as never;
 const asked={id:"cargo-wait-0001",operation:"cargo",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:8563,perJobMegabytes:1088,cpuPerJob:1};
 const bound=boundCargoRequestV1(asked,total),waiter=(request:typeof bound)=>({request,arrivedAtMs:now-3_600_000,pid:1,startMs:1}) as never;
 expect(bound.fixedMegabytes+bound.perJobMegabytes).toBe(9651);
 const crowded=sample(6500,6800),plain=evaluateHostCapacityV1(policy,crowded,[],[waiter(asked as never)],now).decisions[0]!,reduced=evaluateHostCapacityV1(policy,crowded,[],[waiter(bound)],now).decisions[0]!;
 expect(plain.verdict,"without a reduced start the request queues behind memory nobody will free").toBe("wait");
 expect(reduced.verdict).toBe("admit");expect(reduced.reason).toBe("shrunk");
 expect(reduced.reservedMegabytes).toBeGreaterThanOrEqual(bound.minimumMegabytes!);expect(reduced.reservedMegabytes).toBeLessThan(9651);
 const roomy=sample(14000),full=evaluateHostCapacityV1(policy,roomy,[],[waiter(bound)],now).decisions[0]!;
 expect(full.verdict).toBe("admit");expect(full.reservedMegabytes).toBe(9651);
});

test("a check unit is charged the learned subcommand unit and every other subcommand the typical one",()=>{
 const request={fixedMegabytes:1536,perJobMegabytes:300,preferredJobs:4,minimumJobs:1};
 expect(cargoUnitMegabytesV1("check")).toBe(640);
 expect(cargoUnitMegabytesV1("test")).toBe(CARGO_GRANT_POLICY_V1.typicalUnitMegabytes);
 expect(cargoUnitMegabytesV1()).toBe(CARGO_GRANT_POLICY_V1.typicalUnitMegabytes);
 expect(boundCargoRequestV1(request,20000,undefined,"check").perJobMegabytes).toBe(640);
 expect(boundCargoRequestV1(request,20000,4096,"check").perJobMegabytes,"a peak hint outranks the learned unit").toBe(4096);
 expect(cargoReducedStartMegabytesV1("check")).toBe(CARGO_GRANT_POLICY_V1.orchestration.floorMegabytes+640);
});
