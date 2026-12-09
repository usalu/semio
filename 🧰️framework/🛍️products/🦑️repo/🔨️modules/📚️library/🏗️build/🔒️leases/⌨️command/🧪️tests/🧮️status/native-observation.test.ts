import {verifyFiniteInputV1} from "../../../../../../../../../🔨️modules/🏃️process/🔌️stdio/🧪️tests/input.ts";
import transport from "../../../../../../../../../🔨️modules/🏃️process/🔒️leases/📋️status/📡️worker/🔣️.json";
import cases from "../../../../../../../../../🔨️modules/🏃️process/🔒️leases/📋️status/📡️worker/🧪️tests/input-transport.json";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {readLeaseReportV1,formatLeaseReportV1} from "../../../../../../../../../🔨️modules/🏃️process/🔒️leases/📋️status/🟦️.ts";
import schema from "../../../../../../../../../🔨️modules/🏃️process/🔒️leases/📋️status/🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./native-observation.json";

const binary=process.env.SEMIO_LEASE_TEST_REPO,artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;

test.skipIf(!binary||!artifacts)("native observation matches the independent lease report on real registry files",async()=>{
 const box=mkdtempSync(join(realpathSync(artifacts!), "lease-native-")), directory=join(box,"leases"), root=join(box,"registry");
 const digest=(value:string)=>createHash("sha256").update(value).digest("hex");
 const bucket=join(root,digest(directory).slice(0,24));
 const env={...process.env,SEMIO_LEASE_REGISTRY_DIRECTORY:root};
 const write=(path:string,row:unknown)=>writeFileSync(path,JSON.stringify(row));
 const waitingProcess=Bun.spawn([process.execPath,"-e","await Bun.stdin.text()"],{stdin:"pipe",stdout:"ignore",stderr:"ignore"});
 const holder=process.pid, waiter=waitingProcess.pid;
 try{
  mkdirSync(directory);mkdirSync(bucket,{recursive:true});
  const atMs=fixture.atMs;
  const standing={version:1, priority:"interactive", implementation:{digest:"0123456789abcdef",loadedAtMs:atMs-150_000,components:{}},progressAtMs:atMs-10_000,phase:"graph",done:5,total:20,phaseStartedAtMs:atMs-25_000};
  write(join(bucket,`${holder}-1.json`),{version:1,directory,pid:holder,command:fixture.commands[0],startedAtMs:atMs-150_000,updatedAtMs:atMs,standing,
   holds:[{resource:fixture.resource,mode:"exclusive",sinceMs:atMs-41_000,task:fixture.holdTask}],
   waits:[{resource:fixture.unlistedResource,mode:"exclusive",sinceMs:atMs-2_000,task:fixture.holdTask,queued:true}]});
  const yields=join(bucket,"yield");
  mkdirSync(yields);
  write(join(yields,`${holder}-${atMs-150_000}.json`),{version:1,holderPid:holder,holderStartedAtMs:atMs-150_000,requesterPid:holder,
   requesterStartedAtMs:atMs-3_000,resource:fixture.resource,reason:"stuck",atMs:atMs-1_000,requesterComponents:{}});
  const queue=join(directory,digest(fixture.resource)+".queue");mkdirSync(queue);
  const ticket=(ms:number,id:string)=>`${ms.toString(36).padStart(10,"0")}-0000001-${id}`;
  write(join(queue,ticket(atMs-41_000,"holder")),{pid:holder,mode:"exclusive"});
  write(join(queue,ticket(atMs-10_000,"waiter")),{pid:waiter,mode:"exclusive"});
  const other=join(directory,digest(fixture.unlistedResource)+".queue");mkdirSync(other);
  write(join(other,ticket(atMs-5_000,"other")),{pid:waiter,mode:"exclusive"});
  const violation={version:1,kind:"out-of-order",atMs,task:fixture.holdTask,held:fixture.resource,requested:fixture.unlistedResource,heldClass:"graph",requestedClass:"unit",heldRank:40,requestedRank:10,heldMode:"exclusive",requestedMode:"exclusive",directory};
  writeFileSync(join(bucket,"violations.jsonl"),JSON.stringify(violation)+"\n");
  const ajv=new Ajv({strict:false});const valid=ajv.compile({definitions:schema.definitions,...schema.definitions.Report});
  const admission={floorMegabytes:2048,headroomMegabytes:-123,grants:[{id:"g",operation:"run",pid:holder,jobs:0,reservedMegabytes:80,observedMegabytes:null,heldSeconds:9}],
   waiters:[{id:"w",operation:"graph",pid:waiter,needMegabytes:1000,waitedSeconds:3,reason:"queue-order",reasonText:"queue order"}]};
  for(const violations of fixture.violationLimits)for(const language of ["en","de"] as const){
   const result=Bun.spawnSync([binary!,"--read-lease-status-v1"],{env,stdin:Buffer.from(JSON.stringify({version:1,directories:[directory],atMs,violations,language,admission}))});
   expect(result.exitCode,result.stderr.toString()).toBe(0);
   const response=JSON.parse(result.stdout.toString()),report=response.reports[0];
   const expected={...readLeaseReportV1(directory,env,atMs,violations),admission};
   expect(report).toEqual(expected);
   expect(report.cycles.length).toBe(1);
   expect(report.holders[0].standing.yieldRequest).toEqual({requesterPid:holder,reason:"stuck",ageSeconds:1});
   expect(valid(report),JSON.stringify(valid.errors)).toBe(true);
   expect(response.lines).toEqual(formatLeaseReportV1(language,expected));
  }
 }finally{waitingProcess.stdin.end();await waitingProcess.exited;rmSync(box,{recursive:true,force:true});}
});

