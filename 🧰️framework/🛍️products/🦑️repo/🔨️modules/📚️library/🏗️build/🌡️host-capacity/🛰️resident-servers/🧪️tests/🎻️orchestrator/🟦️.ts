/** 🎻️ Contract: a build orchestrator holds a quiet grant of its own resident memory: the warden sees an admitted process, no child borrows the grant and none of it is handed on; it is released with the body. The memory equals an independent Python model.
 * @see ../../🟦️.ts (`residentOrchestratorMegabytesV1`)
 * @see ../../../🟦️.ts (`withOrchestratorCapacityV1`)
 * @see ./🐍️.py */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdtempSync,readdirSync,readFileSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{readHostCapacityPolicyV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import{hostInheritedGrantV1}from"../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧲️inheritance/🟦️.ts";
import buildPolicy from"../../../../🔣️policy.json"with{type:"json"};
import{withOrchestratorCapacityV1}from"../../../🟦️.ts";
import{residentOrchestratorMegabytesV1}from"../../🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};

const policy=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0}});
const calm=async()=>({host:{version:1 as const,atMs:Date.now(),platform:"darwin"as const,cores:8,totalMegabytes:16384,availableMegabytes:9000,pressure:"normal"as const,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:100,openFilesMaximum:245760,attachedImages:0},swappedOutMegabytes:0});
const grants=(directory:string)=>{try{return readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json")).map(name=>JSON.parse(readFileSync(join(directory,"grants",name),"utf8")));}catch{return[];}};

test("the orchestrator memory equals the Python model",()=>{
 const run=spawnSync(Bun.which("python3")??"python",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json"),join(import.meta.dir,"../../🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(fixture.commands.map(row=>row.megabytes));
 expect(fixture.commands.map(row=>residentOrchestratorMegabytesV1(row.args,row.residentMegabytes)??null)).toEqual(fixture.commands.map(row=>row.megabytes));
});

test("its grant is its own: live while the body runs, borrowed by no child, handed to none, released after",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"orchestrator-")),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"}as NodeJS.ProcessEnv;
 try{
  let inside:any[]=[];
  await withOrchestratorCapacityV1("root:dev playground orchestrator",896,async()=>{inside=grants(directory);},{environment,directory,policy,write:()=>undefined,sample:calm});
  expect(inside).toHaveLength(1);
  expect(inside[0]).toMatchObject({pid:process.pid,quiet:true,reservedMegabytes:896,retainReservation:true});
  expect(hostInheritedGrantV1({ancestors:[process.pid],ledger:inside})).toBeUndefined();
  expect(environment.SEMIO_HOST_CAPACITY_GRANT).toBeUndefined();
  expect(grants(directory)).toEqual([]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
