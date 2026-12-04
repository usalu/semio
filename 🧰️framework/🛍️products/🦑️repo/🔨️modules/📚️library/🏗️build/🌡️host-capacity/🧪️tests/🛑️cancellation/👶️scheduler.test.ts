import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {setTimeout as sleep} from "node:timers/promises";
import fixture from "./🔣️scheduler.json" with {type:"json"};
import {runCapacityCommandV1} from "../../⌨️command/🟦️.ts";
import {createFileSchedulerStoreV1} from "../../../🗓️scheduler/💾️store/🟦️.ts";
import {SCHEDULER_POLICY_V1,type SchedulerEventV1} from "../../../🗓️scheduler/🟦️.ts";

for(const row of fixture.cases)test.skipIf(process.platform==="win32")(`scheduler ${row.event} stops and drains the owned payload tree`,async()=>{
 const base=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated");mkdirSync(base,{recursive:true});
 const root=mkdtempSync(join(base,"capacity-child-")),directory=join(root,"gate"),store=createFileSchedulerStoreV1(join(root,"scheduler"),{...SCHEDULER_POLICY_V1,pollMs:5},{host:()=>({budgetMegabytes:100000})});
 const host={version:1 as const,atMs:Date.now(),platform:process.platform,cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal" as const,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:null,openFilesMaximum:null,attachedImages:null};
 const grandchild=`const f=require('fs');const p=${JSON.stringify(root)};process.on('SIGTERM',()=>f.writeFileSync(p+'/grand-signal','SIGTERM'));f.writeFileSync(p+'/grand-ready','');setInterval(()=>{if(f.existsSync(p+'/release'))process.exit(0)},10);`;
 const child=`const f=require('fs');const p=${JSON.stringify(root)};const g=require('child_process').spawn(process.execPath,['-e',${JSON.stringify(grandchild)}],{stdio:'ignore'});process.on('SIGTERM',()=>f.writeFileSync(p+'/child-signal','SIGTERM'));f.writeFileSync(p+'/child-ready','');setInterval(()=>{if(f.existsSync(p+'/release')&&g.exitCode!==null)process.exit(0)},10);`;
 const run=runCapacityCommandV1(["run","--memory=100","--",process.execPath,"-e",child],{directory,store,environment:{LANG:"en_US.UTF-8"},cwd:root,write:()=>undefined,sample:async()=>({host,swappedOutMegabytes:0})}).then(code=>({code}),()=>({code:1}));
 let settled=false;void run.then(()=>{settled=true;});
 const wait=async(names:string[],ms=2000)=>{for(let i=0;i<ms/10;i++){if(names.every(name=>existsSync(join(root,name))))return true;await sleep(10);}return false;};
 try{
  expect(await wait(["child-ready","grand-ready"])).toBe(true);expect(readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json"))).toHaveLength(1);
  await store.transact((state,at)=>{const job=Object.values(state.jobs)[0]!;return{events:[{type:row.event,at,ticket:job.runner!} as SchedulerEventV1],result:undefined};});
  expect(await wait(["child-signal","grand-signal"])).toBe(true);expect(settled).toBe(false);expect(readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json"))).toHaveLength(1);
  writeFileSync(join(root,"release"),"");const result=await Promise.race([run,sleep(8000).then(()=>null)]);using db=new Database(":memory:");const oracle=(db.query("select case ? when 'cancelled' then 130 when 'lost' then 1 end as code").get(row.event) as {code:number}).code;
  expect(result?.code).toBe(oracle);expect(readdirSync(join(directory,"grants"))).toEqual([]);
 }finally{writeFileSync(join(root,"release"),"");if(!settled)await Promise.race([run,sleep(3000)]);rmSync(root,{recursive:true,force:true});}
},15000);
