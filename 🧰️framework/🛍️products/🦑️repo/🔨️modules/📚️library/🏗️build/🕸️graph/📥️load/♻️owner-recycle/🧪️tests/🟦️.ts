import {expect,test} from "bun:test";
import cases from "./🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import {OWNER_RECYCLE_POLICY_V1,createOwnerRecycleV1,inventoryHandoverV1} from "../🟦️.ts";
import {sliceRecycleEnvironmentV1,sliceRecycleOfV1} from "../../../../🧠️memory/♻️recycle/🟨️.mjs";

test("the pace is the schema",()=>{
 expect<unknown>(OWNER_RECYCLE_POLICY_V1).toEqual(schema.$defs.Policy.const);
 expect(schema.description).toMatch(/^EN: .+ DE: .+/su);
});

for(const row of cases.cases){
 test("owner recycle: "+row.name,()=>{
  const base=(row as {environment?:Record<string,string>}).environment??cases.environment,state=(row as {state?:{recycles:number;round:number;passes:number;owners:number;heapMegabytes:number}}).state;
  const environment={...base,...state===undefined?{}:sliceRecycleEnvironmentV1(state)};
  let flushes=0,thrownAt:number|undefined,error:unknown;
  const recycle=createOwnerRecycleV1({environment,heapBytes:()=>row.heapMegabytes*1048576,flush:()=>{flushes++;return true;}});
  for(let owner=1;owner<=row.owners;owner++){
   try{recycle.afterOwner();}catch(raised){thrownAt=owner;error=raised;break;}
  }
  expect(thrownAt!==undefined).toBe(row.thrown);
  expect(flushes).toBe(row.thrown?(row as {flushes:number}).flushes:0);
  if(row.thrown){
   const carried=sliceRecycleOfV1(error);
   expect(carried?.heapMegabytes).toBe(row.heapMegabytes);
   expect(carried?.recycles).toBe((state?.recycles??0)+1);
   expect(carried?.owners).toBe(thrownAt!);
   expect(thrownAt!%OWNER_RECYCLE_POLICY_V1.everyOwners).toBe(0);
   expect(thrownAt!).toBeGreaterThanOrEqual(OWNER_RECYCLE_POLICY_V1.minimumOwners);
  }
 });
}

test("memory bound: a closure of 1116 owners is read by workers that never pass the threshold by more than one check interval, handing over through the checkpoint",()=>{
 const {limitMegabytes,ownerMegabytes,restoredOwnerMegabytes,baseMegabytes,owners}=cases.memory;
 let finished=0,workers=0,peak=0,state:{recycles:number;round:number;passes:number;owners:number;heapMegabytes:number}|undefined;
 while(finished<owners&&workers<10){
  workers++;
  const environment={...cases.environment,...state===undefined?{}:sliceRecycleEnvironmentV1(state),SEMIO_SLICE_RECYCLE_HEAP_MB:String(limitMegabytes)};
  let heap=baseMegabytes+finished*restoredOwnerMegabytes,count=0,durable=finished;
  const recycle=createOwnerRecycleV1({environment,heapBytes:()=>heap*1048576,flush:()=>{durable=finished;return true;}});
  try{
   while(finished<owners){heap+=ownerMegabytes;finished++;count++;peak=Math.max(peak,heap);recycle.afterOwner();}
  }catch(raised){
   state=sliceRecycleOfV1(raised);expect(state).toBeDefined();finished=durable;
  }
 }
 expect(finished).toBe(owners);
 expect(workers).toBeLessThanOrEqual(4);
 expect(peak).toBeLessThanOrEqual(limitMegabytes+OWNER_RECYCLE_POLICY_V1.everyOwners*ownerMegabytes);
});

for(const row of cases.handover as {name:string;state?:{recycles:number;round:number;passes:number;owners:number;heapMegabytes:number};heapMegabytes:number;durable:boolean;thrown:boolean}[]){
 test("inventory handover: "+row.name,()=>{
  const environment={...cases.environment,...row.state===undefined?{}:sliceRecycleEnvironmentV1(row.state),SEMIO_SLICE_RECYCLE_HEAP_MB:cases.environment.SEMIO_SLICE_RECYCLE_HEAP_MB};
  let error:unknown;
  try{inventoryHandoverV1({environment,heapBytes:()=>row.heapMegabytes*1048576,durable:()=>row.durable,owners:1116});}catch(raised){error=raised;}
  expect(error!==undefined).toBe(row.thrown);
  if(row.thrown)expect(sliceRecycleOfV1(error)?.recycles).toBe((row.state?.recycles??0)+1);
 });
}

test("a handover is refused while the checkpoint cannot hold what the owners finished, and happens at the next check once it can",()=>{
 const environment={...cases.environment};
 let durable=false,flushes=0;
 const recycle=createOwnerRecycleV1({environment,heapBytes:()=>5000*1048576,flush:()=>{flushes++;return durable;}});
 let thrownAt:number|undefined;
 for(let owner=1;owner<=40;owner++){
  if(owner===24)durable=true;
  try{recycle.afterOwner();}catch{thrownAt=owner;break;}
 }
 expect(thrownAt).toBe(24);
 expect(flushes).toBe(2);
});
