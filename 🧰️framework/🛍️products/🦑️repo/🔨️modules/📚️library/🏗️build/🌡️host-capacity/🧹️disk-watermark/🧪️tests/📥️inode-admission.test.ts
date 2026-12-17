/** 📥️ Contract: a command that creates a known number of entries is admitted only while the volume keeps the hard inode mark plus those entries free; a source snapshot lane clone is refused with the en+de `refuseInodes` message instead of failing midway with no space left on device, with or without a warden.
 * @see ../🟦️.ts
 * @see ./🐍️oracle/📥️inode-admission.py
 * @see ./🧫️fixtures/📥️inode-admission.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {requirePinnedTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {waitForSnapshotLaneInodesV1} from "../../💽️disk/🟦️.ts";
import {DISK_WATERMARK_POLICY_V1,diskInodeAdmissionV1} from "../🟦️.ts";
import cases from "./🧫️fixtures/📥️inode-admission.json";

const python=requirePinnedTestToolV1("python"),facts=(row:{totalFiles?:number;freeFiles?:number})=>({partition:"/",totalBytes:1000,freeBytes:1000,...row});

test("inode admission matches the independent Python model",()=>{
 const run=spawnSync(python,["-I",join(import.meta.dir,"./🐍️oracle/📥️inode-admission.py")],{input:JSON.stringify({policy:DISK_WATERMARK_POLICY_V1.inodes,cases}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout) as unknown[];
 cases.forEach((row,at)=>{
  const input=row.input as {totalFiles?:number;freeFiles?:number;needFiles:number};
  expect(diskInodeAdmissionV1(facts(input),input.needFiles),row.name).toEqual(row.expected as never);expect(oracle[at],row.name).toEqual(row.expected);
 });
});

test("a lane clone without a warden is refused in both languages when the inodes are short and passes when they are not",async()=>{
 const environment={SEMIO_CAS_ROOT:"/cas",SEMIO_LANGUAGE:"en"},ports=(freeFiles:number)=>({workspace:"/w",partition:()=>facts({totalFiles:5971968,freeFiles}) as never,mount:()=>"/",watermark:{state:()=>null},write:()=>undefined});
 await expect(waitForSnapshotLaneInodesV1(environment,192000,ports(220000))).rejects.toThrow(/refused: 220000 file slots free.*abgelehnt: 220000 Dateiplätze frei.*--reclaim=100000/su);
 await expect(waitForSnapshotLaneInodesV1(environment,192000,ports(400000))).resolves.toBeUndefined();
});
