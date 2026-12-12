import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {NEWER_CODE_STEP_DEADLINES_MILLISECONDS_V1,exitForRestartV1,needsNewerCodeV1,recoverNewerCodeV1,runningSealedMsV1,snapshotUpgradeVerdictV1,upgradeCandidateV1,upgradeCheckDueV1,SNAPSHOT_UPGRADE_POLICY_V1,writeNewerCodeRecordV1,type NewerCodeRecordV1,type NewerCodeStepsV1} from "../🟦️.ts";

function steps(log:string[],failures:Record<string,number>={}):NewerCodeStepsV1{
 const step=(name:string)=>async()=>{log.push(name);if((failures[name]??0)>0){failures[name]!-=1;throw new Error(`${name} failed`);}};
 return {fetch:step("fetch"),validate:step("validate"),apply:step("apply"),settle:step("settle"),dryRun:step("dryRun"),adopt:step("adopt"),restart:step("restart")};
}

test("only an event the reader cannot validate asks for newer code",()=>{
 expect(needsNewerCodeV1("Closed fleet event required: must match exactly one oneOf branch")).toBe(true);
 expect(needsNewerCodeV1("unsupported event version 2")).toBe(true);
 expect(needsNewerCodeV1("ENOENT: no such file")).toBe(false);
});

test("the recovery runs fetch, validate, apply, settle, dry run, adopt and restart in this order and records each step",async()=>{
 const log:string[]=[],records:NewerCodeRecordV1[]=[];
 const state=await recoverNewerCodeV1({originId:"m06",reason:"Closed fleet event required",steps:steps(log),record:async record=>{records.push(record);},sleep:async()=>{}});
 expect(state).toBe("recovered");
 expect(log).toEqual(["fetch","validate","apply","settle","dryRun","adopt","restart"]);
 expect(records.at(-1)).toMatchObject({state:"recovered",attempt:1,originId:"m06"});
 expect(records.map(record=>record.step).slice(0,3)).toEqual(["fetch","validate","apply"]);
});

test("a failing step is retried after the backoff and a dry run that fails never reaches adopt or restart",async()=>{
 const log:string[]=[],records:NewerCodeRecordV1[]=[],pauses:number[]=[];
 const state=await recoverNewerCodeV1({originId:"m06",reason:"r",steps:steps(log,{dryRun:1}),record:async record=>{records.push(record);},backoff:[10,20],sleep:async milliseconds=>{pauses.push(milliseconds);}});
 expect(state).toBe("recovered");
 expect(pauses).toEqual([10]);
 expect(log.filter(name=>name==="adopt")).toHaveLength(1);
 expect(log.indexOf("adopt")).toBeGreaterThan(log.lastIndexOf("dryRun")-1);
 expect(records.find(record=>record.state==="waiting")).toMatchObject({step:"dryRun",error:"dryRun failed"});
});

test("the attempts are bounded: after the last pause the record says exhausted and restart never ran",async()=>{
 const log:string[]=[],records:NewerCodeRecordV1[]=[],pauses:number[]=[];
 const state=await recoverNewerCodeV1({originId:"m06",reason:"r",steps:steps(log,{fetch:99}),record:async record=>{records.push(record);},backoff:[1,2],sleep:async milliseconds=>{pauses.push(milliseconds);}});
 expect(state).toBe("exhausted");
 expect(log.filter(name=>name==="fetch")).toHaveLength(3);
 expect(pauses).toEqual([1,2]);
 expect(log).not.toContain("restart");
 expect(records.at(-1)).toMatchObject({state:"exhausted",attempt:3,step:"fetch",nextMs:null});
});

test("the record is written to the worktree and to the origin folder of the store",async()=>{
 const base=mkdtempSync(join(tmpdir(),"newer-code-")),record:NewerCodeRecordV1={version:1,originId:"m06",state:"waiting",attempt:1,step:"fetch",reason:"r",error:"e",atMs:1,nextMs:2};
 try{
  await writeNewerCodeRecordV1({worktree:join(base,"wt"),storeRoot:join(base,"store")},record);
  expect(JSON.parse(readFileSync(join(base,"wt",".cache","f","newer-code.json"),"utf8"))).toEqual(record);
  expect(JSON.parse(readFileSync(join(base,"store","v1","origins","m06","newer-code.json"),"utf8"))).toEqual(record);
 }finally{rmSync(base,{recursive:true,force:true});}
});

