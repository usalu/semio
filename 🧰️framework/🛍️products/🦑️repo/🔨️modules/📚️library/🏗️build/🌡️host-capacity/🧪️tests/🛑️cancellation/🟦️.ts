import {expect,test} from "bun:test";
import {existsSync,mkdtempSync,readFileSync,readdirSync,rmSync} from "node:fs";
import {constants,tmpdir} from "node:os";
import {join} from "node:path";
import {setTimeout as sleep} from "node:timers/promises";
import cases from "./🧫️fixtures/🔣️.json";

const command=new URL("../../⌨️command/🟦️.ts",import.meta.url).href;
const scheduler=new URL("../../../🗓️scheduler/🟦️.ts",import.meta.url).href;
const store=new URL("../../../🗓️scheduler/💾️store/🟦️.ts",import.meta.url).href;
const fixtureGrandchild=`
import { readdirSync, renameSync, writeFileSync } from "node:fs";
const root = process.env.SEMIO_CAPACITY_SIGNAL_FIXTURE;
const signal = process.env.SEMIO_CAPACITY_SIGNAL_CASE;
process.on(signal, () => {
  writeFileSync(root + "/signal.part", JSON.stringify({ signal, grants: readdirSync(root + "/grants").filter((name) => name.endsWith(".json")).length }));
  renameSync(root + "/signal.part", root + "/signal");
  process.exit(0);
});
writeFileSync(root + "/ready", String(process.pid));
setInterval(() => {
  try { process.kill(Number(process.env.SEMIO_CAPACITY_SIGNAL_OWNER), 0); } catch { process.exit(2); }
}, 20);
`;
const fixtureChild=`
import { spawn } from "node:child_process";
spawn(process.execPath, ["-e", process.env.SEMIO_CAPACITY_SIGNAL_GRANDCHILD], { detached: true, stdio: "ignore" });
`;
const fixtureCourteousChild=`
import { writeFileSync } from "node:fs";
process.on(process.env.SEMIO_CAPACITY_SIGNAL_CASE, () => process.exit(0));
writeFileSync(process.env.SEMIO_CAPACITY_SIGNAL_FIXTURE + "/ready", String(process.pid));
setInterval(() => {
  try { process.kill(Number(process.env.SEMIO_CAPACITY_SIGNAL_OWNER), 0); } catch { process.exit(2); }
}, 20);
`;
const fixtureRunner=`
import { runCapacityCommandV1 } from ${JSON.stringify(command)};
import { SCHEDULER_POLICY_V1 } from ${JSON.stringify(scheduler)};
import { createFileSchedulerStoreV1 } from ${JSON.stringify(store)};
const host = {version:1,atMs:Date.now(),platform:process.platform,cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:null,openFilesMaximum:null,attachedImages:null};
const directory=process.env.SEMIO_CAPACITY_SIGNAL_FIXTURE;
const store=process.env.SEMIO_CAPACITY_SIGNAL_SHARED ? createFileSchedulerStoreV1(directory+'/scheduler',{...SCHEDULER_POLICY_V1,pollMs:5},{host:()=>({budgetMegabytes:100000})}) : undefined;
process.exitCode = await runCapacityCommandV1(["run","--memory=100","--",process.execPath,"-e",process.env.SEMIO_CAPACITY_SIGNAL_CHILD], {directory,cwd:directory,...store?{store}:{},environment:process.env,write:()=>undefined,sample:async()=>({host,swappedOutMegabytes:0})});
`;

/** 🎟️ The grant records of a capacity directory: the `<id>.json` files; the sidecars of a grant (`.attached`, `.stats`, phases) are no grants. */
const grantRecords=(directory:string):string[]=>readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json"));

/** ⏳ Waits until `condition` holds, with no clock of its own: it ends false only when `abandoned` says the process the condition depends on is gone (the test's own timeout is the safety net). */
async function waitFor(condition:()=>boolean,abandoned:()=>boolean):Promise<boolean>{
 for(;;){
  if(condition())return true;
  if(abandoned())return condition();
  await sleep(20);
 }
}

for(const shared of [false,true])for(const {signal,status} of cases)test.skipIf(process.platform==="win32")(`capacity run ${shared?"scheduled":"direct"} holds its grant while the grandchild handles ${signal}`,async()=>{
 const directory=mkdtempSync(join(tmpdir(),"hb-signal-")),ready=join(directory,"ready"),seen=join(directory,"signal");
 const {SEMIO_HOST_CAPACITY_GRANT:_grant,SEMIO_HOST_CAPACITY_PLAN:_plan,...environment}=process.env;
 const fixture=Bun.spawn([process.execPath,"-e",fixtureRunner],{env:{...environment,LANG:"en_US.UTF-8",SEMIO_CAPACITY_SIGNAL_FIXTURE:directory,SEMIO_CAPACITY_SIGNAL_OWNER:String(process.pid),SEMIO_CAPACITY_SIGNAL_CASE:signal,SEMIO_CAPACITY_SIGNAL_CHILD:fixtureChild,SEMIO_CAPACITY_SIGNAL_GRANDCHILD:fixtureGrandchild,...shared?{SEMIO_CAPACITY_SIGNAL_SHARED:"1"}:{}},stdout:"ignore",stderr:"inherit"});
 try{
  const gone=()=>fixture.exitCode!==null;
  expect(await waitFor(()=>existsSync(ready),gone)).toBe(true);
  expect(grantRecords(directory)).toHaveLength(1);
  fixture.kill(signal as "SIGINT"|"SIGTERM");
  expect(await waitFor(()=>existsSync(seen),gone)).toBe(true);
  expect(JSON.parse(readFileSync(seen,"utf8"))).toEqual({signal,grants:1});
  expect(status).toBe(128+constants.signals[signal as "SIGINT"|"SIGTERM"]);
  expect(await fixture.exited).toBe(shared?130:status);
  expect(readdirSync(join(directory,"grants"))).toHaveLength(0);
 }finally{
  if(fixture.exitCode===null)fixture.kill("SIGTERM");
  await fixture.exited;
  rmSync(directory,{recursive:true,force:true});
 }
},12000);

for(const {signal,status} of cases)test.skipIf(process.platform==="win32")(`a run stopped by ${signal} is no success although its child ends normally`,async()=>{
 const directory=mkdtempSync(join(tmpdir(),"hb-courteous-")),{SEMIO_HOST_CAPACITY_GRANT:_grant,SEMIO_HOST_CAPACITY_PLAN:_plan,...environment}=process.env;
 const fixture=Bun.spawn([process.execPath,"-e",fixtureRunner],{env:{...environment,LANG:"en_US.UTF-8",SEMIO_CAPACITY_SIGNAL_FIXTURE:directory,SEMIO_CAPACITY_SIGNAL_OWNER:String(process.pid),SEMIO_CAPACITY_SIGNAL_CASE:signal,SEMIO_CAPACITY_SIGNAL_CHILD:fixtureCourteousChild},stdout:"ignore",stderr:"inherit"});
 try{
  expect(await waitFor(()=>existsSync(join(directory,"ready")),()=>fixture.exitCode!==null)).toBe(true);
  fixture.kill(signal as "SIGINT"|"SIGTERM");
  expect(await fixture.exited).toBe(status);
  expect(grantRecords(directory)).toHaveLength(0);
 }finally{
  if(fixture.exitCode===null)fixture.kill("SIGTERM");
  await fixture.exited;
  rmSync(directory,{recursive:true,force:true});
 }
},12000);
