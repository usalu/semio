import {expect,test,spyOn} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import * as disk from "../../💽️disk/🟦️.ts";
import {withBuildCapacityV1} from "../../🟦️.ts";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json" with {type:"json"};
import {recoveryCapacityOperationV1} from "../🟦️.ts";
import {readNativeRepoRecoveryPlanV1} from "../../../🚀️bootstrap/⌨️cli/🟦️.ts";
import policy from "../../../🔣️policy.json" with {type:"json"};

test("authenticated cache resets and retirement share the maintenance class",()=>{
 using db=new Database(":memory:");
 const oracle=db.query("select case when ?2 = 2 and (?1 in ('repo-cache-reset:cache-reset-graph','repo-cache-reset:cache-reset-nx','repo-cache-reset:cache-reset-rust','repo-cache-reset:cache-reset-products','repo-cache-retirement:cache-retire-inactive-preview','repo-cache-retirement:cache-retire-inactive')) then 'maintenance' else null end as operation");
 for(const row of fixture.cases){
  const plan=readNativeRepoRecoveryPlanV1(process.cwd(),row.args);
  const actual=recoveryCapacityOperationV1(plan);
  expect(actual,row.args.join(" ")).toBe(row.operation??undefined);
  expect(actual).toBe((oracle.get(row.args[1]!,row.args.length) as {operation:string|null}).operation??undefined);
 }
 const maintenance=policy.hostCapacity.operations.find(row=>row.name==="maintenance")!;
 expect(maintenance.prerequisite).toBe(true);
 expect(maintenance.minimumMegabytes).toBe(640);
});

test("the retirement and reset gates admit the maintenance reservation",async()=>{
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated"),"reset-gate-"));
 const relief=spyOn(disk,"admitBuildDiskV1").mockResolvedValue(async()=>undefined);
 try{
  for(const target of ["repo-cache-reset:cache-reset-graph","repo-cache-retirement:cache-retire-inactive-preview"]) {
   const args=["run",target];
   const memory=await withBuildCapacityV1(args,{LANG:"en_US.UTF-8"},async({handle})=>handle?.reservedMegabytes,{repositoryRoot:process.cwd(),directory,strip:args=>args,write:()=>{},sample:async()=>({host:{version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:100,openFilesMaximum:100000,attachedImages:null},swappedOutMegabytes:0})});
   expect(memory).toBe(768);
  }
 }finally{relief.mockRestore();rmSync(directory,{recursive:true,force:true});}
});
