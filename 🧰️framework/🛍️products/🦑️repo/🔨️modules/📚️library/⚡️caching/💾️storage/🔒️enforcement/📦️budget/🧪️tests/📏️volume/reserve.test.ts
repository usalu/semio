import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import rows from "./reserve.json" with {type:"json"};
import {repositoryRustGrowthReserveV1} from "../../📥️opening/♻️reset/🧰️maintenance/🟦️.ts";
import {storageGrowDecisionV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🟦️.ts";

test("Rust growth preserves the scaled host floor",()=>{
 const db=new Database(":memory:"),GiB=2**30,MiB=2**20;
 try{for(const row of rows){
  const expected=db.query("SELECT max(24 * ?1, (?2 * ?1 * 5) / 100) AS reserve").get(GiB,row.totalGiB) as {reserve:number};
  const reserve=repositoryRustGrowthReserveV1(row.totalGiB*GiB);
  expect(reserve,row.name).toBe(row.reserveGiB*GiB);expect(reserve,row.name).toBe(expected.reserve);
  const facts={needBytes:row.needMiB*MiB,running:0,imageBytes:25*GiB,hostFreeBytes:row.freeGiB*GiB,hostReserveBytes:reserve!,alignBytes:MiB,initialBytes:64*MiB};
  expect(storageGrowDecisionV1(facts).kind,row.name).toBe((row.kind) as never);
  expect(storageGrowDecisionV1({...facts,running:1}).kind,row.name).toBe("busy");
 }expect(repositoryRustGrowthReserveV1(0)).toBeUndefined();expect(repositoryRustGrowthReserveV1(NaN)).toBeUndefined();}finally{db.close();}
});
