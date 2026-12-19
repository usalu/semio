import{expect,test}from"bun:test";
import{partitionServesV1}from"../../../🔀️partition/📌️retention/🟦️.ts";
import{refreshSealedGroupV1,type GroupRefreshPortsV1}from"../🟦️.ts";
import{groupWorldV1}from"../../../🧪️tests/🧫️fixtures/🧲️group-world.ts";
import scenarios from"./scenarios.json"with{type:"json"};

const door="door",kernels=["one","two"],names=[door,...kernels];
const harness=(rounds:readonly{shared:readonly string[];statuses?:readonly string[]}[],options:{aborted?:boolean}={})=>{
 const world=groupWorldV1({settleMilliseconds:0}),generations=new Map<unknown,number>(),calls:{path:string;round:number;generation:unknown;admitted:string|undefined;due:boolean}[]=[];
 const ports:Partial<GroupRefreshPortsV1>={
  capacity:async(environment,signal,work)=>work({...environment,SEMIO_HOST_CAPACITY_GRANT:"fixture"},signal,()=>Promise.resolve()),
  promote:async(_root,path,environment,_signal,generation,due)=>{
   if(!generations.has(generation))generations.set(generation,generations.size);
   const round=generations.get(generation)!,row=rounds[round]??rounds.at(-1)!,index=names.indexOf(path);
   calls.push({path,round,generation,admitted:environment.SEMIO_HOST_CAPACITY_GRANT,due:typeof due==="function"});
   return{status:row.statuses?.[index]??"promoted",pointer:world.install(path,"round"+round,row.shared[index]!)};
  },
  parallel:()=>1,sleep:()=>Promise.resolve(),
 };
 const controller=new AbortController();if(options.aborted)controller.abort();
 return{world,calls,run:()=>refreshSealedGroupV1({root:world.root,door,kernels,environment:{},signal:controller.signal,policy:world.policy,ports})};
};

test.each(scenarios)("the group worker commits one coherent group or none: $name",async row=>{
 const{world,calls,run}=harness(row.rounds);
 try{
  const answer=await run();
  expect<unknown>(answer.status).toBe(row.status);expect(answer.rounds).toBe(row.roundsRun);
  if(row.promotions!==null)expect(answer.promotions).toBe(row.promotions);
  expect(calls.every(call=>call.admitted==="fixture"&&call.due)).toBe(true);
  for(const round of new Set(calls.map(call=>call.round))){
   const inRound=calls.filter(call=>call.round===round);
   expect(inRound[0]!.path,"the door is promoted first").toBe(door);
   expect(new Set(inRound.map(call=>call.generation)).size,"one read generation per round").toBe(1);
  }
  expect(new Set(calls.map(call=>call.generation)).size,"a new generation per round").toBe(new Set(calls.map(call=>call.round)).size);
  expect(partitionServesV1(world.root,door,kernels,world.policy)).toBe(row.status==="committed");
 }finally{world.dispose();}
});

test("a worker that was cancelled promotes nothing",async()=>{
 const{world,calls,run}=harness([{shared:["x","x","x"]}],{aborted:true});
 try{expect(await run()).toEqual({status:"cancelled",rounds:0,promotions:0});expect(calls).toEqual([]);}finally{world.dispose();}
});

test("a capacity that is refused ends the worker without a promotion",async()=>{
 const world=groupWorldV1();
 try{
  const answer=await refreshSealedGroupV1({root:world.root,door,kernels,environment:{},signal:new AbortController().signal,policy:world.policy,ports:{capacity:async()=>{throw Error("refused");},promote:async()=>{throw Error("never");},sleep:()=>Promise.resolve()}});
  expect(answer).toEqual({status:"failed",rounds:1,promotions:0});
 }finally{world.dispose();}
});

test("a group the worker committed serves the next start although the pointers of its entries moved on",async()=>{
 const{world,run}=harness([{shared:["x","x","x"]}]);
 try{
  expect((await run()).status).toBe("committed");
  world.install(door,"later","p");world.install("one","later","q");world.install("two","later","r");
  expect(partitionServesV1(world.root,door,kernels,world.policy)).toBe(true);
 }finally{world.dispose();}
});
