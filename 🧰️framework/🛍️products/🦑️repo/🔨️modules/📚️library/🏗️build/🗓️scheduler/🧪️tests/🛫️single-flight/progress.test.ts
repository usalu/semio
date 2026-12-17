/** 🪜️ Scheduler admission and execution replace the graph phase in the front-door heartbeat. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import cases from "./🪜️phases.json" with {type:"json"};
import {profileCurrentPhaseV1,profilePhaseV1} from "../../../⏱️profile/🟨️.mjs";
import {runScheduledInvocationV1} from "../../../🧭️invocation/🗓️schedule/🟦️.ts";
import {SCHEDULER_POLICY_V1,schedulerTextV1} from "../../🟦️.ts";
import {createFileSchedulerStoreV1} from "../../💾️store/🟦️.ts";

for(const row of cases.vectors)test("scheduler after graph plan "+row.language,async()=>{
 const directory=mkdtempSync(join(tmpdir(),"scheduler-progress-")),controller=new AbortController(),database=new Database(":memory:");
 const blockerReady=Promise.withResolvers<void>(),release=Promise.withResolvers<void>();
 const store=createFileSchedulerStoreV1(directory,{...SCHEDULER_POLICY_V1,pollMs:5},{host:()=>({budgetMegabytes:100000})});
 const base={args:["run","fixture:build"],workspace:directory,store,estimate:{class:"progress-fixture",floorMegabytes:64,limitMegabytes:64}};
 const blocker=runScheduledInvocationV1({...base,fingerprint:"b".repeat(64),environment:{HOME:directory,SEMIO_LANGUAGE:"en"},write:()=>undefined,
  work:async()=>{blockerReady.resolve();await release.promise;},
 });
 try{
  await Promise.race([blockerReady.promise,blocker]);
  let work:string|undefined;
  const queue:string[]=[],steps:string[]=[],line=schedulerTextV1(row.language as "en"|"de","queuedAt",{position:1});
  await profilePhaseV1("graph.host.plan",async()=>undefined);
  const watchdog=setTimeout(()=>{controller.abort();release.resolve();},3000);
  const result=await runScheduledInvocationV1({...base,fingerprint:"a".repeat(64),signal:controller.signal,
   environment:{HOME:directory,SEMIO_LANGUAGE:row.language},
   write:message=>{if(message!==line)return;const phase=profileCurrentPhaseV1()??"";if(!queue.includes(phase))queue.push(phase);if(row.cancel)controller.abort();else release.resolve();},
   work:async()=>{work=profileCurrentPhaseV1();},
  }).finally(()=>{clearTimeout(watchdog);release.resolve();});
  await blocker;
  steps.push(...queue,profileCurrentPhaseV1()??"");
  const oracle=database.query("select 'scheduler.admission' as first, 'scheduler.' || case when ?1 then 'admission' else 'execution' end || ' (done)' as last").get(Number(row.cancel)) as {first:string;last:string};
  expect(steps).toEqual([oracle.first,oracle.last]);
  expect(steps).toEqual(row.phases);
  expect(queue).toEqual(row.queue);
  expect(work??null).toBe(row.work);
  expect(result.exit).toBe(row.exit);
 }finally{release.resolve();await blocker;database.close();rmSync(directory,{recursive:true,force:true});}
});
