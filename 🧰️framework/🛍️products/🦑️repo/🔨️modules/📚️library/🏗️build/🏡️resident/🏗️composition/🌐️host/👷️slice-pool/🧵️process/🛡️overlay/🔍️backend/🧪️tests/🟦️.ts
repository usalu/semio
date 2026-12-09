import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import{createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1}from"../../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{captureOverlayBackendBindingV1,loadBoundOverlayInvocationV1,loadToolkitBoundOverlayInvocationV1}from"../🟦️.ts";
import schema from"../🧬️schema/🔣️.json" with{type:"json"};
import fixture from"./🔣️.json" with{type:"json"};

test("issued overlay binds actual backend runtime and external roots before and after the invocation",async()=>{
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:overlay-backend",maximumElapsedMilliseconds:0},{},Date.now()),async original=>{
  const control=createIssuedResourceControlV1(original,"fixture:overlay-backend",0),root=process.cwd(),binding=await captureOverlayBackendBindingV1(root,fixture.backend,original,control),db=new Database(":memory:");
  try{
   expect(new Ajv({strict:true}).validate(schema,binding)).toBe(true);let invoked=false;await expect(loadToolkitBoundOverlayInvocationV1(root,fixture.arguments,binding,{} as never,{} as never,original,control,async()=>{invoked=true;throw Error("unreachable");})).rejects.toThrow();expect(invoked).toBe(false);expect(binding.externalInputs.length).toBeGreaterThan(0);
   db.exec("CREATE TABLE inputs(name TEXT PRIMARY KEY)");for(const name of binding.externalInputs)db.query("INSERT INTO inputs VALUES (?)").run(name);expect(db.query<{name:string},[]>("SELECT name FROM inputs ORDER BY name").all().map(row=>row.name)).toEqual([...binding.externalInputs]);
   let calls=0;const reader=async(_root:string,_original:unknown,_control:unknown,options:any)=>{calls++;const externalNodes=Object.fromEntries(binding.externalInputs.map(name=>["npm:"+name,{}])),externalInputs=Object.keys(externalNodes).sort();return{version:1 as const,projects:{},dependencies:[],externalNodes,admission:{selection:options.selection,registry:"fixture",closure:"fixture",externalInputs}};};
   const graph=await loadBoundOverlayInvocationV1(root,fixture.arguments,binding,original,control,reader);expect(calls).toBe(1);expect(graph.admission?.externalInputs).toHaveLength(binding.externalInputs.length);
   await expect(loadBoundOverlayInvocationV1(root,fixture.arguments,binding,original,control,async(_root,_original,_control,options)=>({version:1 as const,projects:{},dependencies:[],externalNodes:{},admission:{selection:options.selection,registry:"fixture",closure:"fixture",externalInputs:[]}}))).rejects.toThrow("Pinned build graph lacks external input");
   await expect(loadBoundOverlayInvocationV1(root,fixture.arguments,binding,original,control,async()=>({version:1 as const,projects:{},dependencies:[],admission:{selection:{kind:"all"},registry:"fixture",closure:"fixture"}}))).rejects.toThrow("original-selected-overlay-admission-required");
   for(const changed of [{...binding,runtime:{...binding.runtime,version:binding.runtime.version+"-changed"}},{...binding,implementation:"0".repeat(64)},{...binding,externalInputs:[...binding.externalInputs,"changed-external"]}])await expect(loadBoundOverlayInvocationV1(root,fixture.arguments,changed,original,control,reader)).rejects.toThrow();expect(calls).toBe(1);
  }finally{db.close();}
 });
});
