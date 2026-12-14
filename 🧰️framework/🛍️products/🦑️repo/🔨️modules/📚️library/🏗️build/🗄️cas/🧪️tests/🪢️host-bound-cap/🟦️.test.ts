import {readFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {casEffectiveCapBytesV1,casHostBoundV1,casOwnedVolumePartitionV1,casPartitionNeedBytesV1,casPartitionPolicyForV1,casProportionalCapBytesV1,decideCasEnforcementV1} from "../../🌡️partition/🟦️.ts";
import {CAS_POLICY_V1} from "../../🧬️schema/🟦️.ts";

const path=fileURLToPath(new URL("./vectors.json",import.meta.url)),vectors=JSON.parse(readFileSync(path,"utf8")) as {role:"cache-host";rows:{name:string;total:number;allocated:number;hostTotal:number;hostFree:number;volumeFree:number;store:number;bound:boolean}[]};
const oracle=spawnSync("python3",["-I",fileURLToPath(new URL("./oracle.py",import.meta.url))],{input:readFileSync(path),encoding:"utf8"});

test("a volume is host bound when the host has less room than the image may still claim, equal to the independent oracle",()=>{
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(vectors.rows.map(row=>row.bound));
 for(const row of vectors.rows)expect(casHostBoundV1({totalBytes:row.total,allocatedBytes:row.allocated,hostFreeBytes:row.hostFree}),row.name).toBe(row.bound);
});

test("a host bound volume never shrinks the cap below what is stored, a free volume still does",()=>{
 for(const row of vectors.rows){
  const partition=casOwnedVolumePartitionV1({partition:"/cas",totalBytes:row.total,freeBytes:row.volumeFree},{totalBytes:row.hostTotal,freeBytes:row.hostFree},vectors.role,CAS_POLICY_V1,row.allocated);
  expect(partition.hostBound===true,row.name).toBe(row.bound);
  const effective=casEffectiveCapBytesV1(CAS_POLICY_V1,partition,row.store),proportional=casProportionalCapBytesV1(CAS_POLICY_V1,partition,row.store);
  if(row.bound){expect(effective,row.name).toBeGreaterThanOrEqual(row.store);expect(proportional,row.name).toBeGreaterThanOrEqual(row.store);}
  const free={...partition,hostBound:undefined};
  if(row.bound)expect(casEffectiveCapBytesV1(CAS_POLICY_V1,free,row.store),row.name).toBeLessThan(row.store);
  else{expect(effective,row.name).toBe(casEffectiveCapBytesV1(CAS_POLICY_V1,free,row.store));expect(proportional,row.name).toBe(casProportionalCapBytesV1(CAS_POLICY_V1,free,row.store));}
 }
});

test("a host bound volume neither starts a partition collection nor asks the store to free bytes for it",()=>{
 for(const row of vectors.rows){
  const partition=casOwnedVolumePartitionV1({partition:"/cas",totalBytes:row.total,freeBytes:row.volumeFree},{totalBytes:row.hostTotal,freeBytes:row.hostFree},vectors.role,CAS_POLICY_V1,row.allocated);
  const policy=casPartitionPolicyForV1(CAS_POLICY_V1,partition,row.store),free={...partition,hostBound:undefined};
  if(!row.bound){expect(casPartitionNeedBytesV1(partition,policy),row.name).toBe(casPartitionNeedBytesV1(free,policy));continue;}
  expect(casPartitionNeedBytesV1(free,policy),row.name).toBeGreaterThan(0);
  expect(decideCasEnforcementV1({policy,storeBytes:row.store,incomingBytes:0,partition:free,collected:false}).reason,row.name).toBe(row.volumeFree===0?"partition-critical":"partition-high");
  expect(casPartitionNeedBytesV1(partition,policy),row.name).toBe(0);
  expect(decideCasEnforcementV1({policy,storeBytes:row.store,incomingBytes:0,partition,collected:false}).reason,row.name).not.toBe("partition-high");
 }
});
