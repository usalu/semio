import{test,expect}from"bun:test";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{cargoOrchestrationMegabytesV1,readCargoUnitsHintV1,writeCargoUnitsHintV1}from"../../🟦️.ts";

/** 🎻️ The orchestrator that was killed at 1960 MB for about 1660 units must be reserved above that; small graphs keep the flat reservation. */
test("the orchestration reservation grows with the measured unit count and never shrinks below the flat one",()=>{
 expect(cargoOrchestrationMegabytesV1(1536,undefined)).toBe(1536);
 expect(cargoOrchestrationMegabytesV1(1536,100)).toBe(1536);
 expect(cargoOrchestrationMegabytesV1(1536,1660)).toBeGreaterThan(1960);
 expect(cargoOrchestrationMegabytesV1(1536,3000)).toBeGreaterThan(cargoOrchestrationMegabytesV1(1536,1660));
});

test("the unit count of a planned graph is remembered per invocation class",()=>{
 const directory=mkdtempSync(join(tmpdir(),"orch-"));
 try{
  const lineage=["cargo","cargo:test","cargo:test:x"];
  expect(readCargoUnitsHintV1(directory,lineage)).toBeUndefined();
  writeCargoUnitsHintV1(directory,lineage,1660);
  expect(readCargoUnitsHintV1(directory,lineage)).toBe(1660);
  expect(readCargoUnitsHintV1(directory,["cargo","cargo:check"])).toBeUndefined();
 }finally{rmSync(directory,{recursive:true,force:true});}
});
