/** ♻️ Contract: the recycle decision needs a threshold in the environment, a live heap above it and a recycle left; its error names both languages and carries the counters the next worker reads back unchanged.
 * @see ../🟨️.mjs */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import schema from "../🧬️schema/🔣️.json";
import {SLICE_RECYCLE_POLICY_V1 as policy,sliceRecycleCarriedV1,sliceRecycleDecisionV1,sliceRecycleEnvironmentV1,sliceRecycleErrorV1,sliceRecycleHeapMegabytesV1,sliceRecycleOfV1,sliceFootprintBytesV1,sliceFootprintRecycleDecisionV1} from "../🟨️.mjs";

const MiB=1048576,environment=sliceRecycleEnvironmentV1(undefined);

test("the policy is the schema, with both languages in every description",()=>{
 expect<unknown>(policy).toEqual(schema.definitions.Policy.const);expect(policy.heapMegabytes).toBe(2048);
 for(const text of[schema.description,schema.definitions.Policy.description,schema.definitions.State.description])expect(text).toMatch(/^EN: .+ DE: .+/su);
});

test("a worker recycles only above the threshold, only with a threshold, and never after the maximum",()=>{
 expect(sliceRecycleDecisionV1({environment,kept:0,evicted:0,heapBytes:(policy.heapMegabytes-1)*MiB})).toBeUndefined();
 expect(sliceRecycleDecisionV1({environment,kept:0,evicted:0,heapBytes:(policy.heapMegabytes+1)*MiB})).toEqual({heapMegabytes:policy.heapMegabytes+1,limitMegabytes:policy.heapMegabytes,recycles:1});
 expect(sliceRecycleDecisionV1({environment:{},kept:0,evicted:0,heapBytes:1e15})).toBeUndefined();
 expect(sliceRecycleDecisionV1({environment:{[policy.heapEnvironment]:"0"},kept:0,evicted:0,heapBytes:1e15})).toBeUndefined();
 expect(sliceRecycleDecisionV1({environment,kept:0,evicted:0,heapBytes:Number.NaN})).toBeUndefined();
 const spent={...environment,...sliceRecycleEnvironmentV1({recycles:policy.maximumRecycles,round:2,passes:3,owners:5,heapMegabytes:3000})};
 expect(sliceRecycleDecisionV1({environment:spent,kept:0,evicted:0,heapBytes:1e15})).toBeUndefined();
});

test("the counters travel through the environment and the error carries them in both languages",()=>{
 const decision=sliceRecycleDecisionV1({environment,kept:0,evicted:0,heapBytes:3000*MiB})!,error=sliceRecycleErrorV1({decision,round:2,passes:2,owners:1310});
 expect(error.code).toBe("SEMIO_SLICE_RECYCLE");expect(error.message.split("\n")).toHaveLength(2);
 expect(error.message).toContain("3000 MB");expect(error.message).toContain("recycle 1 of "+policy.maximumRecycles);expect(error.message).toContain("Erneuerung 1 von "+policy.maximumRecycles);
 expect(error.recycle).toEqual({recycles:1,round:2,passes:2,owners:1310,heapMegabytes:3000,limitMegabytes:policy.heapMegabytes});
 expect(sliceRecycleCarriedV1({...environment,...sliceRecycleEnvironmentV1(error.recycle)})).toEqual(error.recycle);
 const later=sliceRecycleErrorV1({decision:{...decision,recycles:2},round:3,passes:1,owners:1,carried:error.recycle});expect(later.recycle.passes).toBe(3);
 expect(sliceRecycleOfV1(Object.assign(new Error("wrapped"),{cause:error}))).toEqual(error.recycle);expect(sliceRecycleOfV1(new Error("plain"))).toBeUndefined();expect(sliceRecycleOfV1(undefined)).toBeUndefined();
 expect(sliceRecycleCarriedV1({[policy.stateEnvironment]:"{broken"})).toEqual({recycles:0,round:0,passes:0,owners:0,heapMegabytes:0,limitMegabytes:0});
});

