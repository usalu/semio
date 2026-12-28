/** 🚚️ The local stage rule of an install: the vectors of `🚚️local-stage.json` are valid against `LocalStageCase` (Ajv and the own validator), `nativeLocalStageV1` gives them and an SQLite oracle gives the same answer; an install on the server of the group publishes its native but never stages it onto its own daemon, a worker does neither, a machine outside a fleet stages.
 * @see ../🧬️schema/🔣️.json `LocalStageCase` */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {compileJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {nativeLocalStageV1,publishNativeAfterInstallV1,stageNativeDaemonAfterInstallV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "./🚚️local-stage.json" with {type:"json"};
import {writeReleasedHoldsV1} from "../../../../📚️library/🏗️build/✋️holds/📤️publication/🧪️tests/🧫️released.ts";

test("every local stage vector is valid and the rule and the SQLite oracle give it",()=>{
 const ajv=new Ajv({strict:false}).compile(schema.$defs.LocalStageCase),own=compileJsonSchemaSubset(schema.$defs.LocalStageCase),db=new Database(":memory:");
 try{
  expect(vectors.length).toBeGreaterThanOrEqual(4);
  for(const row of vectors){
   expect(ajv(row),row.name).toBe(true);expect(own.validate(row),row.name).toEqual([]);
   const oracle=(db.query("SELECT ?1 IS NULL AS stages").get(row.machine===null?null:row.machine.originId) as {stages:number}).stages===1;
   expect(nativeLocalStageV1(row.machine??undefined),row.name).toBe(row.stages);expect(oracle,row.name).toBe(row.stages);
  }
 }finally{db.close();}
});

test("an install on the server of the group publishes its native and leaves its own daemon untouched, a worker does neither, a machine outside a fleet stages",async()=>{
 const base=mkdtempSync(join(tmpdir(),"local-stage-")),binary=join(base,"repo"),digest="a".repeat(64);
 try{
  writeFileSync(binary,`#!/bin/sh\necho '{"version":1,"ok":true,"digest":"${digest}","modules":0,"schemas":0,"texts":0,"error":null}'\n`);chmodSync(binary,0o755);
  for(const [origin,publishes,stages] of [["g1-server",true,false],["g1-m12",false,false],[null,false,true]] as const){
   const name=origin??"outside",worktree=join(base,name),entry=join(base,`${name}-entry`),store=join(base,`${name}-store`),lines:string[]=[],environment={SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_WORKSPACE_ROOT:worktree};
   mkdirSync(join(worktree,".cache","f"),{recursive:true});mkdirSync(entry,{recursive:true});mkdirSync(join(store,"v1"),{recursive:true});
   if(origin!==null)writeFileSync(join(worktree,".cache","f","machine.json"),JSON.stringify({version:1,originId:origin,groupId:"g1",storeRoot:store,key:"k"}));
   writeFileSync(join(entry,"entry.json"),JSON.stringify({worktree}));
   writeReleasedHoldsV1(worktree,origin===null?[]:[origin]);
   expect(await stageNativeDaemonAfterInstallV1(binary,worktree,environment,line=>lines.push(line)),lines.join("\n")).toBe(stages);
   expect(existsSync(join(entry,"native","repo")),name).toBe(stages);
   if(!stages)expect(lines.filter(line=>line.includes("never stages its own build")&&line.includes("nie bei ihm ein"))).toHaveLength(1);
   expect(await publishNativeAfterInstallV1(binary,"b".repeat(64),worktree,environment,line=>lines.push(line)),lines.join("\n")).toBe(publishes);
   expect(existsSync(join(store,"v1","native"))&&readdirSync(join(store,"v1","native")).length>0,name).toBe(publishes);
  }
 }finally{rmSync(base,{recursive:true,force:true});}
},120_000);
