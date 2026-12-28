import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {withStageWaitV1} from "../🟦️.ts";
import {renderRepoErrorV1,type RepoErrorV1} from "../../🏗️build/🗣️language/🚨️error/🟦️.ts";
import fixture from "./🔣️.json";

/** ⏳️ Contract: a named stage wait finishes, stalls with a bilingual refusal naming the stage, or is cancelled by its signal; progress is said while it waits; equal to an independent Python model.
 * @see ../🟦️.ts */
test("a stage wait finishes, stalls bilingually or is cancelled, equal to Python",async()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),JSON.stringify(fixture)],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout);
 for(const [at,row] of fixture.cases.entries()){
  const lines:string[]=[],controller=new AbortController(),armed=row.armAfterMs?new Promise<void>(done=>setTimeout(done,row.armAfterMs)):undefined;
  if(row.abortAfterMs)setTimeout(()=>controller.abort(new Error("stop")),row.abortAfterMs);
  let outcome:string,error:unknown;
  try{await withStageWaitV1("stage-x",()=>row.bodyMs?new Promise<string>(done=>setTimeout(()=>done("v"),row.bodyMs)):new Promise<string>(()=>{}),{signal:controller.signal,deadlineMilliseconds:row.deadlineMs,progressMilliseconds:30,say:(key,values)=>lines.push(key+JSON.stringify(values)),...armed?{armed}:{}});outcome="done";}
  catch(caught){error=caught;outcome=(caught as Error).message==="stop"?"cancelled":"stalled";}
  expect(outcome,row.name).toBe(row.expected);expect(model[at],row.name).toBe(row.expected);
  if(outcome==="stalled"){expect(renderRepoErrorV1(error as RepoErrorV1,"en"),row.name).toContain("stage-x made no progress");expect(renderRepoErrorV1(error as RepoErrorV1,"de"),row.name).toContain("Die Stufe stage-x hat");expect(lines.some(line=>line.startsWith("wait.stage-waiting")),row.name).toBe(true);}
 }
});
