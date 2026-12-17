import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{join,resolve}from"node:path";
import{loadProductFunctionsV1}from"../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import{rootDevPlaygroundRequestV1}from"../../../🌱️birth/📨️playground-request/🟦️.ts";
import fixture from"./retained-bootstrap.json"with{type:"json"};

test("explicit retained source is held across dependency bootstrap for every invocation birth",async()=>{
 using database=new Database(":memory:");const digest="a".repeat(64),live=resolve("/fixture"),source=join("/state/c",digest.slice(0,12)),signal=new AbortController().signal;let holders=0,available=true,actual=digest,visits=0;
 const {withRootEarlyPlaygroundV1}=await loadProductFunctionsV1(new URL("../../🚪️entry/📌️early.ts",import.meta.url),["withRootEarlyPlaygroundV1"],{rootDevPlaygroundRequestV1,readNativeCallerAuthorityV1:()=>({repositoryRoot:live}),resolve,join,checkoutSnapshotIdV1:(value:string)=>value.slice(0,12),checkoutSnapshotBaseV1:()=>"/state/c",withExistingCheckoutSnapshotV1:async(workspace:string,path:string,stop:AbortSignal,body:(value:{digest:string})=>Promise<void>)=>{expect([workspace,path,stop]).toEqual([live,source,signal]);visits++;if(!available)throw Error("missing snapshot");holders++;try{return await body({digest:actual});}finally{holders--; }},refuseDevV1:()=>Error("digest mismatch")});
 const oracle=database.query("select case when ?1>0 then 0 else 1 end removable");
 for(const row of fixture.cases){
  const argv=["dev","playground","s","react","prototype","--source-cut=xlsx@"+digest],invocation={capabilities:{},control:{signal}},seen:string[]=[];
  const {runWorkspaceScriptMain}=await loadProductFunctionsV1(new URL("../../../../../🚨️policy/🧭️entrypoints/🟦️.ts",import.meta.url),["runWorkspaceScriptMain"],{process:{env:row.received?{ENVELOPE:"1"}:{}},SCRIPT_PROCESS_INVOCATION_ENV:"ENVELOPE",withScriptInvocationCapacityV1:async(_inv:unknown,_environment:unknown,run:()=>Promise<void>)=>run(),runScriptMain:async()=>{seen.push("dependencies");expect(holders).toBe(1);expect((oracle.get(holders)as{removable:number}).removable).toBe(0);seen.push("dispatch");},receiveScriptProcessInvocation:async(_env:unknown,run:(value:unknown)=>Promise<void>)=>run(invocation),readScriptPolicy:(value:unknown)=>value,workspaceCallerV1:()=>({}),createScriptProcessEnvelope:()=>({}),withScriptProcessEnvelope:async(_envelope:unknown,run:(value:unknown)=>Promise<void>)=>run(invocation),retryOnConcurrentEditV1:async(_kind:unknown,run:()=>Promise<void>)=>run()});
  await runWorkspaceScriptMain({repoRoot:live},{argv,retryFreshBuild:row.retry,withReceivedInvocation:(original:typeof invocation,dispatch:()=>Promise<void>)=>withRootEarlyPlaygroundV1(live,argv,original,dispatch)});expect(seen,row.id).toEqual(["dependencies","dispatch"]);expect(holders).toBe(0);
 }
 const invocation={capabilities:{},control:{signal}},argv=["dev","playground","s","react","prototype","--source-cut=xlsx@"+digest];let called=false;actual="b".repeat(64);await expect(withRootEarlyPlaygroundV1(live,argv,invocation,async()=>{called=true;})).rejects.toThrow("digest mismatch");expect(called).toBe(false);expect(holders).toBe(0);
 actual=digest;await expect(withRootEarlyPlaygroundV1(live,argv,invocation,async()=>{throw Error("bootstrap failed");})).rejects.toThrow("bootstrap failed");expect(holders).toBe(0);
 available=false;await expect(withRootEarlyPlaygroundV1(live,argv,invocation,async()=>{called=true;})).rejects.toThrow("missing snapshot");expect(called).toBe(false);const before=visits,ordinary=["dev","playground","s","react","prototype","--source-cut=xlsx"];await withRootEarlyPlaygroundV1(live,ordinary,invocation,async()=>{called=true;});expect(called).toBe(true);expect(visits).toBe(before);
});