test("below the ceiling a handover pays only when the next pass observes the declared share of the owners again (SQL oracle)",()=>{
 const db=new Database(":memory:");
 db.run("create table policy(limit_mb integer,share integer,ceiling integer)");db.run("insert into policy values(?,?,?)",[policy.heapMegabytes,policy.minimumEvictedBasisPoints,policy.ceilingBasisPoints]);
 const rows:{heap:number;kept:number;evicted:number}[]=[];
 for(const heap of[policy.heapMegabytes-1,policy.heapMegabytes,policy.heapMegabytes+1,2351,3071,3072,3073,9000])for(const [kept,evicted] of[[0,0],[1372,1],[1340,33],[1000,333],[1000,334],[999,334],[0,5],[5,0],[1,3]])rows.push({heap,kept,evicted});
 for(const row of rows){
  const oracle=db.query("select case when ?1<=limit_mb then 0 when ?2+?3=0 or ?3*10000>=(?2+?3)*share or ?1*10000>limit_mb*ceiling then 1 else 0 end as recycle from policy").get(row.heap,row.kept,row.evicted) as {recycle:number};
  const decision=sliceRecycleDecisionV1({environment,heapBytes:row.heap*MiB,kept:row.kept,evicted:row.evicted});
  expect(decision!==undefined).toBe(oracle.recycle===1);
 }
});

test("the live case: one path moved, no owner forgotten, a heap of 2351 MB stays in its worker; a heap past the ceiling does not",()=>{
 expect(sliceRecycleDecisionV1({environment,heapBytes:2351*MiB,kept:1373,evicted:0})).toBeUndefined();
 expect(sliceRecycleDecisionV1({environment,heapBytes:2195*MiB,kept:1340,evicted:33})).toBeUndefined();
 expect(sliceRecycleDecisionV1({environment,heapBytes:Math.ceil(policy.heapMegabytes*policy.ceilingBasisPoints/10000+1)*MiB,kept:1373,evicted:0})).toBeDefined();
});

test("the live case of the stalled read: a fresh worker that is not smaller than the one it replaced stays, one that shrank by the declared share may hand over again (SQL oracle)",()=>{
 const db=new Database(":memory:");
 db.run("create table policy(limit_mb integer,futile integer)");db.run("insert into policy values(?,?)",[policy.heapMegabytes,policy.futileBasisPoints]);
 for(const previous of[2494,2962,3025])for(const heap of[2049,2200,2494,2962,3025,3564,9000]){
  const carried={recycles:1,round:4,passes:2,owners:1035,heapMegabytes:previous},state={...environment,...sliceRecycleEnvironmentV1(carried)};
  const oracle=db.query("select case when ?1<=limit_mb then 0 when ?1*10000>=?2*futile then 0 else 1 end as recycle from policy").get(heap,previous) as {recycle:number};
  expect(sliceRecycleDecisionV1({environment:state,heapBytes:heap*MiB,kept:0,evicted:0})!==undefined).toBe(oracle.recycle===1);
 }
 expect(sliceRecycleDecisionV1({environment:{...environment,...sliceRecycleEnvironmentV1({recycles:1,round:4,passes:2,owners:1035,heapMegabytes:2962})},heapBytes:3025*MiB,kept:0,evicted:0})).toBeUndefined();
 expect(sliceRecycleDecisionV1({environment:{...environment,...sliceRecycleEnvironmentV1({recycles:1,round:4,passes:2,owners:1035,heapMegabytes:3564})},heapBytes:2962*MiB,kept:0,evicted:0})).toBeDefined();
 expect(sliceRecycleDecisionV1({environment,heapBytes:3000*MiB,kept:0,evicted:0})).toBeDefined();
});

test("the threshold follows the measured need of the scope, clamped by the grant and the host, and never below the host share",()=>{
 const host=16384,base=sliceRecycleHeapMegabytesV1(host);
 expect(base).toBe(1638);
 expect(sliceRecycleHeapMegabytesV1(host,policy,{})).toBe(base);
 expect(sliceRecycleHeapMegabytesV1(host,policy,{measuredMegabytes:1000})).toBe(base);
 expect(sliceRecycleHeapMegabytesV1(host,policy,{measuredMegabytes:1954})).toBe(2443);
 expect(sliceRecycleHeapMegabytesV1(host,policy,{measuredMegabytes:1954,grantMegabytes:2000})).toBe(1638);
 expect(sliceRecycleHeapMegabytesV1(host,policy,{measuredMegabytes:1954,grantMegabytes:4000})).toBe(2443);
 expect(sliceRecycleHeapMegabytesV1(host,policy,{measuredMegabytes:9000})).toBe(4096);
 expect(sliceRecycleHeapMegabytesV1(undefined,policy,{measuredMegabytes:9000})).toBe(policy.heapMegabytes);
});

