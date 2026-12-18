import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import Ajv from "ajv";
import {fileURLToPath} from "node:url";
import {readFileSync} from "node:fs";
import budgetSchema from "../../🧬️schema/🔣️.json";
import floorSchema from "../🧬️schema/🔣️.json";
import policy from "../../🔣️policy.json";
import fixture from "./🧫️fixtures/🔣️.json";
import {repositoryAdmissionV1,repositoryDiskFullV1,repositoryHostFloorBytesV1,repositoryLaneAdmissionV1,repositoryReliefStepV1,sampleRepositoryHostFloorV1,withEnospcReliefV1} from "../🟦️.ts";
import {sampleHostVolumeFreeV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/💾️free/🟦️.ts";

const GiB=2**30,enospc=()=>Object.assign(new Error("no space"),{code:"ENOSPC"});
const oracle=JSON.parse(spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:readFileSync(new URL("./🧫️fixtures/🔣️.json",import.meta.url)),encoding:"utf8"}).stdout) as Record<"floor"|"admission"|"relief"|"lanes",unknown[]>;

test("the policy carries the host floor, the budget rule and the lane budget, and no elastic image-grow key of the floor module",()=>{
 expect(new Ajv({strict:true}).compile(budgetSchema)(policy)).toBe(true);
 expect(policy.hostFloor).toEqual({minimumBytes:16*GiB,volumePercent:10,maximumBytes:32*GiB});
 expect(policy.budget).toEqual({meter:"native-directory",reliefAttempts:1});
 expect(policy.laneBudget.captureBytes).toBeLessThanOrEqual(policy.laneBudget.maximumBytes);
});

test("the host floor is a tenth of the volume between 16 and 32 GiB, as the independent oracle computes it for every row",()=>{
 const validate=new Ajv({strict:true}).compile(floorSchema.$defs.floorCase);
 fixture.floor.forEach((row,index)=>{
  expect(validate(row),row.id).toBe(true);
  expect(repositoryHostFloorBytesV1(row.volumeBytes,{minimumBytes:row.minimumBytes,volumePercent:row.volumePercent,maximumBytes:row.maximumBytes}),row.id).toBe(row.expected);
  expect(oracle.floor[index],row.id).toBe(row.expected);
 });
 expect(repositoryHostFloorBytesV1(100*GiB)).toBe(16*GiB);
 expect(repositoryHostFloorBytesV1(233*GiB)).toBe(Math.ceil(233*GiB/10));
 expect(repositoryHostFloorBytesV1(926*GiB)).toBe(32*GiB);
});

test("a write is admitted only above the floor and within the budget, the floor judged first",()=>{
 const validate=new Ajv({strict:true}).compile(floorSchema.$defs.admissionCase);
 fixture.admission.forEach((row,index)=>{
  expect(validate(row),row.id).toBe(true);
  expect(repositoryAdmissionV1(row),row.id).toBe(row.expected);
  expect(oracle.admission[index],row.id).toBe(row.expected);
 });
});

test("a full disk reclaims and retries up to the authored attempts, never on another error or when nothing was reclaimed",()=>{
 const validate=new Ajv({strict:true}).compile(floorSchema.$defs.reliefCase);
 fixture.relief.forEach((row,index)=>{
  expect(validate(row),row.id).toBe(true);
  expect(repositoryReliefStepV1(row as Parameters<typeof repositoryReliefStepV1>[0]),row.id).toBe(row.expected);
  expect(oracle.relief[index],row.id).toBe(row.expected);
 });
});

test("a snapshot capture is admitted while lanes and accounted bytes stay within the lane budget",()=>{
 const validate=new Ajv({strict:true}).compile(floorSchema.$defs.laneCase);
 fixture.lanes.forEach((row,index)=>{
  expect(validate(row),row.id).toBe(true);
  expect(repositoryLaneAdmissionV1({lanes:row.lanes,accountedBytes:row.accountedBytes},{maximumLanes:row.maximumLanes,maximumBytes:row.maximumBytes,captureBytes:row.captureBytes}),row.id).toBe(row.expected);
  expect(oracle.lanes[index],row.id).toBe(row.expected);
 });
});

test("the write that meets ENOSPC reclaims, runs again and succeeds; a reclaim that frees nothing, an exhausted budget and another error leave the error",async()=>{
 const reclaimed:number[]=[],reports:number[]=[];
 let calls=0;
 const result=await withEnospcReliefV1(async()=>{if(calls++===0)throw enospc();return "ok";},async need=>{reclaimed.push(need);return need;},{needBytes:GiB,reliefAttempts:1,report:bytes=>reports.push(bytes)});
 expect([result,calls,reclaimed,reports]).toEqual(["ok",2,[GiB],[GiB]]);
 calls=0;
 await expect(withEnospcReliefV1(async()=>{calls++;throw enospc();},async()=>0,{needBytes:GiB,reliefAttempts:3})).rejects.toMatchObject({code:"ENOSPC"});
 expect(calls).toBe(1);
 calls=0;
 await expect(withEnospcReliefV1(async()=>{calls++;throw enospc();},async need=>need,{needBytes:GiB,reliefAttempts:2})).rejects.toMatchObject({code:"ENOSPC"});
 expect(calls).toBe(3);
 calls=0;
 await expect(withEnospcReliefV1(async()=>{calls++;throw new Error("boom");},async need=>need,{needBytes:GiB})).rejects.toThrow("boom");
 expect(calls).toBe(1);
 const stop=new AbortController();stop.abort();
 await expect(withEnospcReliefV1(async()=>"never",async need=>need,{needBytes:1,signal:stop.signal})).rejects.toBeDefined();
 expect(repositoryDiskFullV1(enospc())).toBe(true);expect(repositoryDiskFullV1(new Error("x"))).toBe(false);
});

test("sampling feeds the statfs free bytes of the volume into the floor, and a host that does not answer yields no sample",()=>{
 const statfs=()=>({bavail:20*GiB/4096,blocks:100*GiB/4096,bsize:4096});
 expect(sampleHostVolumeFreeV1("/x",statfs)).toEqual({freeBytes:20*GiB,volumeBytes:100*GiB});
 expect(sampleRepositoryHostFloorV1("/x",statfs)).toEqual({freeBytes:20*GiB,volumeBytes:100*GiB,floorBytes:16*GiB});
 expect(sampleHostVolumeFreeV1("/x",()=>{throw new Error("no");})).toBeUndefined();
 expect(sampleHostVolumeFreeV1("/x",()=>({bavail:1,blocks:0,bsize:4096}))).toBeUndefined();
 expect(sampleRepositoryHostFloorV1(process.cwd())?.floorBytes).toBeGreaterThanOrEqual(16*GiB);
});
