import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import budget from"../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json"with{type:"json"};
import{hostShareCapacityV1,partitionNeedBytesV1}from"../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📐️elastic/🟦️.ts";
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

/** 🧾️ A small host share cannot cut the born State image below the persistent charge: the real parent then fails the envelope (the playground refusal on a 30 GB free host, 1% share = 318767104 bytes). */
test("the host share never cuts the State image below the persistent charge",()=>{
 const state=budget.partitions.state,charge=persistentStatePolicyV1().chargeBytes,host=31263436*1024,db=new Database(":memory:");
 try{
  const unneeded=hostShareCapacityV1(state.capacityBytes,state.hostSharePercent,host),capacity=hostShareCapacityV1(state.capacityBytes,state.hostSharePercent,host,partitionNeedBytesV1(budget as never,"state",process.platform));
  const row=db.query("select ?1-1048576 as logical, ?1-1048576>=?2 as holds").get(unneeded,charge) as{logical:number;holds:number};
  expect(unneeded).toBe(318767104);expect(row.holds).toBe(0);
  const fixed=db.query("select ?1-1048576 as logical, ?1-1048576>=?2 as holds").get(capacity,charge) as{logical:number;holds:number};
  expect(fixed.holds).toBe(1);expect(capacity).toBe(state.capacityBytes);
  const policy={root:"/r",capacityBytes:capacity,maximumWorkspaceBytes:fixed.logical},parent={root:"/r",maximumPhysicalBytes:capacity};
  expect(isPersistentParentEnvelopeV1(policy,parent)).toBe(true);
  expect(isPersistentParentEnvelopeV1({...policy,maximumWorkspaceBytes:row.logical},{root:"/r",maximumPhysicalBytes:capacity})).toBe(false);
 }finally{db.close();}
});
