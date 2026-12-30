import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {spawnSync} from "node:child_process";
import {mkdtempSync,readdirSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1} from "../../../../🟦️.ts";
import {offerRestartCustodiesV1,settleRestartCustodiesV1} from "../../../../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import fixture from "../../../../🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};
import {handoverAncestorV1} from "../../🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

for(const row of cases)test("who may take a booking over: "+row.name,()=>{
 const db=new Database(":memory:");
 try{
  const found=db.query("SELECT json_extract(value,'$.pid') AS pid FROM json_each(?1) ORDER BY (coalesce(json_extract(value,'$.pid')=json_extract(?2,'$.fromPid') AND json_extract(value,'$.started')=json_extract(?2,'$.fromStarted'),0)) DESC,key LIMIT 1").get(JSON.stringify(row.line),JSON.stringify(row.offer)) as {pid:number}|null;
  expect(handoverAncestorV1(row.line,row.offer??undefined)?.pid??null).toBe(row.claims);expect(found?.pid??null).toBe(row.claims);
 }finally{db.close();}
});

for(const door of [false,true])test.skipIf(process.platform==="win32")("a real replacement takes the booking over "+(door?"through a front door":"as the direct child"),async()=>{
 const directory=mkdtempSync(join(tmpdir(),"door-")),child=fileURLToPath(new URL("../../../../🧪️tests/🤝️handover/📜️child/🟦️.ts",import.meta.url)),policy=readHostCapacityPolicyV1(fixture.policy);
 const host={version:1 as const,atMs:Date.now(),platform:"darwin" as const,cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal" as const,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null};
 try{
  await expect(withHostCapacityV1({directory,policy,park:()=>true,request:{id:newHostCapacityIdV1(),operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:64,perJobMegabytes:0,cpuPerJob:1},control:{signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined},environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host,swappedOutMegabytes:0})} as never,async()=>{throw Error("replace me");})).rejects.toThrow("replace me");
  const additions=await offerRestartCustodiesV1({}),command=[process.execPath,child],ran=spawnSync(door?"/bin/sh":command[0]!,door?["-c",'"$@"; exit $?',"door",...command]:command.slice(1),{encoding:"utf8",timeout:30000,env:{...process.env,LANG:"en_US.UTF-8",...additions,HC_DIRECTORY:directory,HC_MODE:"claim",HC_TIMEOUT_MS:"4000"}});
  const answer=JSON.parse(ran.stdout.trim().split("\n").at(-1)!) as {adopted:boolean;ppid:number;queue:number};
  expect(answer.ppid===process.pid,"the replacement is a direct child").toBe(!door);
  expect({adopted:answer.adopted,queue:answer.queue},ran.stderr).toEqual({adopted:true,queue:0});
  await settleRestartCustodiesV1();expect(readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json"))).toEqual([]);
 }finally{await settleRestartCustodiesV1();rmSync(directory,{recursive:true,force:true});}
},40000);
