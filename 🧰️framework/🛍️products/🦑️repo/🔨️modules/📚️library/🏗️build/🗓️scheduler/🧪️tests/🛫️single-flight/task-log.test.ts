import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {appendFileSync,linkSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./task-log.json" with {type:"json"};
import {runScheduledInvocationV1} from "../../../🧭️invocation/🗓️schedule/🟦️.ts";
import {followTaskLogV1,splitTaskLogLinesV1,taskLogNameV1,taskLogTailV1} from "../../../🧭️invocation/🗓️schedule/📜️task-log/🟦️.ts";
import {SCHEDULER_POLICY_V1,schedulerTextV1,type SchedulerPolicyV1} from "../../🟦️.ts";
import {createFileSchedulerStoreV1} from "../../💾️store/🟦️.ts";

test("the log of a task is named by the SHA-256 of its key, its tail and its line splitting follow the language-agnostic vectors",()=>{
 for(const row of fixture.names){expect(taskLogNameV1(row.key)).toBe(row.name);expect(row.name).toBe(createHash("sha256").update(row.key).digest("hex")+".log");}
 for(const row of fixture.tails)expect(taskLogTailV1(row.text,row.lines),JSON.stringify(row.text)).toBe(row.tail);
 let pending="";const emitted:(readonly string[])[]=[];
 for(const chunk of fixture.chunks.appended){const split=splitTaskLogLinesV1(pending,chunk);emitted.push(split.lines);pending=split.pending;}
 expect(emitted).toEqual(fixture.chunks.emitted);expect([pending]).toEqual(fixture.chunks.flushed);
});

for(const row of fixture.replay)test(`task log replay follows ${row.identity}`,()=>{
 const directory=mkdtempSync(join(tmpdir(),"task-log-replay-"));
 try{
  const output=join(directory,"output.log"),log=row.identity==="same-path"?output:join(directory,"leader.log");
  writeFileSync(output,row.text);
  if(row.identity==="hard-link")linkSync(output,log);
  if(row.identity==="distinct-file")writeFileSync(log,row.text);
  const follower=followTaskLogV1(log,3,{SEMIO_RUN_DIRECTORY:directory});
  expect(follower.read()).toEqual(row.read);
  expect(follower.flush()).toEqual(row.flush);
  expect(follower.tail()).toBe(row.tail);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

const policyOf:SchedulerPolicyV1={...SCHEDULER_POLICY_V1,pollMs:5,heartbeatTimeoutMs:60000};

test("a joiner replays the output of the leader live, and when the leader fails prints the failure cause, its tail and the log path",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"task-log-"));
 try{
  const store=createFileSchedulerStoreV1(join(directory,"queue"),policyOf,{host:()=>({budgetMegabytes:100000,availableMegabytes:Number.MAX_SAFE_INTEGER})}),runs=join(directory,"run"),environment={HOME:directory,SEMIO_LANGUAGE:"en",SEMIO_RUN_DIRECTORY:runs} as NodeJS.ProcessEnv,joiner:string[]=[];
  mkdirSync(runs,{recursive:true});writeFileSync(join(runs,"output.log"),"");
  const args=["run","core:generate","--language=en"],fingerprint="d".repeat(64);
  const leader=runScheduledInvocationV1({args,fingerprint,workspace:directory,environment:{...environment},write:()=>undefined,store,work:async()=>{
   appendFileSync(join(runs,"output.log"),"compiling\nwarning: half\n");await new Promise(resolve=>setTimeout(resolve,150));appendFileSync(join(runs,"output.log"),"boom: styling tokens\nunterminated");await new Promise(resolve=>setTimeout(resolve,100));throw Error("exit status 1");}});
  await new Promise(resolve=>setTimeout(resolve,40));
  const follower=runScheduledInvocationV1({args:[...args,"--json"],fingerprint,workspace:directory,environment:{...environment,SEMIO_RUN_DIRECTORY:join(directory,"other")},write:line=>joiner.push(line),store,work:async()=>undefined});
  const [lost,shared]=await Promise.allSettled([leader,follower]);
  expect(lost.status).toBe("rejected");expect(shared.status).toBe("fulfilled");
  const text=joiner.join("\n"),folder=join(directory,".cache","f","task-logs");
  expect(joiner[0]).toBe(schedulerTextV1("en","joined"));
  expect(text).toContain(folder);
  for(const line of ["compiling","warning: half","boom: styling tokens","unterminated","exit status 1"])expect(text,line).toContain(line);
  const failed=joiner.findIndex(line=>line.startsWith("The shared run failed;"));
  expect(failed).toBeGreaterThan(joiner.indexOf("compiling"));expect(joiner[failed]).toContain(folder);expect(joiner.slice(failed+1).join("\n")).toContain("boom: styling tokens");
  expect(readFileSync(join(runs,"output.log"),"utf8")).toContain("exit status 1");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a scheduled follower with shared run output observes status without replaying its own log",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"task-log-feedback-"));
 try{
  const store=createFileSchedulerStoreV1(join(directory,"queue"),policyOf,{host:()=>({budgetMegabytes:100000,availableMegabytes:Number.MAX_SAFE_INTEGER})});
  const leaderRun=join(directory,"leader"),followerRun=join(directory,"follower");
  const marker="already on the shared output",args=["run","core:generate","--language=en"],fingerprint="d".repeat(64),joiner:string[]=[];
  mkdirSync(leaderRun);mkdirSync(followerRun);
  writeFileSync(join(leaderRun,"output.log"),"");
  linkSync(join(leaderRun,"output.log"),join(followerRun,"output.log"));
  const ready=Promise.withResolvers<void>();
  const leader=runScheduledInvocationV1({args,fingerprint,workspace:directory,environment:{HOME:directory,SEMIO_LANGUAGE:"en",SEMIO_RUN_DIRECTORY:leaderRun},write:()=>undefined,store,work:async()=>{
   appendFileSync(join(leaderRun,"output.log"),marker+"\n");ready.resolve();
   await new Promise(resolve=>setTimeout(resolve,150));
  }});
  await ready.promise;
  const follower=runScheduledInvocationV1({args,fingerprint,workspace:directory,environment:{HOME:directory,SEMIO_LANGUAGE:"en",SEMIO_RUN_DIRECTORY:followerRun},write:line=>joiner.push(line),store,work:async()=>{throw Error("follower ran a second task");}});
  const [,shared]=await Promise.all([leader,follower]);
  expect(shared.shared).toBe(true);
  expect(joiner).toContain(schedulerTextV1("en","joined"));
  expect(joiner).not.toContain(marker);
  expect(readFileSync(join(followerRun,"output.log"),"utf8")).toBe(marker+"\n");
 }finally{rmSync(directory,{recursive:true,force:true});}
});
