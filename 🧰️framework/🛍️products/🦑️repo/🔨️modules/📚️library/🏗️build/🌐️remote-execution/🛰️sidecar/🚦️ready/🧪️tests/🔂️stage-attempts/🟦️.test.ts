import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import{describe,expect,test}from"bun:test";
import rows from"./🔣️.json";
import{readyStageAttemptsV1}from"../../🟦️.ts";

const path=(name:string):string=>fileURLToPath(new URL(name,import.meta.url));

describe("the failed runs of a stage",()=>{
 test("belong to the stage of the recorded failure only",()=>{
  for(const row of rows)expect(readyStageAttemptsV1(row.failure,row.attempts,row.stage??undefined),row.name).toBe(row.count);
 });
 test("agree with the independent Python oracle",()=>{
  const run=spawnSync("python3",["-I",path("./🐍️.py"),path("./🔣️.json")],{encoding:"utf8"});
  expect(run.status,run.stderr).toBe(0);
  expect(JSON.parse(run.stdout)).toEqual(rows.map(row=>row.count));
 });
});
