import {tmpdir} from "node:os";
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import {setTimeout as sleep} from "node:timers/promises";
import fixture from "./🔣️scheduler.json" with {type:"json"};
import {runCapacityCommandV1} from "../../⌨️command/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../🎛️control/🟦️.ts";
import {createFileSchedulerStoreV1} from "../../../🗓️scheduler/💾️store/🟦️.ts";
import {SCHEDULER_POLICY_V1,type SchedulerEventV1} from "../../../🗓️scheduler/🟦️.ts";

/** 🥵️ The host is roomy until the scheduler lets the job run and critical from then on, so the small grant of the fingerprint passes and exactly the request of the command itself waits when the scheduler ends it. */
for(const row of fixture.cases)test(`scheduler ${row.event} drains a waiting capacity request`,async()=>{
 const base=tmpdir();mkdirSync(base,{recursive:true});
 let runner:string|undefined;const root=mkdtempSync(join(base,"capacity-cancel-")),directory=join(root,"gate"),store=createFileSchedulerStoreV1(join(root,"scheduler"),{...SCHEDULER_POLICY_V1,pollMs:5},{host:()=>({budgetMegabytes:100000})});
 const host={version:1 as const,atMs:Date.now(),platform:process.platform as "darwin"|"linux"|"win32",cores:10,totalMegabytes:32768,availableMegabytes:30000,pressure:"normal" as const,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:null,openFilesMaximum:null,attachedImages:null};
 const policy={...BUILD_HOST_CAPACITY_POLICY_V1,wait:{...BUILD_HOST_CAPACITY_POLICY_V1.wait,pollMilliseconds:10,sampleMaximumAgeMilliseconds:0}},marker=join(root,"spawned");
 const started=async()=>runner??=await store.transact(state=>({events:[],result:Object.values(state.jobs)[0]?.runner}),undefined,"test-observe",{optimistic:true});
 const run=runCapacityCommandV1(["run","--memory=100","--",process.execPath,"-e",`require('fs').writeFileSync(${JSON.stringify(marker)},'spawned')`],{directory,store,policy,environment:{LANG:"en_US.UTF-8"},cwd:root,write:()=>undefined,sample:async()=>({host:await started()?{...host,availableMegabytes:1000,pressure:"critical" as const}:host,swappedOutMegabytes:0})}).then(code=>({code}),()=>({code:1}));
 let settled=false;void run.then(()=>{settled=true;});
 try{
  let queued=false;for(let i=0;i<200;i++){if(await started()!==undefined&&existsSync(join(directory,"queue"))&&readdirSync(join(directory,"queue")).length>0){queued=true;break;}await sleep(10);}expect(queued).toBe(true);
  await store.transact((_state,at)=>({events:[{type:row.event,at,ticket:runner!} as SchedulerEventV1],result:undefined}));
  const result=await Promise.race([run,sleep(1000).then(()=>null)]);
  expect(result).not.toBeNull();expect(result?.code).toBe(row.exit);expect(existsSync(marker)).toBe(false);expect(readdirSync(join(directory,"queue"))).toEqual([]);expect(readdirSync(join(directory,"grants"))).toEqual([]);
  using db=new Database(":memory:");const oracle=(db.query("select case ? when 'cancelled' then 130 when 'lost' then 1 end as code").get(row.event) as {code:number}).code;expect(row.exit).toBe(oracle);expect(result?.code).toBe(oracle);
 }finally{if(!settled)process.emit("SIGINT");await Promise.race([run,sleep(1000)]);rmSync(root,{recursive:true,force:true});}
},5000);
