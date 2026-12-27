/** 🧮️ Reproduces the warm per-pass versus outer writer admission gap without authorizing a smaller writer. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {retainedBatchBytesV1,storageGateV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🟦️.ts";
import {compilerHeadroomAdmittedV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🟦️.ts";
import fixture from "./🔣️warm-writer-reproducer.json" with {type:"json"};

const MiB=1024**2;
test("exact warm credits can fit the per-pass reserve while the earlier full writer waits",()=>{
 const db=new Database(":memory:");
 try{
  const full=compilerHeadroomAdmittedV1({version:1,availableBytes:fixture.headroomMiB*MiB,requiredBytes:fixture.allocationMiB*MiB});
  expect(full).toBe(false);
  expect(fixture.planningCaptureLimitMiB+fixture.reserveMiB).toBeLessThan(fixture.headroomMiB);
  for(const row of fixture.cases){
   const context={lane:"/held",source:"snapshot",toolchain:"compiler"},key="unit",file={path:"/held/a",size:row.retainedMiB*MiB,modifiedNs:"1"};
   const attempt={...context,source:row.same?context.source:"other",units:[{key,files:[file]}]};
   const observed=()=>({size:file.size,modifiedNs:row.stable?"1":"2"});
   const batch={bytes:row.plannedMiB*MiB,charges:[{key,bytes:row.plannedMiB*MiB}]};
   const result=retainedBatchBytesV1(batch,context,attempt,observed);
   const gate=storageGateV1({headroomBytes:fixture.headroomMiB*MiB,reserveBytes:fixture.reserveMiB*MiB,predictedBytes:result.bytes,running:[]});
   const oracle=db.query("SELECT CASE WHEN ?1 AND ?2 THEN min(?3,?4) ELSE 0 END AS credit, ?5 + ?3 - CASE WHEN ?1 AND ?2 THEN min(?3,?4) ELSE 0 END AS needed").get(Number(row.same),Number(row.stable),row.plannedMiB,row.retainedMiB,fixture.reserveMiB) as {credit:number;needed:number};
   expect(result.credit/MiB,row.name).toBe(oracle.credit);expect(oracle.credit,row.name).toBe(row.creditMiB);
   expect(gate.neededBytes/MiB,row.name).toBe(oracle.needed);expect(oracle.needed,row.name).toBe(row.neededMiB);expect(gate.admitted,row.name).toBe(row.gate);
  }
  expect(fixture.cases[0]!.gate).toBe(true);
  const driver=readFileSync(new URL("../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts",import.meta.url),"utf8");
  expect(driver.indexOf("withCapacity(async(capacity,cpuControl,driverScope)")).toBeLessThan(driver.indexOf("const unitGraphs ="));
  expect(driver.indexOf("const unitGraphs =")).toBeLessThan(driver.indexOf("batches = planned.map"));
 }finally{db.close();}
});
