import {expect, test} from "bun:test";
import policy from "../🔣️policy.json" with {type:"json"};
import {readRepositoryCacheBudgetV1} from "../🟦️.ts";

test("the portable budget reader corpus preserves the operational bounds of every partition",async()=>{
 const corpus=(await import("./🧫️fixtures/budget-reader.json")).default;
 for(const row of corpus.cases){
  const value=structuredClone(policy);
  for(const [path,replacement] of row.set){
   const parts=String(path).split("."),last=parts.pop()!;
   let target:Record<string,unknown>=value;
   for(const part of parts)target=target[part] as Record<string,unknown>;
   target[last]=replacement;
  }
  const read=()=>readRepositoryCacheBudgetV1(value,row.existing);
  if(!row.accepted){expect(read,row.id).toThrow();continue;}
  const ledger=read(),actual:Record<string,string|number>={maximumBytes:ledger.maximumBytes,maximumControlBytes:ledger.maximumControlBytes,partitionBytes:ledger.partitionBytes,headroomBytes:ledger.headroomBytes};
  for(const [id,part] of Object.entries(ledger.partitions))for(const key of ["directory","capacityBytes","maximumLogicalBytes","maximumArtifactBytes","filesystemBytes","usableBytes"] as const)actual[id+"."+key]=part[key];
  expect(actual,row.id).toEqual({...corpus.base,...row.expectedChanges});
 }
});

test("an authored publication ceiling stays distinct even when equal to the filesystem", async()=>{
 const fixture=(await import("./🧫️fixtures/ceiling-provenance.json")).default;
 for(const row of fixture.cases){
  const value=structuredClone(policy);
  const partition=value.partitions.products as typeof value.partitions.products & { maximumArtifactBytes?: number };
  if(row.value===null) delete partition.maximumArtifactBytes;
  else partition.maximumArtifactBytes=row.value;
  const result=readRepositoryCacheBudgetV1(value).partitions.products;
  expect(result.maximumArtifactBytes,row.id).toBe(row.expectedBytes);
  expect(result.maximumArtifactBytesAuthored,row.id).toBe(row.authored);
 }
});