function manualClock(){
 const timers:{fire:()=>void;at:number;live:boolean}[]=[];let nowMs=0;
 return {now:()=>nowMs,schedule:(fire:()=>void,milliseconds:number)=>{const timer={fire,at:nowMs+milliseconds,live:true};timers.push(timer);return ()=>{timer.live=false;};},advance:(milliseconds:number)=>{nowMs+=milliseconds;for(const timer of timers)if(timer.live&&timer.at<=nowMs){timer.live=false;timer.fire();}}};
}

test("a fetch that never finishes is abandoned at its deadline, its signal aborts and the next attempt runs after the pause",async()=>{
 const clock=manualClock(),log:string[]=[],records:NewerCodeRecordV1[]=[];let hung=true,aborted=false;
 const base=steps(log);
 const wedged:NewerCodeStepsV1={...base,fetch:async signal=>{log.push("fetch");if(hung){hung=false;signal.addEventListener("abort",()=>{aborted=true;});await new Promise<never>(()=>{});}}};
 const run=recoverNewerCodeV1({originId:"m15",reason:"snapshot-upgrade",steps:wedged,record:async record=>{records.push(record);},backoff:[10],now:clock.now,schedule:clock.schedule,deadlines:{fetch:50},sleep:async()=>{}});
 await Promise.resolve();await Promise.resolve();
 expect(records.at(-1)).toMatchObject({state:"recovering",step:"fetch",deadlineMs:50});
 clock.advance(50);
 expect(await run).toBe("recovered");
 expect(aborted).toBe(true);
 expect(records.find(record=>record.state==="waiting")).toMatchObject({step:"fetch",nextMs:60});
 expect(records.find(record=>record.state==="waiting")?.error).toMatch(/exceeded its deadline of 50 ms/u);
 expect(log.filter(name=>name==="fetch")).toHaveLength(2);
});

test("a restart that never returns exhausts the attempts instead of leaving the record open",async()=>{
 const clock=manualClock(),log:string[]=[],records:NewerCodeRecordV1[]=[];
 const stuck:NewerCodeStepsV1={...steps(log),restart:()=>new Promise<never>(()=>{})};
 const run=recoverNewerCodeV1({originId:"m18",reason:"snapshot-upgrade",steps:stuck,record:async record=>{records.push(record);},backoff:[5],now:clock.now,schedule:clock.schedule,deadlines:{restart:20},sleep:async()=>{}});
 for(let round=0;round<2;round+=1){for(let turn=0;turn<40;turn+=1)await Promise.resolve();clock.advance(20);}
 expect(await run).toBe("exhausted");
 expect(records.at(-1)).toMatchObject({state:"exhausted",step:"restart",nextMs:null});
});

test("the whole recovery is cancellable: an open step and the pause both end as cancelled",async()=>{
 const clock=manualClock(),log:string[]=[],records:NewerCodeRecordV1[]=[],controller=new AbortController();
 const stuck:NewerCodeStepsV1={...steps(log),validate:()=>new Promise<never>(()=>{})};
 const run=recoverNewerCodeV1({originId:"m15",reason:"r",steps:stuck,record:async record=>{records.push(record);},now:clock.now,schedule:clock.schedule,signal:controller.signal});
 for(let turn=0;turn<20;turn+=1)await Promise.resolve();
 controller.abort();
 expect(await run).toBe("cancelled");
 expect(records.at(-1)).toMatchObject({state:"cancelled",step:"validate"});
 expect(log).not.toContain("restart");
});

test("every step has a bounded default deadline and the record names the deadline of the open step",async()=>{
 for(const [name,milliseconds] of Object.entries(NEWER_CODE_STEP_DEADLINES_MILLISECONDS_V1)){expect(milliseconds,name).toBeGreaterThan(0);expect(milliseconds,name).toBeLessThanOrEqual(900_000);}
 const records:NewerCodeRecordV1[]=[];
 await recoverNewerCodeV1({originId:"m06",reason:"r",steps:steps([]),record:async record=>{records.push(record);},now:()=>1000,sleep:async()=>{}});
 expect(records.filter(record=>record.state==="recovering").map(record=>record.deadlineMs)).toEqual(Object.values(NEWER_CODE_STEP_DEADLINES_MILLISECONDS_V1).map(milliseconds=>1000+milliseconds));
});

