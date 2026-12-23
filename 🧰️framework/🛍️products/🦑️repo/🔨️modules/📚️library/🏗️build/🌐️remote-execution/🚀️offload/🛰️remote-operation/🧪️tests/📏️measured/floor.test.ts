/** 🪜️ Contract: no stored or declared value leads a fleet `test-file` run to ask for less memory than the worker needs to prepare its source snapshot, and a file without a stored value asks for the class of a test file.
 * @see ../../📐️policy/🟦️.ts ../../../../../📸️snapshot/🪶️preparation/🟦️.ts */
import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import buildPolicy from "../../../../../🔣️policy.json" with {type:"json"};
import {CHECKOUT_TEST_POLICY_V1} from "../../../🔬️checkout-test/📐️policy/🟦️.ts";
import {remoteExecutionNeedMegabytesV1} from "../../../../🌡️load/🧮️need/🟦️.ts";
import {remoteBudgetV1,remoteMeasuredMemoryMegabytesV1,remoteMemoryFloorMegabytesV1,remoteOperationTableV1} from "../../📐️policy/🟦️.ts";

const row=remoteOperationTableV1().get("test-file")!,rules=CHECKOUT_TEST_POLICY_V1.measured,preparation=buildPolicy.hostCapacity.kinds.script.megabytes;

test("every stored peak from 1 to 9000 MB asks for at least the preparation, equal to an independent SQLite model",()=>{
 const database=new Database(":memory:");
 try{
  const model=database.query("with recursive peaks(value) as (select 1 union all select value+1 from peaks where value<9000) select value as peak,max(?1,min(?2,max(?3,(value*?4+9999)/10000))) as asked from peaks order by value").all(preparation,rules.maximumMegabytes,rules.minimumMegabytes,rules.marginBasisPoints) as readonly {peak:number;asked:number}[];
  expect(model).toHaveLength(9000);
  for(const {peak,asked} of model){
   const memory=remoteBudgetV1(row,{seconds:60,memoryMegabytes:remoteMeasuredMemoryMegabytesV1(row,["a.test.ts"],()=>peak)}).memoryMegabytes;
   if(memory!==asked)expect(memory,`peak ${peak}`).toBe(asked);
  }
  expect(Math.min(...model.map(item=>item.asked))).toBe(preparation);
 }finally{database.close();}
});

test("a file without a stored peak asks for the class of a test file and an explicit small request is lifted to the floor",()=>{
 expect(remoteBudgetV1(row,{seconds:60,memoryMegabytes:remoteMeasuredMemoryMegabytesV1(row,["a.test.ts"],()=>undefined)}).memoryMegabytes).toBe(remoteExecutionNeedMegabytesV1("test-file"));
 expect(remoteExecutionNeedMegabytesV1("test-file")).toBeLessThan(row.spec.memoryMegabytes);
 expect(remoteMemoryFloorMegabytesV1(row)).toBe(Math.max(preparation,rules.minimumMegabytes));
 for(const memoryMegabytes of [1,256,512,767])expect(remoteBudgetV1(row,{seconds:60,memoryMegabytes}).memoryMegabytes).toBe(preparation);
});
