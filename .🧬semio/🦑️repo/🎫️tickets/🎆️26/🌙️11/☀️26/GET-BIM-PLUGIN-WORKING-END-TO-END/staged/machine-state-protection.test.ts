import {describe,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {MACHINE_STATE_PROTECTION_V1,MACHINE_STATE_PROTOCOL_V1,machineStateChooseV1,machineStateDeclareV1,machineStateOptInV1,machineStateDefaultDirectoryV1,machineStateExecProbeV1,machineStateMarkerClassifyV1,machineStateMarkerPathV1,machineStateMarkerReadV1,machineStateProbeProgramV1,machineStateProtectedV1,machineStateProvisionedV1,machineStateResolveV1} from "../🟦️.ts";
import decision from "./🧫️fixtures/decision.json" with {type:"json"};
import fixture from "./🧫️fixtures/protection.json" with {type:"json"};

/** 🛡️ Image volumes in macOS privacy-protected folders hang every exec: the classification is language-agnostic data, the probe turns a hang into a bilingual diagnostic. */
describe("machine state protection",()=>{
 test("every fixture case is classified as authored",()=>{
  for(const row of fixture.cases)expect([row.path,machineStateProtectedV1(row.path,row.platform,fixture.home)]).toEqual([row.path,row.protected]);
 });
 test("the default directory is outside every protected folder, deterministic and short",()=>{
  const d=fixture.default,a=machineStateDefaultDirectoryV1(d.root,d.platform,fixture.home)!;
  expect(a.startsWith(d.prefix)).toBe(true);expect(a.slice(d.prefix.length)).toMatch(new RegExp("^[a-f0-9]{"+d.hashCharacters+"}$"));
  expect(machineStateProtectedV1(a,d.platform,fixture.home)).toBe(false);expect(a.length).toBeLessThanOrEqual(120);
  expect(machineStateDefaultDirectoryV1(d.root,d.platform,fixture.home)).toBe(a);
  expect(machineStateDefaultDirectoryV1(fixture.unprotectedDefault.root,fixture.unprotectedDefault.platform,fixture.home)).toBeUndefined();
 });
 test("declare fills an empty environment, never overrides a declaration",()=>{
  const d=fixture.default,environment:Record<string,string|undefined>={};
  expect(machineStateDeclareV1(d.root,environment,d.platform,fixture.home)).toBe(environment[MACHINE_STATE_PROTOCOL_V1.environment]);
  const own:Record<string,string|undefined>={[MACHINE_STATE_PROTOCOL_V1.environment]:"/machines/one"};
  expect(machineStateDeclareV1(d.root,own,d.platform,fixture.home)).toBe("/machines/one");expect(own[MACHINE_STATE_PROTOCOL_V1.environment]).toBe("/machines/one");
  const free:Record<string,string|undefined>={};expect(machineStateDeclareV1(fixture.unprotectedDefault.root,free,"darwin",fixture.home)).toBeUndefined();expect(free).toEqual({});
 });
 test("every provisioned fixture case is classified as authored",()=>{
  for(const row of fixture.provisioned){
   const root=mkdtempSync(join(tmpdir(),"provisioned-"));
   try{for(const entry of row.directories)mkdirSync(join(root,entry),{recursive:true});for(const entry of row.files)writeFileSync(join(root,entry),"");expect([row,machineStateProvisionedV1(root)]).toEqual([row,row.provisioned]);}
   finally{rmSync(root,{recursive:true,force:true});}
  }
 });
 test("a protected checkout that already holds provisioned state keeps it",()=>{
  const home=realpathSync(mkdtempSync(join(tmpdir(),"home-"))),root=join(home,"Documents","semio");
  try{
   mkdirSync(root,{recursive:true});const fresh:Record<string,string|undefined>={};
   expect(machineStateProvisionedV1(root)).toBe(false);expect(machineStateDeclareV1(root,fresh,"darwin",home)).toBe(machineStateDefaultDirectoryV1(root,"darwin",home));
   mkdirSync(join(root,...MACHINE_STATE_PROTECTION_V1.provisioned),{recursive:true});const kept:Record<string,string|undefined>={};
   expect(machineStateProvisionedV1(root)).toBe(true);expect(machineStateDeclareV1(root,kept,"darwin",home)).toBeUndefined();expect(kept).toEqual({});
  }finally{rmSync(home,{recursive:true,force:true});}
 });
 test("a machine opt-in file declares the state directory, also for a checkout with provisioned state, and never overrides a declaration",()=>{
  const home=realpathSync(mkdtempSync(join(tmpdir(),"optin-"))),root=join(home,"Documents","semio"),state=join(home,"state","one");
  try{
   mkdirSync(join(root,...MACHINE_STATE_PROTECTION_V1.provisioned),{recursive:true});
   const none:Record<string,string|undefined>={};expect(machineStateOptInV1(none,"darwin",home)).toBeUndefined();expect(machineStateDeclareV1(root,none,"darwin",home)).toBeUndefined();
   const folder=join(home,".config",MACHINE_STATE_PROTOCOL_V1.optIn.folder);mkdirSync(folder,{recursive:true});
   writeFileSync(join(folder,MACHINE_STATE_PROTOCOL_V1.optIn.file),state+"\n");
   const declared:Record<string,string|undefined>={};expect(machineStateDeclareV1(root,declared,"linux",home)).toBe(state);expect(declared[MACHINE_STATE_PROTOCOL_V1.environment]).toBe(state);
   const own:Record<string,string|undefined>={[MACHINE_STATE_PROTOCOL_V1.environment]:"/machines/one"};expect(machineStateDeclareV1(root,own,"linux",home)).toBe("/machines/one");
   writeFileSync(join(folder,MACHINE_STATE_PROTOCOL_V1.optIn.file),"relative/path\n");expect(machineStateOptInV1({},"linux",home)).toBeUndefined();
   writeFileSync(join(folder,MACHINE_STATE_PROTOCOL_V1.optIn.file),"/"+"x".repeat(MACHINE_STATE_PROTOCOL_V1.maximumDirectoryCharacters)+"\n");expect(machineStateOptInV1({},"linux",home)).toBeUndefined();
   const custom=join(home,"cfg","semio");mkdirSync(custom,{recursive:true});writeFileSync(join(custom,MACHINE_STATE_PROTOCOL_V1.optIn.file),state);
   expect(machineStateOptInV1({XDG_CONFIG_HOME:join(home,"cfg")},"linux",home)).toBe(state);
   const win=join(home,"roaming","semio");mkdirSync(win,{recursive:true});writeFileSync(join(win,MACHINE_STATE_PROTOCOL_V1.optIn.file),"/win/state");
   expect(machineStateOptInV1({APPDATA:join(home,"roaming")},"win32",home)).toBe("/win/state");
  }finally{rmSync(home,{recursive:true,force:true});}
 });
 test("the probe program is the first pinned bun of the tools image",()=>{
  const state=mkdtempSync(join(tmpdir(),"probe-"));try{expect(machineStateProbeProgramV1(state)).toBeUndefined();}finally{rmSync(state,{recursive:true,force:true});}
 });
 test("a program that never exits is a bilingual hung diagnostic within the budget",async()=>{
  const started=Date.now(),never=((()=>{const child=new (require("node:events").EventEmitter)();child.kill=()=>true;return child;}) as unknown) as never,
   result=await machineStateExecProbeV1("/x/b/t/m/bun/h/bun",{milliseconds:50,spawnProgram:never,folder:"/Users/ada/Documents",state:"/s"});
  expect(result.ok).toBe(false);if(!result.ok){expect(result.reason).toBe("hung");expect(result.message).toContain("did not start within 1 s");expect(result.message).toContain("nicht gestartet");expect(result.message).toContain("/Users/ada/Documents");}
  expect(Date.now()-started).toBeLessThan(2000);
 });
 test("a program that exits zero is ok, a missing one is a failed diagnostic",async()=>{
  const directory=mkdtempSync(join(tmpdir(),"probe-"));try{
   if(process.platform!=="win32"){const good=join(directory,"good");writeFileSync(good,"#!/bin/sh\nexit 0\n");chmodSync(good,0o755);expect(await machineStateExecProbeV1(good,{milliseconds:5000})).toEqual({ok:true});}
   const missing=await machineStateExecProbeV1(join(directory,"missing"),{milliseconds:5000,language:"en"});expect(missing.ok).toBe(false);if(!missing.ok)expect(missing.reason).toBe("failed");
  }finally{rmSync(directory,{recursive:true,force:true});}
 });
});

/** 🧮️ Where a machine keeps its state is decided by language-agnostic cases (declaration, protection, provisioned state, marker, probe); the independent Python oracle must agree with them. */
describe("machine state decision",()=>{
 for(const row of decision.cases)test(row.name,()=>{
  expect(machineStateChooseV1(row.facts as never)).toEqual(row.expected as never);
 });
 for(const row of decision.markers)test("marker: "+row.name,()=>{expect(machineStateMarkerClassifyV1(row.text??undefined,row.now)).toBe(row.expected);});
 test("the independent oracle agrees with every case",()=>{
  const run=spawnSync("python3",["-I",join(import.meta.dirname,"🐍️protection.py")]);
  expect([run.status,String(run.stdout)]).toEqual([0,""]);
 });
 test("a marker is fresh for a day, stale afterwards or when unreadable, never from the future",()=>{
  const directory=mkdtempSync(join(tmpdir(),"marker-")),path=join(directory,"m.json"),max=MACHINE_STATE_PROTECTION_V1.marker.maximumAgeMilliseconds;
  try{
   expect(machineStateMarkerReadV1(path,1000)).toBe("none");
   writeFileSync(path,JSON.stringify({choice:"default",checkedMilliseconds:1000}));
   expect(machineStateMarkerReadV1(path,1000)).toBe("fresh");expect(machineStateMarkerReadV1(path,1000+max)).toBe("fresh");
   expect(machineStateMarkerReadV1(path,1001+max)).toBe("stale");expect(machineStateMarkerReadV1(path,999)).toBe("stale");
   writeFileSync(path,"{");expect(machineStateMarkerReadV1(path,1000)).toBe("stale");
   writeFileSync(path,JSON.stringify({choice:"checkout",checkedMilliseconds:1000}));expect(machineStateMarkerReadV1(path,1000)).toBe("stale");
  }finally{rmSync(directory,{recursive:true,force:true});}
 });
 test("a protected checkout is switched once on a hung probe, remembered, silent while fresh and re-probed when stale",async()=>{
  const home=realpathSync(mkdtempSync(join(tmpdir(),"home-"))),root=join(home,"Documents","semio"),name=MACHINE_STATE_PROTOCOL_V1.environment,now=1_000_000;
  try{
   mkdirSync(join(root,".cache","b","t","m","bun","h"),{recursive:true});writeFileSync(join(root,".cache","b","t","m","bun","h","bun"),"");
   const marker=machineStateMarkerPathV1(root,"darwin",home)!,chosen=machineStateDefaultDirectoryV1(root,"darwin",home)!;
   let probes=0,answer:Awaited<ReturnType<typeof machineStateExecProbeV1>>={ok:false,reason:"hung",message:"hung"};
   const probe=(async()=>{probes++;return answer;}) as typeof machineStateExecProbeV1,run=async(at:number)=>{const environment:Record<string,string|undefined>={};const result=await machineStateResolveV1(root,{environment,platform:"darwin",home,now:at,language:"both",probe});return {result,environment};};
   const first=await run(now);
   expect(first.result.directory).toBe(chosen);expect(first.environment[name]).toBe(chosen);expect(first.result.notice).toContain("did not start within 8 s");expect(first.result.notice).toContain("nicht gestartet");expect(probes).toBe(1);
   expect(JSON.parse(readFileSync(marker,"utf8"))).toEqual({choice:"default",checkedMilliseconds:now});
   expect(existsSync(join(root,".cache","b"))).toBe(true);expect(existsSync(chosen)).toBe(false);
   const second=await run(now+1000);
   expect(second.environment[name]).toBe(chosen);expect(second.result.notice).toBeUndefined();expect(probes).toBe(1);
   answer={ok:true};const third=await run(now+MACHINE_STATE_PROTECTION_V1.marker.maximumAgeMilliseconds+1);
   expect(probes).toBe(2);expect(third.environment[name]).toBeUndefined();expect(third.result.directory).toBeUndefined();expect(existsSync(marker)).toBe(false);
   answer={ok:false,reason:"failed",message:"broken"};const fourth=await run(now);
   expect(fourth.result.failure).toBe("broken");expect(fourth.environment[name]).toBeUndefined();expect(existsSync(marker)).toBe(false);
   const declared:Record<string,string|undefined>={[name]:"/machines/one"};
   expect((await machineStateResolveV1(root,{environment:declared,platform:"darwin",home,now,probe})).directory).toBe("/machines/one");expect(probes).toBe(3);
  }finally{rmSync(home,{recursive:true,force:true});}
 });
 test("a checkout outside a protected folder never probes and never writes a marker",async()=>{
  const home=realpathSync(mkdtempSync(join(tmpdir(),"home-"))),root=join(home,"dev","semio");
  try{
   mkdirSync(join(root,".cache","b"),{recursive:true});let probes=0;const environment:Record<string,string|undefined>={};
   const result=await machineStateResolveV1(root,{environment,platform:"darwin",home,probe:(async()=>{probes++;return {ok:true};}) as typeof machineStateExecProbeV1});
   expect(result).toEqual({directory:undefined});expect(probes).toBe(0);expect(environment).toEqual({});expect(machineStateMarkerPathV1(root,"darwin",home)).toBeUndefined();
  }finally{rmSync(home,{recursive:true,force:true});}
 });
});
