/** 🧪️ Contract: a store root mounted from its own sparse volume image counts the bytes the host already holds for the image (its allocation beyond the volume's used bytes) as growth that costs the host nothing, so a host below its own reserve no longer gives free == reserve (cap in force = the store itself, every write refused) while the allocated image holds free bytes. Free space is read by statfs and stat on every measurement, never memoised. */
import {readFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {casEffectiveCapBytesV1,casOwnedVolumePartitionV1,casPartitionPolicyForV1,casReserveBytesV1,decideCasEnforcementV1,measureCasPartitionV1} from "../../🌡️partition/🟦️.ts";
import {CAS_BUDGET_V1,CAS_POLICY_V1,CAS_RESERVE_FACTOR_V1,type CasRoleV1} from "../../🧬️schema/🟦️.ts";

type Row={role:CasRoleV1;volume:{total:number;free:number};host:{total:number;free:number};image?:{allocated:number}};
const GiB=2**30,path=fileURLToPath(new URL("./🔣️.json",import.meta.url));
const vectors=JSON.parse(readFileSync(path,"utf8")) as {sizing:typeof CAS_POLICY_V1.sizing;capBytes:number;minimumCapBytes:number;highUsedPercent:number;budget:{largestNeedBytes:number;minimumTotalFactor:number};factor:number;rows:Row[];expected:[number,number,number][];capRows:(Row&{store:number})[];capExpected:number[];capNames:string[]};
const run=spawnSync(testPythonV1()??"python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:readFileSync(path),encoding:"utf8"});
const measured=(row:Row)=>casOwnedVolumePartitionV1({partition:"/volume",totalBytes:row.volume.total,freeBytes:row.volume.free},{totalBytes:row.host.total,freeBytes:row.host.free},row.role,undefined,row.image?.allocated);

test("the independent oracle ran and the free bytes, reserve and cap of every allocated-image row equal it and the frozen values",()=>{
 expect(run.status,run.stderr).toBe(0);const independent=JSON.parse(run.stdout) as {rows:[number,number,number][];caps:number[]};
 expect(independent.rows).toEqual(vectors.expected);expect(independent.caps).toEqual(vectors.capExpected);
 expect(vectors.sizing).toEqual(CAS_POLICY_V1.sizing);expect([vectors.capBytes,vectors.minimumCapBytes,vectors.highUsedPercent/100,vectors.budget,vectors.factor]).toEqual([CAS_POLICY_V1.capBytes,CAS_POLICY_V1.minimumCapBytes,CAS_POLICY_V1.partition.highUsedFraction,{largestNeedBytes:CAS_BUDGET_V1.largestNeedBytes,minimumTotalFactor:CAS_BUDGET_V1.minimumTotalFactor},CAS_RESERVE_FACTOR_V1]);
 vectors.rows.forEach((row,index)=>{const partition=measured(row);expect([partition.totalBytes,partition.freeBytes,casReserveBytesV1(CAS_POLICY_V1,partition)],JSON.stringify(row)).toEqual(vectors.expected[index]!);});
 vectors.capRows.forEach((row,index)=>expect(casEffectiveCapBytesV1(CAS_POLICY_V1,measured(row),row.store),vectors.capNames[index]).toBe(vectors.capExpected[index]!));
});

test("the incident: free 12.52 GiB == reserve 12.52 GiB collapses the cap to the store itself, the allocated image lifts it and writes are admitted again",()=>{
 const [incident,collapse]=[vectors.rows[0]!,vectors.rows[1]!],store=vectors.capRows[0]!.store,held=measured(incident),bare=measured(collapse),reserve=casReserveBytesV1(CAS_POLICY_V1,bare);
 expect(bare.freeBytes).toBe(reserve);expect(casEffectiveCapBytesV1(CAS_POLICY_V1,bare,store)).toBe(vectors.minimumCapBytes);
 expect(held.freeBytes).toBe(incident.volume.free);expect(casEffectiveCapBytesV1(CAS_POLICY_V1,held,store)).toBeGreaterThan(60*GiB);
 const verdict=(partition:typeof held)=>decideCasEnforcementV1({policy:casPartitionPolicyForV1(CAS_POLICY_V1,partition,store),storeBytes:store,incomingBytes:GiB,partition,collected:false}).action;
 expect(verdict(bare)).not.toBe("allow");expect(verdict(held)).toBe("allow");
});

test("a measurement reads the host and the allocated image again on every call, so the free bytes follow the host at once",()=>{
 const volume={total:104*GiB,free:100*GiB},image=40*GiB;let host={total:926*GiB,free:47*GiB},reads=0;
 const read=()=>measureCasPartitionV1("/root",{space:target=>{reads++;return target.endsWith(".sparsebundle")?{totalBytes:host.total,availableBytes:host.free}:{totalBytes:volume.total,availableBytes:volume.free};},owned:()=>true,allocated:()=>image,role:()=>"cache-host"})!;
 const low=read();host={total:926*GiB,free:300*GiB};const high=read();host={total:926*GiB,free:47*GiB};const again=read();
 expect(low.freeBytes).toBe(image-(volume.total-volume.free)+casReserveBytesV1(CAS_POLICY_V1,low));expect(high.freeBytes).toBe(volume.free);expect(again.freeBytes).toBe(low.freeBytes);expect(reads).toBe(6);
});

test("an image the host has not allocated and a port that cannot say count no slack, so the old bound holds",()=>{
 const space=(target:string)=>target.endsWith(".sparsebundle")?{totalBytes:926*GiB,availableBytes:47*GiB}:{totalBytes:104*GiB,availableBytes:100*GiB};
 const without=measureCasPartitionV1("/root",{space,owned:()=>true,role:()=>"cache-host"})!,zero=measureCasPartitionV1("/root",{space,owned:()=>true,allocated:()=>0,role:()=>"cache-host"})!;
 expect(without.freeBytes).toBe(casReserveBytesV1(CAS_POLICY_V1,without));expect(zero.freeBytes).toBe(without.freeBytes);
});
