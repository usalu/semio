import{expect,test}from"bun:test";
import{fileURLToPath}from"node:url";
import{repositoryCommandKernelKeyV1,repositoryCommandKernelV1,repositoryCommandKindNestsV1}from"../../../⌨️command/🧭️selection/🟦️.ts";
import kernelSchema from"../../../⌨️command/🧭️selection/🧬️schema/🔣️.json"with{type:"json"};
import{acquirePartitionGroupV1,partitionGroupV1,partitionUsableV1,releasePartitionPinV1}from"../../🔀️partition/📌️retention/🟦️.ts";
import{readSealedPointerV1,sealedEntryOfV1,writeSealedCheckedV1}from"../../🟦️.ts";
import{groupWorldV1}from"../../🧪️tests/🧫️fixtures/🧲️group-world.ts";
import{startImplementationV1}from"../🟦️.ts";

const argv=["repo","--help"],environment={SEMIO_REPO_SEAL:"sealed",SEMIO_LANGUAGE:"en"};
const door=repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../🚪️entry/🟦️.ts",import.meta.url)));
const kernel=repositoryCommandKernelV1(argv.slice(1),environment),kernels=(kernel&&repositoryCommandKindNestsV1(kernel.kind)?Object.values(kernelSchema.properties.kernels.const).map(path=>repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../../⌨️command/"+path,import.meta.url)))):[repositoryCommandKernelKeyV1(kernel!.entry)]);

const tenMinutes=()=>Date.now()-600_000;
const seed=(world:ReturnType<typeof groupWorldV1>,incoherent:boolean)=>{
 const names=[door,...kernels],old=names.map(name=>world.install(name,"old","same",tenMinutes()));
 const admission=acquirePartitionGroupV1(world.root,door,kernels,partitionGroupV1(old[0]!,old.slice(1)),world.policy);releasePartitionPinV1(world.root,admission.token,world.policy);
 const next=names.map((name,index)=>world.install(name,"new",incoherent?"moved"+index:"same",tenMinutes()));
 for(const pointer of next)writeSealedCheckedV1(sealedEntryOfV1(world.root,pointer.entry,world.policy),{version:1,entry:pointer.entry,digest:pointer.digest,atMs:Date.now(),drifted:false,refreshedAtMs:null});
 return{old,next};
};
const start=async(world:ReturnType<typeof groupWorldV1>,promoted:string[],asked:unknown[],alive:number)=>{
 const prior=process.exitCode,stderr=process.stderr.write.bind(process.stderr),said:string[]=[];
 process.stderr.write=((text:string)=>{said.push(String(text));return true;}) as never;
 try{
  await startImplementationV1(world.root,argv,environment,{policy:world.policy,refresh:()=>undefined,refreshIdle:()=>false,
   promotionCapacity:async(incoming,_write,signal,work)=>work({...incoming,SEMIO_HOST_CAPACITY_GRANT:"fixture"},signal??new AbortController().signal),
   promote:async(_root,entry,_environment)=>{promoted.push(entry);return{status:"fresh",pointer:readSealedPointerV1(sealedEntryOfV1(world.root,entry,world.policy))!};},
   groupRefresh:(root,entry,list)=>{asked.push({root,entry,list});return alive;}});
 }finally{process.stderr.write=stderr;process.exitCode=prior;}
 return said.join("");
};

test("a start whose door and kernels disagree runs the last coherent group, chases nothing and asks one promoter",async()=>{
 const world=groupWorldV1({},"process.exit(0);"),promoted:string[]=[],asked:unknown[]=[];
 try{
  const{old,next}=seed(world,true);
  expect(partitionUsableV1(world.root,partitionGroupV1(next[0]!,next.slice(1)),world.policy),"the current pointers disagree").toBe(false);
  expect(partitionUsableV1(world.root,partitionGroupV1(old[0]!,old.slice(1)),world.policy),"the committed group agrees").toBe(true);
  const said=await start(world,promoted,asked,process.pid);
  expect(promoted,"no promotion is chased").toEqual([]);
  expect(asked).toEqual([{root:world.root,entry:door,list:kernels}]);
  expect(said).toContain("process "+process.pid);expect(said).toContain("partition-incoherent");
  const second=await start(world,promoted,asked,process.pid);
  expect(asked.length,"a promoter that lives is joined, not started again").toBe(1);
  expect(second).toContain("already in flight");
 }finally{world.dispose();}
});

test("a start whose captures agree asks nobody and promotes nothing",async()=>{
 const world=groupWorldV1({},"process.exit(0);"),promoted:string[]=[],asked:unknown[]=[];
 try{seed(world,false);await start(world,promoted,asked,process.pid);expect(promoted).toEqual([]);expect(asked).toEqual([]);}finally{world.dispose();}
});

test("a start nobody serves chases once, as before",async()=>{
 const world=groupWorldV1({},"process.exit(0);"),promoted:string[]=[],asked:unknown[]=[];
 try{
  const names=[door,...kernels];names.forEach((name,index)=>world.install(name,"new","moved"+index,tenMinutes()));
  for(const name of names){const pointer=readSealedPointerV1(sealedEntryOfV1(world.root,name,world.policy))!;writeSealedCheckedV1(sealedEntryOfV1(world.root,name,world.policy),{version:1,entry:name,digest:pointer.digest,atMs:Date.now(),drifted:false,refreshedAtMs:null});}
  await start(world,promoted,asked,process.pid);
  expect(promoted.length,"the door and every kernel are promoted").toBeGreaterThanOrEqual(names.length);expect(new Set(promoted).size).toBe(names.length);expect(asked).toEqual([]);
 }finally{world.dispose();}
});
