import{expect,test}from"bun:test";
import{rmSync}from"node:fs";
import{acquirePartitionGroupV1,partitionGroupV1,partitionServesV1,releasePartitionPinV1}from"../../🔀️partition/📌️retention/🟦️.ts";
import{sealedEntryOfV1}from"../../🟦️.ts";
import{groupWorldV1}from"../🧫️fixtures/🧲️group-world.ts";
import cases from"./serves.json"with{type:"json"};

test.each(cases)("a start is served by a stored coherent group that covers its kernels: $name",row=>{
 const world=groupWorldV1();
 try{
  for(const stored of row.stored){
   const door=world.install(stored.door,"a","same"),kernels=stored.kernels.map(name=>world.install(name,"a","same")),admission=acquirePartitionGroupV1(world.root,stored.door,stored.kernels,partitionGroupV1(door,kernels),world.policy);
   releasePartitionPinV1(world.root,admission.token,world.policy);
   if("damage" in stored)rmSync(sealedEntryOfV1(world.root,stored.damage as string,world.policy).snapshot(kernels.find(value=>value.entry===stored.damage)!.digest),{force:true});
  }
  expect(partitionServesV1(world.root,row.request.door,row.request.kernels,world.policy)).toBe(row.served);
 }finally{world.dispose();}
});

test("an earlier group serves when the newest one was damaged",()=>{
 const world=groupWorldV1();
 try{
  const first=world.install("door","a","same"),kernel=world.install("one","a","same"),old=acquirePartitionGroupV1(world.root,"door",["one"],partitionGroupV1(first,[kernel]),world.policy);releasePartitionPinV1(world.root,old.token,world.policy);
  const door=world.install("door","b","same"),newer=world.install("one","b","same"),next=acquirePartitionGroupV1(world.root,"door",["one"],partitionGroupV1(door,[newer]),world.policy);releasePartitionPinV1(world.root,next.token,world.policy);
  rmSync(sealedEntryOfV1(world.root,"one",world.policy).snapshot(newer.digest),{force:true});
  expect(partitionServesV1(world.root,"door",["one"],world.policy)).toBe(true);
  rmSync(sealedEntryOfV1(world.root,"one",world.policy).snapshot(kernel.digest),{force:true});
  expect(partitionServesV1(world.root,"door",["one"],world.policy)).toBe(false);
 }finally{world.dispose();}
});
