import{expect,test}from"bun:test";
import{createNxAuthorizerReadSessionV1}from"../../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🔒️read-session/🟦️.ts";
import{refreshSealedGroupV1,entrySessionV1,type GroupRefreshPortsV1}from"../🟦️.ts";
import{groupWorldV1}from"../../../🧪️tests/🧫️fixtures/🧲️group-world.ts";

const segmented=Object.assign(()=>Promise.resolve(),{mode:()=>"segmented" as const}),entire=Object.assign(()=>Promise.resolve(),{mode:()=>"full" as const});

test("an entry of a full publication shares the read generation of its round and a segmented one gets its own, released when the entry is done",()=>{
 const shared=createNxAuthorizerReadSessionV1();shared.files.set("kept",{} as never);
 for(const due of[entire,()=>Promise.resolve(),undefined]){const entry=entrySessionV1(shared,due);expect(entry.session).toBe(shared);entry.release();expect(shared.files.size).toBe(1);}
 const first=entrySessionV1(shared,segmented),second=entrySessionV1(shared,segmented);
 expect(first.session).not.toBe(shared);expect(first.session).not.toBe(second.session);
 first.session.files.set("read",{} as never);first.release();
 expect(first.session.files.size).toBe(0);expect(shared.files.size).toBe(1);
});

test("a group promotion that runs segmented captures every entry with its own generation, a full one with one generation for the whole round",async()=>{
 for(const[due,generations]of[[entire,1],[segmented,3]]as const){
  const world=groupWorldV1({settleMilliseconds:0}),seen:unknown[]=[],released:number[]=[];
  try{
   const ports:Partial<GroupRefreshPortsV1>={
    capacity:async(environment,signal,work)=>work({...environment,SEMIO_HOST_CAPACITY_GRANT:"fixture"},signal,due),
    promote:async(_root,path,_environment,_signal,generation)=>{seen.push(generation);released.push(generation.files.size);generation.files.set(path,{} as never);return{status:"promoted",pointer:world.install(path,"round0","shared")};},
    parallel:()=>1,sleep:()=>Promise.resolve(),
   };
   const answer=await refreshSealedGroupV1({root:world.root,door:"door",kernels:["one","two"],environment:{},signal:new AbortController().signal,policy:world.policy,ports});
   expect(answer.status).toBe("committed");
   expect(new Set(seen).size).toBe(generations);
   expect(released).toEqual(due===segmented?[0,0,0]:[0,1,2]);
  }finally{world.dispose();}
 }
});
