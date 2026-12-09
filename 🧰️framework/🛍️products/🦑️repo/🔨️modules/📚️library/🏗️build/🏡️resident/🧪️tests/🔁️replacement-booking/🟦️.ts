/** 🔁️ Contract: a replacement worker books at least the grant under which the heap that ended its predecessor stays within the recycle cap, and never a warm peak; equal to the Python oracle.
 * @see ../../../♻️recycle/🟨️.mjs */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import{SLICE_RECYCLE_POLICY_V1,sliceRecycleHeapMegabytesV1,sliceRecycleReplacementV1}from"../../../🧠️memory/♻️recycle/🟨️.mjs";
import cases from"./🔣️.json";

test("the declared policy is the vector policy",()=>{
 expect(SLICE_RECYCLE_POLICY_V1.needHeadroomBasisPoints).toBe(cases.policy.needHeadroomBasisPoints);
 expect(SLICE_RECYCLE_POLICY_V1.grantHeapShareBasisPoints).toBe(cases.policy.grantHeapShareBasisPoints);
});

test("the replacement booking equals the Python oracle and the vectors",()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(cases),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as [boolean,number,number][];
 cases.cases.forEach((item,at)=>{
  const got=sliceRecycleReplacementV1({carried:item.heap>0?{recycles:1,round:0,passes:0,owners:1,heapMegabytes:item.heap}:undefined,booking:{warm:item.warm,measuredMegabytes:item.measured}});
  expect([got.warm,got.measuredMegabytes,got.floorMegabytes],item.name).toEqual(expected[at]!);
  expect([got.warm,got.measuredMegabytes,got.floorMegabytes],item.name).toEqual([item.booksWarm,item.books,item.floor]);
 });
});

test("a grant at the floor lets the worker keep a heap of its predecessor's size: the cap is never below the need",()=>{
 for(const item of cases.cases.filter(row=>row.heap>0)){
  const floor=sliceRecycleReplacementV1({carried:{recycles:1,round:0,passes:0,owners:1,heapMegabytes:item.heap},booking:{warm:false,measuredMegabytes:0}}).floorMegabytes;
  const cap=sliceRecycleHeapMegabytesV1(16384,SLICE_RECYCLE_POLICY_V1,{measuredMegabytes:item.heap,grantMegabytes:floor});
  expect(cap,item.name).toBeGreaterThanOrEqual(Math.min(Math.ceil(item.heap*1.25),Math.floor(16384*0.25)));
 }
});
