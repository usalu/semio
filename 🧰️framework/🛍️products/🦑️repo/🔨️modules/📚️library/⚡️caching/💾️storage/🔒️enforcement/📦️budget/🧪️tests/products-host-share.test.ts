import {test,expect} from "bun:test";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {Database} from "bun:sqlite";
import {readRepositoryCacheBudgetV1} from "../🟦️.ts";
import {pinnedCapacityV1,pinHostFreeBytesForSizingV1,pinVolumeBytesForSizingV1} from "../📐️elastic/🟦️.ts";
import {nativeImageSparseAdmissionBytesV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🟦️.ts";
import policy from "../🔣️policy.json" with {type:"json"};
import fixture from "./products-host-share.json";

test("an unborn Products image retains host headroom while its existing receipt remains authoritative",()=>{
 const MiB=1048576,base=mkdtempSync(join(process.env.SEMIO_TEST_TEMP??tmpdir(),"products-host-")),directory=join(base,"p"),db=new Database(":memory:");
 try{
  const products=policy.partitions.products as typeof policy.partitions.products & {hostSharePercent?:number};
  expect(products.hostSharePercent).toBe(fixture.sharePercent);expect(readRepositoryCacheBudgetV1(policy).partitions.products.capacityBytes).toBe(fixture.declaredMiB*MiB);
  for(const row of fixture.cases){
   pinHostFreeBytesForSizingV1(row.freeMiB*MiB);
   const actual=pinnedCapacityV1(directory,products.capacityBytes,products.hostSharePercent),oracle=db.query("select min(?1,cast(?2*?3/100 as integer)) as size").get(fixture.declaredMiB,row.freeMiB,fixture.sharePercent) as {size:number};
   expect(oracle.size).toBe(row.expectedMiB);expect(actual).toBe(row.expectedMiB*MiB);expect(nativeImageSparseAdmissionBytesV1(actual)).toBeLessThanOrEqual(row.freeMiB*MiB);
  }
  expect(fixture.cases[0]!.expectedMiB).toBeGreaterThan(fixture.machineFloorMiB+fixture.seedMiB);
  mkdirSync(directory);writeFileSync(join(directory,"image.json"),JSON.stringify({maximumPhysicalBytes:3*1024*MiB}));pinHostFreeBytesForSizingV1(1*1024*MiB);
  expect(pinnedCapacityV1(directory,products.capacityBytes,products.hostSharePercent)).toBe(3*1024*MiB);
 }finally{pinHostFreeBytesForSizingV1(undefined);pinVolumeBytesForSizingV1(undefined);db.close();rmSync(base,{recursive:true,force:true});}
});
