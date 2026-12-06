import{test,expect}from"bun:test";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import schema from"../../🧬️schema/🔣️.json"with{type:"json"};
import{cargoOrchestrationMegabytesV1,readCargoUnitsHintV1,writeCargoUnitsHintV1}from"../../🟦️.ts";

const policy=schema.definitions.Policy.const;

/** 🎻️ The orchestrator that was killed at 1960 MB for about 1660 units must be reserved above that; small and unknown graphs reserve the declared floor, never more than the operation's flat reservation. */
test("the orchestration reservation grows with the measured unit count and never shrinks below the flat one",()=>{
 const floor=policy.orchestration.floorMegabytes;
 expect(floor).toBeLessThan(1536);
 expect(cargoOrchestrationMegabytesV1(1536,undefined)).toBe(floor);
 expect(cargoOrchestrationMegabytesV1(1536,100)).toBe(floor);
 expect(cargoOrchestrationMegabytesV1(512,undefined)).toBe(512);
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
