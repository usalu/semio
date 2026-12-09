import {tmpdir} from "node:os";
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import {runSingleFlightCommandV1} from "../../../🧭️invocation/🗓️schedule/🟦️.ts";
import {forgetRunnerIdentityV1,runScheduledV1,SCHEDULED_JOB_V1} from "../../🎟️ticket/🟦️.ts";
import {createFileSchedulerStoreV1} from "../../💾️store/🟦️.ts";
import {SCHEDULER_POLICY_V1} from "../../🟦️.ts";
import fixture from "./🔣️identity.json" with {type:"json"};

test.skipIf(process.platform==="win32")("capacity submissions recover identity after a failed lookup and respect only verified pauses",async()=>{
 const base=tmpdir();mkdirSync(base,{recursive:true});
 const root=mkdtempSync(join(base,"sched-identity-")),path=process.env.PATH;let now=1000,paused=false,identity:{pid:number;start:string}|undefined;
 const store=createFileSchedulerStoreV1(root,{...SCHEDULER_POLICY_V1,pollMs:1,heartbeatTimeoutMs:fixture.timeout,liveSilenceMs:fixture.timeout},{now:()=>now,host:()=>({budgetMegabytes:4096,pauseFor:subject=>{identity=subject;return paused?{suspendedAtMs:1000,resumedAtMs:3000}:undefined;}})});
 const request={id:"first",agent:"test",workspace:root,class:"plan",priority:"agent",depth:0,key:"first",estimate:{class:"plan",floorMegabytes:1,limitMegabytes:1}} as const;
 const hermetic:Record<string,string|undefined>={...process.env,SEMIO_LANGUAGE:"en"};delete hermetic[SCHEDULED_JOB_V1];
 try{
  forgetRunnerIdentityV1();process.env.PATH=join(root,"missing");
  await expect(runScheduledV1(store,request,async()=>({exit:"ok"}))).rejects.toThrow("scheduler-could-not-verify-runner-process-identity");
  if(path===undefined)delete process.env.PATH;else process.env.PATH=path;
  using db=new Database(":memory:");const oracle=db.query("SELECT (? - ? - CASE WHEN ? THEN ? ELSE 0 END) >= ? AS lost");
  for(const row of fixture.cases){
   now=1000;paused=row.paused;identity=undefined as typeof identity;
   let lost=false;
   const pending=runSingleFlightCommandV1({args:["capacity","run","--memory=1","--","fixture",row.name],cwd:root,environment:hermetic,write:()=>undefined,store,run:async()=>{
    now=3001;
    const state=await store.transact(state=>({events:[],result:state}));
    const job=Object.values(state.jobs).find(job=>job.key.includes("capacity run"));
    lost=job===undefined;
    expect(Boolean((oracle.get(now,1000,Number(row.paused),2000,fixture.timeout) as {lost:number}).lost)).toBe(row.lost);
    return 0;
   }});
   if(row.lost)await expect(pending).rejects.toThrow();else expect(await pending).toBe(0);
   expect(lost).toBe(row.lost);expect(identity?.pid).toBe(process.pid);expect(identity?.start).toBeTruthy();
  }
 }finally{if(path===undefined)delete process.env.PATH;else process.env.PATH=path;rmSync(root,{recursive:true,force:true});}
});