test.skipIf(!binary||!artifacts)("public status keeps explicit paths, all directories and machine admission",()=>{
 const box=mkdtempSync(join(realpathSync(artifacts!), "lease-public-")),directory=join(box,"leases"),root=join(box,"registry");
 const digest=(value:string)=>createHash("sha256").update(value).digest("hex");
 const bucket=join(root,digest(directory).slice(0,24));
 const env={...process.env,SEMIO_LEASE_REGISTRY_DIRECTORY:root,SEMIO_HOST_CAPACITY_DIRECTORY:join(box,"capacity")};
 const run=(args:string[])=>Bun.spawnSync([binary!,"leases","status",...args],{env});
 try{
  mkdirSync(directory);mkdirSync(bucket,{recursive:true});
  writeFileSync(join(bucket,"directory.json"),JSON.stringify({directory}));
  const resource=digest(fixture.resource),queue=join(directory,resource+".queue");
  mkdirSync(queue);
  const name=Date.now().toString(36).padStart(10,"0")+"-0000001-first";
  writeFileSync(join(queue,name),JSON.stringify({pid:process.pid,mode:"exclusive"}));
  const result=run(["--language","en","--json","--lease-directory="+directory,"--violations=0"]);
  expect(result.exitCode,result.stderr.toString()).toBe(0);
  const explicit=JSON.parse(result.stdout.toString());
  expect(explicit.directory).toBe(directory);
  expect(explicit.holders).toEqual([expect.objectContaining({pid:process.pid,hash:resource,source:"queue"})]);
  expect(explicit.violations).toEqual([]);
  expect(explicit.admission).toBeDefined();
  const all=run(["--language","en","--all","--json","--violations=0"]);
  expect(all.exitCode,all.stderr.toString()).toBe(0);
  const reports=JSON.parse(all.stdout.toString()) as unknown[];
  expect(reports).toHaveLength(2);
  expect(reports[0]).toEqual(expect.objectContaining({admission:expect.anything()}));
  expect(reports[1]).toEqual(expect.objectContaining({directory}));
  const german=run(["--language","de","--lease-directory="+directory]);
  expect(german.exitCode,german.stderr.toString()).toBe(0);
  expect(german.stdout.toString()).toContain("GEHALTEN exklusiv");
 }finally{rmSync(box,{recursive:true,force:true});}
},30_000);

verifyFiniteInputV1(binary,transport.definitions.Worker.const,cases);
