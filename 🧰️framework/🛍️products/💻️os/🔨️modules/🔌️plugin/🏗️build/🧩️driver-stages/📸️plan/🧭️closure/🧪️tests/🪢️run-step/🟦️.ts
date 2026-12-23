/** 🪢️ Contract: every capture of one run shares one snapshot step, and the readmission describe builds from a captured snapshot, never from the live tree. Equal to an independent Python model.
 * @see ../../🟦️.ts (`runSnapshotStepV1`, `readmissionDescribeSegmentsV1`)
 * @see ./🐍️.py */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import{componentsDescribeArgumentsV1}from"../../../../../../🖨️describe/🧩️component-stage/🟦️.ts";
import{readmissionDescribeSegmentsV1,runSnapshotStepV1}from"../../🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};

test("one run has one snapshot step and its readmission describes from a capture",()=>{
 const run=spawnSync(Bun.which("python3")??"python",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout) as {steps:unknown[];describe:string[][]};
 fixture.steps.forEach((row,at)=>{const additions=runSnapshotStepV1(row.environment,row.pid);expect(additions,row.name).toEqual(row.additions as never);expect(model.steps[at],row.name).toEqual(row.additions);expect(runSnapshotStepV1({...row.environment,...additions},row.pid+1),row.name).toEqual({});});
 fixture.describe.forEach((ids,at)=>{
  const segments=readmissionDescribeSegmentsV1(ids);
  expect([...segments]).toEqual(model.describe[at]!);
  expect(componentsDescribeArgumentsV1(segments,"prototype")).toMatchObject({pluginIds:ids,snapshotSources:true});
 });
});