test("a process whose exit hangs is killed after the grace, a clean exit never needs the kill",async()=>{
 const clock=manualClock(),calls:string[]=[];
 await exitForRestartV1({exit:code=>{calls.push(`exit ${code}`);},kill:()=>{calls.push("kill");},schedule:clock.schedule,graceMilliseconds:100});
 expect(calls).toEqual(["exit 75"]);
 clock.advance(100);
 expect(calls).toEqual(["exit 75","kill"]);
});

test("a snapshot upgrade waits for a quiet candidate and a daemon that has run for its minimum uptime, so a stream of peer edits restarts it once",()=>{
 const {quietMilliseconds:quiet,minimumUptimeMilliseconds:uptime}=SNAPSHOT_UPGRADE_POLICY_V1,started=0,T=uptime+10;
 expect(snapshotUpgradeVerdictV1(undefined,undefined,1000,started).verdict).toBe("none");
 let seen=snapshotUpgradeVerdictV1(undefined,"a",T,started);
 expect(seen.verdict).toBe("wait");
 seen=snapshotUpgradeVerdictV1(seen.seen,"b",T+100,started);
 expect(seen.verdict).toBe("wait");
 seen=snapshotUpgradeVerdictV1(seen.seen,"b",T+100+quiet-1,started);
 expect(seen.verdict).toBe("wait");
 seen=snapshotUpgradeVerdictV1(seen.seen,"b",T+100+quiet,started);
 expect(seen.verdict).toBe("upgrade");
 expect(snapshotUpgradeVerdictV1({digest:"c",sinceMs:0},"c",uptime-1,started).verdict).toBe("wait");
 expect(snapshotUpgradeVerdictV1({digest:"c",sinceMs:0},"c",uptime,started).verdict).toBe("upgrade");
});

function sealIn(base:string,digest:string,createdMs:number):void{
 const script="module/🔁️replica/📜️script.ts",body=`// ${digest}`;
 mkdirSync(join(base,digest,"files","module","🔁️replica"),{recursive:true});writeFileSync(join(base,digest,"files",script),body);
 writeFileSync(join(base,digest,"sealed.json"),JSON.stringify({version:1,digest,createdMs,moduleRoot:"module",files:[{path:script,bytes:Buffer.byteLength(body),sha256:createHash("sha256").update(body).digest("hex"),executable:false}]}));
}

test("a daemon of a lagging machine on old sealed code finds the store generation sealed before it started, a daemon on worktree code does not",async()=>{
 const worktree=mkdtempSync(join(tmpdir(),"upgrade-wt-")),store=mkdtempSync(join(tmpdir(),"upgrade-store-")),old="a".repeat(64),green="b".repeat(64);
 try{
  sealIn(join(worktree,".cache","f","code"),old,100);sealIn(join(store,"v1","bootstrap","code"),green,500);
  expect(await runningSealedMsV1(worktree,store,old)).toBe(100);
  expect(await runningSealedMsV1(worktree,store,green)).toBe(500);
  expect(await runningSealedMsV1(worktree,store,"c".repeat(64))).toBeUndefined();
  const started=1000;
  expect((await upgradeCandidateV1(store,old,started,{source:"snapshot",sealedMs:100}))?.digest).toBe(green);
  expect(await upgradeCandidateV1(store,old,started,{source:"snapshot"})).toBeUndefined();
  expect(await upgradeCandidateV1(store,old,started,{source:"worktree"})).toBeUndefined();
  expect(await upgradeCandidateV1(store,green,started,{source:"store",sealedMs:500})).toBeUndefined();
 }finally{rmSync(worktree,{recursive:true,force:true});rmSync(store,{recursive:true,force:true});}
});

test("the upgrade check is due on its own timer once per interval, whatever the follow loop does",()=>{
 expect(upgradeCheckDueV1(undefined,0)).toBe(true);
 expect(upgradeCheckDueV1(0,299_999)).toBe(false);
 expect(upgradeCheckDueV1(0,300_000)).toBe(true);
});
