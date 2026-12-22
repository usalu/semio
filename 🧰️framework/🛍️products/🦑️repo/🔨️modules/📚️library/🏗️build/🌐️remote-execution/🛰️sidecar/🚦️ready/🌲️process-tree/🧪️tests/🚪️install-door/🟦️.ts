/** 🚪️ Contract: a stage that waits at the install door (`reinstall.lock`) is judged by its holder, not by its own silent log. The waiting line only counts seconds and the holder runs outside the stage tree, so the supervisor reads the holder record and the progress record of the door and samples the holder's tree itself: a progressing holder exempts the wait from the stall stop at any length within the door's bound, a silent, gone or bound one is named in the stop. The authored vectors, an independent Python model on the same vectors, and a psutil oracle against a real lock held by a CPU-burning child (running, paused, holder dead while a survivor keeps the lock) give the same answers.
 * @see ../../🟦️.ts `readyInstallDoorCustodyV1` @see ./🐍️.py @see ./🔬️oracle.py */
import{afterAll,expect,test}from"bun:test";
import{spawn,spawnSync}from"node:child_process";
import{chmodSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{testPythonV1}from"../../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import{READY_INSTALL_DOOR_NUMBERS_V1 as N,READY_INSTALL_DOOR_POLICY_V1 as D,READY_TREE_POLICY_V1 as P,readyInstallDoorCpuStepV1,readyInstallDoorCustodyV1,readyInstallDoorLineV1,readyInstallDoorTreeCpuV1,readyInstallDoorWaitOfV1,readyStallTrackerV1,readyStalledV1,readyWaitLineV1,type ReadyInstallDoorCpuV1,type ReadyInstallDoorFilesV1,type ReadyProcessV1}from"../../🟦️.ts";
import{READY_STAGES_V1 as STAGES,runReadyStageV1}from"../../../🟦️.ts";
import{currentLauncherScriptV1}from"../../../🧪️tests/🧫️fixtures/🟦️.ts";

type Case={name:string};
type Step={atS:number;lines:string[];files:ReadyInstallDoorFilesV1;table:ReadyProcessV1[];cpuMs:number|null};
const here=(name:string)=>fileURLToPath(new URL(name,import.meta.url));
const fixture=JSON.parse(readFileSync(here("./🔣️.json"),"utf8")) as {waits:(Case&{lines:string[];expected:number|null})[];cpu:(Case&{prior:ReadyInstallDoorCpuV1|null;sample:{pid:number;cpuMs:number;nowMs:number};expected:unknown})[];subtree:(Case&{rows?:string;table?:ReadyProcessV1[];pid:number;expected:number|null})[];custody:(Case&{waitedSeconds:number;files:ReadyInstallDoorFilesV1;table:ReadyProcessV1[];cpu:ReadyInstallDoorCpuV1|null;nowMs:number;expected:unknown})[];rounds:(Case&{steps:Step[];expected:unknown})[]};
const T=1_800_000_000_000;
const rounds=(steps:readonly Step[])=>{
 const tracker=readyStallTrackerV1();let last:number|undefined,cpu:ReadyInstallDoorCpuV1|null=null;
 return steps.map(step=>{
  const now=T+step.atS*1000;
  if(tracker.observe(step.lines)||last===undefined)last=now;
  const waited=readyInstallDoorWaitOfV1(step.lines),holder=step.files.holder;
  if(waited!==undefined&&holder!==null&&step.cpuMs!==null)cpu=readyInstallDoorCpuStepV1(cpu,{pid:holder.pid,cpuMs:step.cpuMs,nowMs:now});
  const kind=waited===undefined?null:readyInstallDoorCustodyV1({waitedSeconds:waited,files:step.files,table:step.table,cpu,nowMs:now}).kind;
  return{kind,stop:readyStalledV1(now-last,P,kind==="progressing")};
 });
};
const ours={
 waits:fixture.waits.map(row=>readyInstallDoorWaitOfV1(row.lines)??null),
 cpu:fixture.cpu.map(row=>readyInstallDoorCpuStepV1(row.prior,row.sample)),
 subtree:fixture.subtree.map(row=>readyInstallDoorTreeCpuV1(row)),
 custody:fixture.custody.map(row=>readyInstallDoorCustodyV1(row)),
 rounds:fixture.rounds.map(row=>rounds(row.steps)),
};

test("every authored case has the authored answer",()=>{
 for(const key of Object.keys(ours) as (keyof typeof ours)[])fixture[key].forEach((row,index)=>expect(JSON.parse(JSON.stringify(ours[key][index])),`${key}: ${row.name}`).toEqual(row.expected as never));
});

test("an independent Python model gives the same answers on the same vectors",()=>{
 const run=spawnSync(testPythonV1()??"python3",["-I",here("./🐍️.py"),here("../../🧬️schema/🔣️.json"),here("../../../../../../⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json"),here("./🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(JSON.parse(JSON.stringify(ours)));
});

test("the door line is a wait line in both languages, never progress, and its numbers are the door's own",()=>{
 const line=(seconds:number)=>`Waiting for the repo install, ${seconds} s elapsed (Ctrl-C cancels). / Warte auf die repo-Installation, ${seconds} s vergangen (Strg-C bricht ab).`;
 expect(readyWaitLineV1(line(10))).toBe(true);expect(readyWaitLineV1("Warte auf die repo-Installation, 10 s vergangen (Strg-C bricht ab).")).toBe(true);
 const tracker=readyStallTrackerV1();expect(tracker.observe([line(10)])).toBe(true);for(const seconds of[20,600,3590])expect(tracker.observe([line(seconds)])).toBe(false);
 expect(N).toEqual({stuckSeconds:900,progressSampleSeconds:5,maximumWaitSeconds:3600,progressCpuMilliseconds:2000});
 expect(D.freshMilliseconds).toBeLessThanOrEqual(P.capacityWaitFreshMilliseconds);
});

test("every stop line names the holder in both languages with no placeholder left",()=>{
 for(const kind of["silent","gone","bound"] as const){
  const text=readyInstallDoorLineV1(kind,{stage:"repo-mcp",waited:640,pid:16917,command:"repo run repo-mcp:install",since:"2026-12-20T21:03:09.000Z",silent:950,seconds:30,count:1,maximum:5}),[en,de]=text.split(" / ");
  for(const half of[en!,de!]){expect(half).toContain("16917");expect(half).toContain("repo-mcp");expect(half).not.toContain("{");expect(half).not.toContain("?");}
  expect(en).not.toBe(de);
 }
});

const posix=process.platform==="win32"?test.skip:test;
posix("a psutil oracle against a real lock held by a CPU-burning child gives the same verdict while running, paused, and with the holder dead and the lock still held",()=>{
 const python=testPythonV1();
 expect(python,"the locked Python environment with psutil is required for the oracle").not.toBeNull();
 const run=spawnSync(python!,["-I",here("./🔬️oracle.py"),process.execPath,here("./🔭️probe.ts")],{encoding:"utf8",timeout:120_000});
 expect(run.status,run.stdout+run.stderr).toBe(0);
 const phases=JSON.parse(run.stdout.trim().split("\n").at(-1)!) as {phase:string;oracle:string;probe:string;lockHeld:boolean}[];
 expect(phases.map(row=>[row.phase,row.oracle])).toEqual([["running","progressing"],["paused","silent"],["holder-dead","gone"]]);
 for(const row of phases)expect(row.probe,row.phase).toBe(row.oracle);
 expect(phases.every(row=>row.lockHeld)).toBe(true);
},150_000);

const scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const temp=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`install-door-${label}-`));scratch.push(path);return path;};
const doorLine="Waiting for the repo install, ${i} s elapsed (Ctrl-C cancels). / Warte auf die repo-Installation, ${i} s vergangen (Strg-C bricht ab).";
const waiter=(iterations:number)=>{const home=temp("home"),bin=join(home,".local","bin");mkdirSync(bin,{recursive:true});writeFileSync(join(bin,"repo"),currentLauncherScriptV1(`#!/bin/sh\n"${process.execPath}" -e 'let i=0;const t=setInterval(()=>{i+=10;console.log(${doorLine.split("${i}").map(part=>JSON.stringify(part)).join("+i+")});if(i>=${iterations*10})clearInterval(t);},300);'\n`));chmodSync(join(bin,"repo"),0o755);return home;};
const door=(pid:number)=>{const directory=temp("root");writeFileSync(join(directory,"reinstall.lock"),JSON.stringify({pid,nonce:"n"}));return directory;};
const stageRun=(home:string,directory:string)=>runReadyStageV1({home,root:temp("checkout"),environment:{},door:directory,stage:{...STAGES.find(stage=>stage.name==="tools")!,timeoutMilliseconds:600000},signal:new AbortController().signal,jobs:1,onLine:()=>undefined,tree:{...P,semanticsSources:[],stallStopMilliseconds:4000,holderCheckMilliseconds:300}});

posix("the real stage runner: a stage that only counts seconds at the door behind a live holder is not stopped, however long the stall window",async()=>{
 const holder=spawn(process.execPath,["-e","setInterval(()=>{},1000)"],{stdio:"ignore"});
 try{
  const result=await stageRun(waiter(40),door(holder.pid!));
  expect(result.stalled).toBe(false);expect(result.exit).toBe(0);
 }finally{holder.kill("SIGKILL");}
},90000);

posix("the real stage runner: a door wait whose recorded holder is gone is stopped by the stall rule and the stop names the holder",async()=>{
 const gone=spawn(process.execPath,["-e",""],{stdio:"ignore"}),pid=gone.pid!;
 await new Promise(done=>gone.on("exit",done));
 const began=Date.now(),result=await stageRun(waiter(200),door(pid));
 expect(result.stalled).toBe(true);expect(Date.now()-began).toBeLessThan(60000);
 expect(result.holderSilent).toMatchObject({pid,door:{kind:"gone"}});expect(result.holderSilent!.door!.waited).toBeGreaterThan(0);
},90000);
