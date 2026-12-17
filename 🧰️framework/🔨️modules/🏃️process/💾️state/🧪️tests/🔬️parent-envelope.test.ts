import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import budget from"../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json"with{type:"json"};
import{persistentStatePolicyV1,persistentStateArtifactBudgetV1,isPersistentParentEnvelopeV1}from"../📋️layout/🟦️.ts";

/** 🧾️ The disjoint State partition (artifact budget = filesystem - charge) is an actual persistent parent; wrong roots, capacities or sizes are not. */
test("the declared State partition satisfies the persistent parent envelope while mismatches are refused",()=>{
 const state=budget.partitions.state,charge=persistentStatePolicyV1().chargeBytes,db=new Database(":memory:");
 try{
  const row=db.query("select ?1-?2 as artifact, ?1>=?2 as holds, ?3 as physical").get(state.maximumLogicalBytes,charge,state.capacityBytes) as{artifact:number;holds:number;physical:number};
  expect(state.maximumArtifactBytes).toBe(row.artifact);expect(row.holds).toBe(1);
  expect(state.maximumArtifactBytes).toBe(persistentStateArtifactBudgetV1(state.maximumLogicalBytes));expect(state.maximumArtifactBytes).toBeLessThan(charge);
  const policy={root:"/r",capacityBytes:row.physical,maximumWorkspaceBytes:state.maximumLogicalBytes},parent={root:"/r",maximumPhysicalBytes:row.physical};
  expect(isPersistentParentEnvelopeV1(policy,parent)).toBe(true);
  expect(isPersistentParentEnvelopeV1({...policy,root:"/x"},parent)).toBe(false);
  expect(isPersistentParentEnvelopeV1({...policy,capacityBytes:row.physical-1},parent)).toBe(false);
  expect(isPersistentParentEnvelopeV1({...policy,maximumWorkspaceBytes:charge-1},parent)).toBe(false);
 }finally{db.close();}
});

