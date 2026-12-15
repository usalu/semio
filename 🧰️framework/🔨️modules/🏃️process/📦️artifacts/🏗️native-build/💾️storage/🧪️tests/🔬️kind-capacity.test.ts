import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{nativeStorageKindCapacityV1}from"../🟦️.ts";

/** 🧾️ The persistent-state charge is bounded by the workspace, never by the disjoint artifact budget that excludes it. */
test("persistent-state is capped by the workspace while artifacts keep the artifact budget",()=>{
 const policy={maximumWorkspaceBytes:2147483648,maximumArtifactBytes:1071644672},charge=1075838976,db=new Database(":memory:");
 try{
  const row=db.query("select ?1<=?2 as fits, ?1<=?3 as old").get(charge,policy.maximumWorkspaceBytes,policy.maximumArtifactBytes) as{fits:number;old:number};
  expect(row).toEqual({fits:1,old:0});
  expect(charge<=nativeStorageKindCapacityV1(policy,"persistent-state")).toBe(true);
  expect(nativeStorageKindCapacityV1(policy,"compiler-state")).toBe(policy.maximumWorkspaceBytes);
  expect(nativeStorageKindCapacityV1(policy,"artifact-publication")).toBe(policy.maximumArtifactBytes);
 }finally{db.close();}
});
