/** ♻️ Contract: a pass boundary hands the read to a fresh worker only when the next pass observes a declared share of the owners again or the heap is past the ceiling; a boundary that forgets few or none of the owners continues in the same worker and keeps every verified owner.
 * @see ../🟦️.ts
 * @see ../../../../🧠️memory/♻️recycle/🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {createPassReuseV1} from "../🟦️.ts";
import {SLICE_RECYCLE_POLICY_V1 as policy,sliceRecycleEnvironmentV1,sliceRecycleOfV1} from "../../../../🧠️memory/♻️recycle/🟨️.mjs";

const MiB=1048576;
const reuse=(size:number,forget:number,heapMegabytes:number)=>{
 let held=size;const lines:string[]=[];
 const memo={get size(){return held;},evictReferencing:()=>{held-=forget;return forget;}} as never;
 return {lines,reuse:createPassReuseV1({memo,environment:sliceRecycleEnvironmentV1(undefined),heapBytes:()=>heapMegabytes*MiB,say:line=>{lines.push(line);}})};
};
const boundary=(value:ReturnType<typeof reuse>)=>{value.reuse.boundary({round:1,moved:[]});try{value.reuse.boundary({round:2,moved:["/a"]});return undefined;}catch(error){return sliceRecycleOfV1(error);}};

test("the live read: one path moved, no owner forgotten, heap 2351 MB stays in the worker and says its boundary",()=>{
 const value=reuse(1373,0,2351);
 expect(boundary(value)).toBeUndefined();
 expect(value.lines).toHaveLength(1);expect(JSON.parse(value.lines[0]!.slice(14))).toMatchObject({evicted:0,entries:1373,heap:2351});
});

test("33 of 1373 owners forgotten keeps the worker; a third of them forgotten hands the read over",()=>{
 expect(boundary(reuse(1373,33,2195))).toBeUndefined();
 const state=boundary(reuse(1373,460,2195));
 expect(state).toMatchObject({recycles:1,round:2,heapMegabytes:2195});
});

test("a heap past the ceiling hands the read over whatever the pass forgets",()=>{
 const heap=Math.ceil(policy.heapMegabytes*policy.ceilingBasisPoints/10000)+1;
 expect(boundary(reuse(1373,0,heap))).toMatchObject({recycles:1,heapMegabytes:heap});
});

test("the live read: root churn by non-member files forgets no owner at the boundary, the same moved set twice forgets by the plain rule",async()=>{
 const {createReadTakenMemoV1}=await import("../🟦️.ts"),{mkdtempSync,mkdirSync,rmSync,writeFileSync}=await import("node:fs"),{tmpdir}=await import("node:os"),{join}=await import("node:path");
 const root=mkdtempSync(join(tmpdir(),"pass-reuse-")),lines:string[]=[];
 try{
  mkdirSync(join(root,"pkg"));writeFileSync(join(root,"pkg","Cargo.toml"),"");
  const memo=createReadTakenMemoV1();
  for(let at=0;at<20;at++)memo.remember("owner-"+at,{key:"k",project:{at},rows:[{kind:"readdir",path:root},{kind:"file",path:join(root,"pkg","Cargo.toml")}]});
  const reuse=createPassReuseV1({memo,environment:sliceRecycleEnvironmentV1(undefined),say:line=>{lines.push(line);}});
  writeFileSync(join(root,".gitignore"),"x");writeFileSync(join(root,"offload-reachable.json"),"{}");
  const moved=[join(root,".gitignore"),join(root,"offload-reachable.json"),root];
  reuse.boundary({round:0,moved:[]});reuse.boundary({round:1,moved});
  expect(JSON.parse(lines[0]!.slice(14))).toMatchObject({moved:3,evicted:0,entries:20});
  reuse.boundary({round:2,moved});
  expect(JSON.parse(lines[1]!.slice(14))).toMatchObject({moved:3,evicted:20,entries:0});
 }finally{rmSync(root,{recursive:true,force:true});}
});
