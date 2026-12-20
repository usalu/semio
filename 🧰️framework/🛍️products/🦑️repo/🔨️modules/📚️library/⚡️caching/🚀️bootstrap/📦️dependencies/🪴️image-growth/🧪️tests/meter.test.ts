/** 📏️ A directory partition that overflows its cap refuses with one typed, bilingual error naming the partition, its cap and the measured bytes, keeps the marks of a full store, and the growth finder turns it into the bytes the partition lacks: the figures equal an independent Python model. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createNativeDirectoryMeterV1,nativeDirectoryCapacityRefusalV1,nativeDirectoryProtocolV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {leaseStoreFullV1} from "../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import {javascriptDependencyAdmissionRefusalV1} from "../🟦️.ts";

const M=1048576,oracle=`import json,sys
d=json.loads(sys.argv[1]);out=[]
for c in d:
    free=max(0,c["cap"]-c["used"]);deficit=max(1,c["used"]+c["request"]-c["cap"])
    out.append({"neededBytes":free+deficit,"freeBytes":free,"used":-(-c["used"]//1048576),"request":-(-c["request"]//1048576),"capMiB":c["cap"]//1048576})
print(json.dumps(out))`;

test("the meter overflow is typed, bilingual, full-store marked and its lack equals the independent model",async()=>{
 const cases=[{cap:64*M,used:63*M,request:2*M},{cap:64*M,used:70*M,request:0},{cap:64*M,used:64*M,request:M}];
 const run=spawnSync("python3",["-I","-c",oracle,JSON.stringify(cases)],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as {neededBytes:number;freeBytes:number;used:number;request:number;capMiB:number}[];
 for(const [index,row] of cases.entries()){
  const meter=createNativeDirectoryMeterV1({root:"/w/.cache/b/d/m",filesystemBytes:row.cap-M,maximumPhysicalBytes:row.cap,measure:()=>row.used});
  const failure=await meter.admit({mode:"reserve",requestBytes:row.request}).then(()=>undefined,error=>error as Error&Record<string,unknown>);
  expect(failure,String(index)).toBeDefined();
  expect(failure!.message.startsWith(nativeDirectoryProtocolV1().refusals.capacity),String(index)).toBe(true);
  expect(failure!.message).toContain("/w/.cache/b/d/m");expect(failure!.message).toContain("Verzeichnis-Partition");expect(failure!.message).toContain(expected[index]!.capMiB+" MiB");expect(failure!.message).toContain(expected[index]!.used+" MiB gemessen");
  expect(failure!.name).toBe("NativeDirectoryCapacityExceeded");expect(failure!.capacityBytes).toBe(row.cap);expect(failure!.measuredBytes).toBe(row.used);
  expect(leaseStoreFullV1(failure)).toBe(true);
  const found=javascriptDependencyAdmissionRefusalV1(failure)!;
  expect(found.neededBytes).toBe(expected[index]!.neededBytes);expect(found.freeBytes).toBe(expected[index]!.freeBytes);expect(found.partition).toBe("/w/.cache/b/d/m");
 }
});

test("the refusal without details keeps its closed message and marks",()=>{
 const plain=nativeDirectoryCapacityRefusalV1();
 expect(plain.message).toBe(nativeDirectoryProtocolV1().refusals.capacity);expect(leaseStoreFullV1(plain)).toBe(true);expect(javascriptDependencyAdmissionRefusalV1(plain)).toBeUndefined();
});
