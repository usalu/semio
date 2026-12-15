/** 🧪️ Contract: a store root mounted from its own sparse volume image is judged by the volume (size, free bytes, hard reserve, cap, collection watermarks), not by the host partition around the image, so the volume never fills before a collection starts; the free bytes are bounded by what the host can still give to the growing image. */
import {readFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {casEffectiveCapBytesV1,casOwnedVolumePartitionV1,casPartitionPolicyForV1,casReserveBytesV1,decideCasEnforcementV1,measureCasPartitionV1,type CasMeasurePortsV1} from "../../🌡️partition/🟦️.ts";
import {CAS_POLICY_V1,type CasRoleV1} from "../../🧬️schema/🟦️.ts";

const GiB=2**30,path=fileURLToPath(new URL("./🔣️.json",import.meta.url));
const vectors=JSON.parse(readFileSync(path,"utf8")) as {sizing:typeof CAS_POLICY_V1.sizing;rows:{role:CasRoleV1;volume:{total:number;free:number};host:{total:number;free:number}}[];expected:[number,number,number][]};
const run=spawnSync(testPythonV1()??"python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:readFileSync(path),encoding:"utf8"});
const ports=(inside:{total:number;free:number},outside:{total:number;free:number},owned=true,role:CasRoleV1="cache-host"):CasMeasurePortsV1=>({space:target=>{const row=target.endsWith(".sparsebundle")||!owned?outside:inside;return {totalBytes:row.total,availableBytes:row.free};},owned:()=>owned,role:()=>role});

test("the independent oracle ran and the free bytes and reserve of every volume row equal it and the frozen values",()=>{
 expect(run.status,run.stderr).toBe(0);const independent=JSON.parse(run.stdout) as [number,number,number][];
 expect(independent).toEqual(vectors.expected);expect(vectors.sizing).toEqual(CAS_POLICY_V1.sizing);expect(vectors.rows.length).toBe(96);
 vectors.rows.forEach((row,index)=>{
  const measured=casOwnedVolumePartitionV1({partition:"/volume",totalBytes:row.volume.total,freeBytes:row.volume.free},{totalBytes:row.host.total,freeBytes:row.host.free},row.role);
  expect([measured.totalBytes,measured.freeBytes,casReserveBytesV1(CAS_POLICY_V1,measured)],JSON.stringify(row)).toEqual(vectors.expected[index]!);
  expect(measured.ownedVolume,JSON.stringify(row)).toEqual({freeBytes:row.volume.free,backingFreeBytes:row.host.free});
 });
});

test("a root mounted from its own volume is measured as that volume: 83 GiB volume on a 926 GiB host",()=>{
 const measured=measureCasPartitionV1("/root",ports({total:83*GiB,free:4.3*GiB},{total:926*GiB,free:88.17*GiB}))!;
 expect(measured.totalBytes).toBe(83*GiB);expect(measured.freeBytes).toBe(4.3*GiB);expect(measured.role).toBe("cache-host");expect(measured.hostTotalBytes).toBe(926*GiB);
});

test("the volume cannot grow into the host reserve: the free bytes are the growth room of the host above its reserve plus the reserve of the volume",()=>{
 const host={total:926*GiB,free:80*GiB},volume={total:83*GiB,free:60*GiB},measured=measureCasPartitionV1("/root",ports(volume,host))!;
 const outer=casReserveBytesV1(CAS_POLICY_V1,{totalBytes:host.total,role:"cache-host"}),inner=casReserveBytesV1(CAS_POLICY_V1,{totalBytes:volume.total,role:"cache-host"});
 expect(measured.freeBytes).toBe(host.free-outer+inner);expect(measured.freeBytes).toBeLessThan(volume.free);
 expect(measureCasPartitionV1("/root",ports(volume,{total:926*GiB,free:GiB}))!.freeBytes).toBe(inner);
});

test("a root that is not mounted from its image keeps the partition of the host, an unmeasurable host stays unknown",()=>{
 const measured=measureCasPartitionV1("/root",ports({total:83*GiB,free:4.3*GiB},{total:926*GiB,free:88*GiB},false))!;
 expect(measured.totalBytes).toBe(926*GiB);expect(measured.freeBytes).toBe(88*GiB);
 expect(measureCasPartitionV1("/root",{space:()=>undefined,owned:()=>false,role:()=>"builder"})).toBeUndefined();
});

test("the incident: at 71.9 of 83 GiB with 4.3 GiB free the store is over its cap in force and a collection runs, where the host partition said 88 GiB free and nothing happened",()=>{
 const used=71.9*GiB,volume=measureCasPartitionV1("/root",ports({total:83*GiB,free:4.3*GiB},{total:926*GiB,free:88.17*GiB}))!,host={partition:"/",totalBytes:926*GiB,freeBytes:88.17*GiB,role:"cache-host" as const};
 const effective=casPartitionPolicyForV1(CAS_POLICY_V1,volume,used),old=casPartitionPolicyForV1(CAS_POLICY_V1,host,used);
 expect(effective.capBytes).toBeLessThan(used);expect(decideCasEnforcementV1({policy:effective,storeBytes:used,incomingBytes:0,partition:volume,collected:false}).action).not.toBe("allow");
 expect(casEffectiveCapBytesV1(CAS_POLICY_V1,volume,used)).toBe(effective.capBytes);expect(old.capBytes).toBeGreaterThan(used);
});

test("after the collection the store sits below its cap with room above the hard reserve, and its collection starts below the volume size",()=>{
 const used=54*GiB,volume=measureCasPartitionV1("/root",ports({total:83*GiB,free:29*GiB},{total:926*GiB,free:88.17*GiB}))!,effective=casPartitionPolicyForV1(CAS_POLICY_V1,volume,used);
 expect(effective.capBytes).toBeGreaterThan(used);expect(effective.capBytes).toBeLessThan(volume.totalBytes-casReserveBytesV1(CAS_POLICY_V1,volume));
 expect(decideCasEnforcementV1({policy:effective,storeBytes:used,incomingBytes:0,partition:volume,collected:false}).action).toBe("allow");
 expect(effective.partition.highUsedFraction).toBeLessThan(1);expect(effective.partition.highUsedFraction).toBeGreaterThan(0.5);
});
