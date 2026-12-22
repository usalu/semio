import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdir,mkdtemp,rm} from "node:fs/promises";
import {realpathSync,readdirSync} from "node:fs";
import {join,dirname,resolve,relative,isAbsolute,sep} from "node:path";
import {tmpdir} from "node:os";

test("provider pins and failed detached reads settle inside the capture",async()=>{
 const text=await Bun.file(new URL("../🟦️.ts",import.meta.url)).text(),start=text.indexOf("export function withJavascriptDependencyCaptureBindingsV1"),end=text.indexOf("/** ☑️",start);expect(start).toBeGreaterThanOrEqual(0);expect(end).toBeGreaterThan(start);
 const names="requireIssuedResourceControlInvocationV1,resolve,withResourceLeases,repositoryLeaseDirectoryV1,withRepositoryCacheStoreV1,javascriptDependencyReadContextV1,installSchema,checkResourceLeaseControl,withCurrentBunWorkspaceOwnershipV1,readJavascriptDependencyProbeEndpointsV1,join,dirname,relative,sep,isAbsolute,readJavascriptDependencyBindingReceiptReadV1,readJavascriptDependencySelectedReadyOwnerV1,readJavascriptDependencySourceOwnerReadyV1,resolveDependencyBindingsV1,observeJavascriptDependencyBindingsReadV1,realpathSync,readdirSync,checkJavascriptDependencyReadContextV1,acquireConcurrentPinsV1,concurrentStoreIdentityV1,requireJavascriptDependencyInstalledPathsReadV1,concurrentEditV1",source="const {"+names+"}=globalThis.__dependencyPinPorts;"+text.slice(start,end),code=new Bun.Transpiler({loader:"ts"}).transformSync(source),base=await mkdtemp(join(tmpdir(),"dependency-pin-")),store=join(base,"s"),prefix="b".repeat(20),live=join(base,"live"),db=new Database(":memory:");
 await mkdir(join(store,"j",prefix,"node_modules"),{recursive:true});await mkdir(live);db.run("create table events(n integer primary key autoincrement,name text)");const event=(name:string)=>db.run("insert into events(name) values(?)",[name]),control={signal:new AbortController().signal,yieldContinuation:async()=>{}},context={root:store,recheck:async()=>{}};let frame=true,pins=0,fail=false;
 (globalThis as any).__dependencyPinPorts={
  requireIssuedResourceControlInvocationV1:()=>{},resolve,withResourceLeases:async(_o:unknown,run:()=>Promise<unknown>)=>{event("gate-enter");try{return await run();}finally{frame=false;event("gate-exit");}},repositoryLeaseDirectoryV1:()=>base,
  withRepositoryCacheStoreV1:async(_w:unknown,_id:unknown,_i:unknown,_c:unknown,run:(store:object,control:object)=>Promise<unknown>)=>run({root:store},control),javascriptDependencyReadContextV1:async()=>context,
  installSchema:{$defs:{InstalledPathProtocol:{const:{progressWorkUnits:1,maximumDirectoryEntries:100}},ManagerProtocol:{const:{generationDirectory:"j"}},ProducerStageProtocol:{const:{generationPrefixUnits:20}}}},
  checkResourceLeaseControl:()=>{},withCurrentBunWorkspaceOwnershipV1:async(_r:unknown,_s:unknown,_o:unknown,run:(custody:object)=>Promise<unknown>)=>run({scopes:[],recheck:async()=>{}}),readJavascriptDependencyProbeEndpointsV1:async()=>({rows:[]}),
  join,dirname,relative,sep,isAbsolute,readJavascriptDependencyBindingReceiptReadV1:async()=>{if(fail)throw Error("receipt refused");return {value:{generation:prefix+"0".repeat(44)}};},readJavascriptDependencySelectedReadyOwnerV1:(_w:unknown,_r:unknown,_o:unknown,value:unknown)=>value,
  readJavascriptDependencySourceOwnerReadyV1:()=>({value:{bindings:[]}}),resolveDependencyBindingsV1:(value:unknown)=>value,observeJavascriptDependencyBindingsReadV1:()=>"stable",realpathSync,readdirSync,checkJavascriptDependencyReadContextV1:()=>{if(!frame)throw Error("dead store");},
  acquireConcurrentPinsV1:async()=>{pins++;event("pin");return [{release:()=>{pins--;event("release");}}];},concurrentStoreIdentityV1:()=>"identity",requireJavascriptDependencyInstalledPathsReadV1:async()=>({entries:1,files:0,sha256:"x"}),concurrentEditV1:()=>Error("changed"),
 };
 try{
  const owner=await import("data:text/javascript;base64,"+Buffer.from(code).toString("base64"));let escaped:(()=>Promise<unknown>)|undefined;
  await owner.withJavascriptDependencyCaptureBindingsV1(live,{},control,async(_bindings:unknown,_control:unknown,_generations:unknown,providers:any)=>{const a=await providers.acquire(prefix),b=await providers.acquire(prefix);expect(a).toBe(b);expect(pins).toBe(1);await a.verify();escaped=a.verify;event("body");});
  expect(()=>escaped!()).toThrow();expect(pins).toBe(0);
  frame=true;fail=true;await expect(owner.withJavascriptDependencyCaptureBindingsV1(live,{},control,async(_bindings:unknown,_control:unknown,_generations:unknown,providers:any)=>{providers.acquire(prefix).catch(()=>{});await new Promise(accept=>setTimeout(accept,10));return "incorrect success";})).rejects.toThrow("receipt refused");expect(pins).toBe(0);
  const result=db.query("select group_concat(name,',') as value from events").get() as {value:string};expect(result.value).toBe("gate-enter,pin,body,release,gate-exit,gate-enter,pin,release,gate-exit");
 }finally{delete (globalThis as any).__dependencyPinPorts;db.close();await rm(base,{recursive:true,force:true});}
});
