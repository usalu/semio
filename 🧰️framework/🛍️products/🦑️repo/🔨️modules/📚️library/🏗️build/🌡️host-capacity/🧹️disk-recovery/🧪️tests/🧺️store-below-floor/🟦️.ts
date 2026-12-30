/** 🧺️ Contract: the collection of the disk recovery judges the store with the bytes it holds, so below the reserve of the volume its limit falls with the free room and entries a unit cache holds may go; with enough room nothing held goes; it waits for the lock.
 * @see ../../🔌️real/🟦️.ts `casRecoveryCollectionV1` */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {casPartitionNeedBytesV1,type CasPartitionV1} from "../../../../🗄️cas/🌡️partition/🟦️.ts";
import {createCasPlannerV1} from "../../../../🗄️cas/🧹️collector/🧮️plan.ts";
import type {CasCollectOptionsV1,CasCollectionV1} from "../../../../🗄️cas/🧹️collector/🟦️.ts";
import {CAS_POLICY_V1,type CasRoleV1} from "../../../../🗄️cas/🧬️schema/🟦️.ts";
import {casRecoveryCollectionV1} from "../../🔌️real/🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const library=join(import.meta.dir,"../../../../.."),oracle=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(library,"🏗️build/🗄️cas/🧬️schema/🔣️.json"),join(library,"⚡️caching/💾️storage/🧾️ledger/🎚️machine/🔣️policy.json"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});

test("the recovery tells the limit how much the store holds: below the reserve it falls with the free room and held entries may go",async()=>{
 expect(oracle.status,oracle.stderr).toBe(0);
 const expected=JSON.parse(oracle.stdout) as {reserveBytes:number;hardBytes:number}[];
 for(const [index,row] of vectors.entries()){
  let asked:CasCollectOptionsV1|undefined;
  const partition:CasPartitionV1={partition:"/volume",totalBytes:row.totalBytes,freeBytes:row.freeBytes,role:row.role as CasRoleV1};
  await casRecoveryCollectionV1("/store",join(tmpdir(),"no-home"),{dryRun:true},{partition:()=>partition,usage:async()=>({objects:1,bytes:row.storeBytes,contentBytes:row.storeBytes}),collect:async options=>{asked=options;return {} as CasCollectionV1;}});
  const policy=asked!.policy!,planner=createCasPlannerV1({policy,areas:[{id:"store",capBytes:null,maxAgeMs:null}],externalBytes:0,nowMs:1e12,partitionNeedBytes:casPartitionNeedBytesV1(partition,policy)}),{reserveBytes,hardBytes}=expected[index]!,short=row.freeBytes<reserveBytes;
  planner.add("store",0,row.heldBytes,true,false);planner.add("store",0,row.storeBytes-row.heldBytes,false,false);
  const held=planner.finish()!.totals.capShortfallBytes;
  if(short)expect(policy.capBytes,row.name).toBe(hardBytes);else expect(policy.capBytes,row.name).toBeGreaterThanOrEqual(row.storeBytes);
  expect(held>0,row.name).toBe(short);
  expect(asked!.waitMs,row.name).toBe(CAS_POLICY_V1.lockWaitMs);
  expect(asked!.role,row.name).toBe("recovery");
 }
});
