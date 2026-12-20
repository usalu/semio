import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import vectors from"./parent-envelope.json"with{type:"json"};
import budget from"../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json"with{type:"json"};
import{persistentStatePolicyV1,persistentStateArtifactBudgetV1,isPersistentParentEnvelopeV1}from"../📋️layout/🟦️.ts";

/** 🧾️ The disjoint State partition (artifact budget = filesystem - charge) is an actual persistent parent; wrong roots, capacities or sizes are not. */
test("the declared State partition satisfies the persistent parent envelope while mismatches are refused",()=>{
 const state=budget.partitions.state,charge=persistentStatePolicyV1().chargeBytes,db=new Database(":memory:");
 try{
  const row=db.query("select ?1-?2 as artifact, ?1>=?2 as holds, ?3 as physical").get(state.maximumLogicalBytes,charge,state.capacityBytes) as{artifact:number;holds:number;physical:number};
  expect(state.maximumArtifactBytes).toBe(row.artifact);expect(row.holds).toBe(1);
  expect(state.maximumArtifactBytes).toBe(persistentStateArtifactBudgetV1(state.maximumLogicalBytes));expect(state.maximumArtifactBytes).toBeLessThan(charge);
  const parent={root:"/r",filesystemBytes:state.maximumLogicalBytes,maximumPhysicalBytes:row.physical};
  for(const vector of vectors){
   const work=vector.chargeLimit?charge:parent.filesystemBytes;
   const source={...parent,filesystemBytes:work};
   const policy={root:vector.sameRoot?parent.root:"/x",capacityBytes:row.physical+vector.capacityDelta,maximumWorkspaceBytes:work+vector.workspaceDelta};
   const oracle=db.query("select ?1=?2 and ?3=?4 and ?5=?6 and ?5>?7 as allowed").get(policy.root,source.root,policy.capacityBytes,source.maximumPhysicalBytes,policy.maximumWorkspaceBytes,source.filesystemBytes,charge) as{allowed:number};
   expect(isPersistentParentEnvelopeV1(policy,source)).toBe(Boolean(oracle.allowed));
   expect(Boolean(oracle.allowed)).toBe(vector.allowed);
  }
 }finally{db.close();}
});