test("a slice whose need exceeds the host share finishes after one handover; one that keeps growing is bounded by the maximum and the futile rule (simulation)",()=>{
 const host=16384,grant=6000;
 const run=(need:(worker:number)=>number)=>{
  let carried:ReturnType<typeof sliceRecycleCarriedV1>|undefined,handovers=0;
  for(let worker=0;worker<20;worker++){
   const environment=sliceRecycleEnvironmentV1(carried,policy,host,{grantMegabytes:grant}),decision=sliceRecycleDecisionV1({environment,heapBytes:need(worker)*MiB,kept:0,evicted:0});
   if(decision===undefined)return{finished:true,handovers};
   handovers++;carried=sliceRecycleErrorV1({decision,round:1,passes:1,owners:1,carried}).recycle;
  }
  return{finished:false,handovers};
 };
 expect(run(()=>2000)).toEqual({finished:true,handovers:1});
 expect(run(()=>1954)).toEqual({finished:true,handovers:1});
 expect(run(worker=>2000+worker*600).handovers).toBeLessThanOrEqual(policy.maximumRecycles);
 expect(run(()=>1000)).toEqual({finished:true,handovers:0});
});

test("the handover message states the scaled limit that ended the worker, not the policy maximum",()=>{
 const decision=sliceRecycleDecisionV1({environment:sliceRecycleEnvironmentV1(undefined,policy,16384),heapBytes:1700*MiB,kept:0,evicted:0})!;
 expect(decision.limitMegabytes).toBe(1638);
 const error=sliceRecycleErrorV1({decision,round:1,passes:1,owners:1});
 expect(error.message).toContain("above 1638 MB");expect(error.recycle.limitMegabytes).toBe(1638);
});

test("footprint recycle: a worker above its own budget after a collection hands the remaining owners over, otherwise it stays",()=>{
 const budgetBytes=2850*MiB,base={environment,budgetBytes,remaining:600};
 expect(sliceFootprintBytesV1({heapUsed:1540*MiB,external:1100*MiB})).toBe(2640*MiB);
 expect(sliceFootprintRecycleDecisionV1({...base,footprintBytes:2640*MiB})).toBeUndefined();
 expect(sliceFootprintRecycleDecisionV1({...base,footprintBytes:3158*MiB})).toEqual({heapMegabytes:3158,limitMegabytes:2850,recycles:1});
 expect(sliceFootprintRecycleDecisionV1({...base,footprintBytes:3158*MiB,remaining:0})).toBeUndefined();
 expect(sliceFootprintRecycleDecisionV1({...base,environment:{},footprintBytes:3158*MiB})).toBeUndefined();
 expect(sliceFootprintRecycleDecisionV1({...base,footprintBytes:Number.NaN})).toBeUndefined();
});

test("footprint recycle: bounded by the maximum and never repeated by a fresh worker that is not smaller",()=>{
 const base={budgetBytes:2850*MiB,remaining:10,footprintBytes:3100*MiB},spent={...environment,...sliceRecycleEnvironmentV1({recycles:policy.maximumRecycles,round:0,passes:0,owners:5,heapMegabytes:4000})};
 expect(sliceFootprintRecycleDecisionV1({...base,environment:spent})).toBeUndefined();
 const once={...environment,...sliceRecycleEnvironmentV1({recycles:1,round:0,passes:0,owners:5,heapMegabytes:3200})};
 expect(sliceFootprintRecycleDecisionV1({...base,environment:once})).toBeUndefined();
 expect(sliceFootprintRecycleDecisionV1({...base,environment:once,footprintBytes:2860*MiB})).toEqual({heapMegabytes:2860,limitMegabytes:2850,recycles:2});
 expect(policy.footprintEveryOwners).toBeGreaterThan(0);
});
