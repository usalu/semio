import{test,expect}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import schema from"../../🧬️schema/🔣️.json"with{type:"json"};
import{cargoGrantCheckFloorV1,cargoGrantFloorV1,cargoOrchestrationMegabytesV1,readCargoUnitsHintV1,writeCargoUnitsHintV1}from"../../🟦️.ts";
import cases from"./🧫️floor.json"with{type:"json"};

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

/** 🧱️ Contract: the floor of an orchestration grant has one source (`cargoGrantFloorV1`) and an inherited grant is judged by the floor it was admitted for; equal to an independent Python model of the same rule.
 * @see ./🐍️floor.py */
test("the grant floor and the floor an inherited grant is checked against equal the independent model, and a drifted unit hint never fails a grant admitted for its floor",()=>{
 const rule=policy.orchestration,run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️floor.py")],{input:JSON.stringify({...cases,rule}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as {floors:number[];admitted:number[]};
 cases.floors.forEach((row,at)=>{
  expect(cargoOrchestrationMegabytesV1(row.fixed,row.units??undefined),row.name).toBe(row.floor);
  expect(expected.floors[at],row.name).toBe(row.floor);
 });
 cases.admitted.forEach((row,at)=>{
  const environment=row.carried===null?{}:{[rule.floorEnvironment]:row.carried};
  expect(cargoGrantCheckFloorV1(environment,row.grant??undefined,row.current,row.fixed),row.name).toBe(row.check);
  expect(expected.admitted[at],row.name).toBe(row.check);
 });
});

test("every side that sizes a grant reads the floor of the unit hint through one function",()=>{
 const directory=mkdtempSync(join(tmpdir(),"orch-")),lineage=["cargo","cargo:check","cargo:check:y"];
 try{
  for(const row of cases.floors.filter(candidate=>candidate.units!==null)){
   writeCargoUnitsHintV1(directory,lineage,row.units!);
   expect(cargoGrantFloorV1(row.fixed,directory,lineage),row.name).toBe(row.floor);
  }
  expect(cargoGrantFloorV1(1536,directory,["cargo","cargo:test"])).toBe(cargoOrchestrationMegabytesV1(1536,undefined));
 }finally{rmSync(directory,{recursive:true,force:true});}
});
