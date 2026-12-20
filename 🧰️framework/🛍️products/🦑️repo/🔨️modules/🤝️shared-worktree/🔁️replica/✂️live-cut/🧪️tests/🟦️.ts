import {expect,test} from "bun:test";
import {chmodSync,mkdtempSync,mkdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import cases from "../🧪️cases.json" with {type:"json"};
import {existsSync} from "node:fs";
import fleetSchema from "../../../../📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json" with {type:"json"};
import {REPLICA_CUT_POLICY_V1,REPLICA_CUT_REFUSAL_V1,createReplicaCutPublisherV1,readNativeReplicaCutV1,readReplicaCutV1,replicaCutPathV1,replicaCutRefusalV1,replicaCutServedV1,writeReplicaCutV1} from "../🟦️.ts";

test("every shared case is served or refused as authored",()=>{
 for(const row of cases.cases)expect<unknown>(replicaCutServedV1(row.record,row.now),row.name).toEqual(row.served??undefined);
});

test("the publisher writes on movement and as a heartbeat, and the reader serves it",async()=>{
 const worktree=mkdtempSync(join(tmpdir(),"semio-cut-"));
 try{
  let clock=1_000_000;
  const publisher=createReplicaCutPublisherV1({worktree,origin:"g1-m03",now:()=>clock}),cut={"g1-m02":{segment:1,bytes:10}};
  expect(readReplicaCutV1(worktree,clock)).toBeUndefined();
  expect(await publisher.tick(cut)).toBe(true);
  expect(readReplicaCutV1(worktree,clock)).toEqual(cut);
  clock+=500;
  expect(await publisher.tick(cut)).toBe(false);
  expect(await publisher.tick({"g1-m02":{segment:1,bytes:11}})).toBe(true);
  clock+=2000;
  expect(await publisher.tick({"g1-m02":{segment:1,bytes:11}})).toBe(true);
  expect(readReplicaCutV1(worktree,clock+30_001)).toBeUndefined();
 }finally{rmSync(worktree,{recursive:true,force:true});}
});

test("a damaged or oversized file is never served",()=>{
 const worktree=mkdtempSync(join(tmpdir(),"semio-cut-"));
 try{
  mkdirSync(join(worktree,".cache","f"),{recursive:true});
  writeFileSync(replicaCutPathV1(worktree),"{");
  expect(readReplicaCutV1(worktree,1)).toBeUndefined();
  writeFileSync(replicaCutPathV1(worktree),"x".repeat(70_000));
  expect(readReplicaCutV1(worktree,1)).toBeUndefined();
 }finally{rmSync(worktree,{recursive:true,force:true});}
});

test("the policy and the refusal bound into the code equal the schema",()=>{
 expect<unknown>(REPLICA_CUT_POLICY_V1).toEqual(fleetSchema.definitions.ReplicaCutPolicy.const);
 expect<unknown>(REPLICA_CUT_REFUSAL_V1).toEqual(fleetSchema.definitions.ReplicaCutRefusal.const);
 expect(replicaCutRefusalV1()).toBeUndefined();
});

test("a schema that is behind is a typed refusal, never a crash, and nothing is published or served",async()=>{
 const behind=[{definitions:{}},{},{definitions:{ReplicaCutRecord:fleetSchema.definitions.ReplicaCutRecord}},{definitions:{ReplicaCutRecord:fleetSchema.definitions.ReplicaCutRecord,ReplicaCutPolicy:{const:{...REPLICA_CUT_POLICY_V1,freshMilliseconds:1}}}}];
 for(const schema of behind)expect(replicaCutRefusalV1(schema)).toEqual(REPLICA_CUT_REFUSAL_V1);
 const worktree=mkdtempSync(join(tmpdir(),"semio-cut-"));
 try{
  const publisher=createReplicaCutPublisherV1({worktree,origin:"g1-m05",now:()=>1_000_000,schema:{definitions:{}}});
  expect(publisher.refusal()).toEqual(REPLICA_CUT_REFUSAL_V1);
  expect(await publisher.tick({"g1-m02":{segment:1,bytes:1}})).toBe(false);
  expect(await writeReplicaCutV1(worktree,{version:1,origin:"g1-m05",wallMs:1,cursors:{}},{definitions:{}})).toBe(false);
  expect(existsSync(replicaCutPathV1(worktree))).toBe(false);
  expect(createReplicaCutPublisherV1({worktree,origin:"g1-m05",now:()=>1}).refusal()).toBeUndefined();
 }finally{rmSync(worktree,{recursive:true,force:true});}
});

test("the module imports and runs against a schema revision that does not hold the cut",async()=>{
 const worktree=mkdtempSync(join(tmpdir(),"semio-cut-"));
 try{
  const code=`import {createReplicaCutPublisherV1} from ${JSON.stringify(new URL("../🟦️.ts",import.meta.url).href)};const p=createReplicaCutPublisherV1({worktree:${JSON.stringify(worktree)},origin:"g1-m05",now:()=>1,schema:{definitions:{}}});console.log(p.refusal()?.code,await p.tick({}));`;
  const child=Bun.spawnSync([process.execPath,"-e",code]);
  expect(child.exitCode).toBe(0);
  expect(child.stdout.toString().trim()).toBe("replica-cut-schema-behind false");
 }finally{rmSync(worktree,{recursive:true,force:true});}
});

test.if(process.platform!=="win32")("only an explicitly unsupported native reader falls back to the same fresh, validated cut",async()=>{
 const worktree=mkdtempSync(join(tmpdir(),"semio-cut-reader-")),executable=join(worktree,"repo"),signal=new AbortController().signal,cut={"g1-m02":{segment:1,bytes:10}};
 const reader=(body:string)=>{writeFileSync(executable,`#!/bin/sh\n${body}\n`);chmodSync(executable,0o700);};
 try{
  expect(await writeReplicaCutV1(worktree,{version:1,origin:"g1-m03",wallMs:1000,cursors:cut})).toBe(true);
  reader("echo 'unknown flag: --read-fleet' >&2; exit 1");
  expect(await readNativeReplicaCutV1(executable,worktree,1000,signal,()=>1000)).toEqual(cut);
  expect(await readNativeReplicaCutV1(executable,worktree,1000,signal,()=>31001)).toBeUndefined();
  writeFileSync(replicaCutPathV1(worktree),"{");
  expect(await readNativeReplicaCutV1(executable,worktree,1000,signal,()=>1000)).toBeUndefined();
  await writeReplicaCutV1(worktree,{version:1,origin:"g1-m03",wallMs:1000,cursors:cut});
  reader("echo 'no live replica cut' >&2; exit 1");
  expect(await readNativeReplicaCutV1(executable,worktree,1000,signal,()=>1000)).toBeUndefined();
  reader("echo '{\"type\":\"complete\",\"complete\":true}'; exit 0");
  expect(await readNativeReplicaCutV1(executable,worktree,1000,signal,()=>1000)).toBeUndefined();
  reader("echo not-json; exit 0");
  await expect(readNativeReplicaCutV1(executable,worktree,1000,signal,()=>1000)).rejects.toThrow();
  const cancelled=new AbortController();cancelled.abort();
  await expect(readNativeReplicaCutV1(executable,worktree,1000,cancelled.signal,()=>1000)).rejects.toThrow();
  reader("sleep 1; echo 'unknown flag: --read-fleet' >&2; exit 1");
  const pending=new AbortController(),running=readNativeReplicaCutV1(executable,worktree,1000,pending.signal,()=>1000);setTimeout(()=>pending.abort(),10);
  await expect(running).rejects.toThrow();
 }finally{rmSync(worktree,{recursive:true,force:true});}
});
