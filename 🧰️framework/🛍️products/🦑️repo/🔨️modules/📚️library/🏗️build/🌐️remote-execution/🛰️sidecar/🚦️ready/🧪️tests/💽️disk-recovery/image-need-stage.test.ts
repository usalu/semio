import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import{describe,expect,test}from"bun:test";
import rows from"./image-need-stage.json";
import{readyStageImageNeedV1}from"../../🟦️.ts";

const path=(name:string):string=>fileURLToPath(new URL(name,import.meta.url));

describe("the image need of the disk check of a stage",()=>{
 test("counts only for the stage whose failure named it, while that failure applies",()=>{
  for(const row of rows)expect(readyStageImageNeedV1(row.failure as Parameters<typeof readyStageImageNeedV1>[0],row.stage,()=>row.live??undefined),row.name).toBe(row.need);
 });
 test("agrees with the independent Python oracle",()=>{
  const run=spawnSync("python3",["-I",path("./image-need-stage.py"),path("./image-need-stage.json"),path("../../🧬️schema/🔣️.json")],{encoding:"utf8"});
  expect(run.status,run.stderr).toBe(0);
  expect(JSON.parse(run.stdout)).toEqual(rows.map(row=>row.need));
 });
});
