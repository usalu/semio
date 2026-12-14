import {test,expect} from "bun:test";
import {AsyncLocalStorage} from "node:async_hooks";
import {Database} from "bun:sqlite";
import fixture from "./scheduler.json" with {type:"json"};
import {withRepositorySchedulerPinV1} from "../scheduler.ts";

test("scheduler pin proves the selected cut and retains product custody through cleanup",async()=>{
 const context=new AsyncLocalStorage<string>(),db=new Database(":memory:");
 try{for(const row of fixture.cases){
  const events:string[]=[],invocation={},control={},refined={};
  const ports={
   selection:()=>({manifest:"/workspace/scheduler/Cargo.toml",args:[]}),
   digest:(manifest:string)=>{events.push("digest");expect(manifest).toBe("/cut/scheduler/Cargo.toml");return "cut-digest";},
   task:async(body:any)=>{events.push("task");return context.run("product",body);},
   pin:async(input:any,body:any)=>{events.push("pin");expect(input).toEqual({workspace:"/workspace",invocation,phaseControl:control,source:"/compiler/scheduler"});expect(context.getStore()).toBe("product");try{return await body("/products/pinned",refined);}finally{events.push("unpin");}},
   proof:(path:string,digest:string)=>{events.push("proof");expect([path,digest,context.getStore()]).toEqual(["/products/pinned","cut-digest","compiler"]);return row.kind!=="changed";}
  };
  const run=()=>context.run("compiler",()=>withRepositorySchedulerPinV1({workspace:"/workspace",sourceRoot:"/cut",invocation:invocation as never,control:control as never,source:"/compiler/scheduler"},async(path,phase)=>{events.push("body");expect([path,phase,context.getStore()]).toEqual(["/products/pinned",refined,"compiler"]);if(row.kind==="cancel")throw Error("cancelled");return "ok";},ports as never));
  if(row.kind==="complete")expect(await run()).toBe("ok");else await expect(run()).rejects.toThrow(row.kind==="changed"?"Pinned scheduler source proof changed":"cancelled");
  expect(events).toEqual(row.events);
  expect(db.query("select json_extract(?1,'$[0]')='digest' and json_extract(?1,'$[#-1]')='unpin'").values(JSON.stringify(events))[0]![0]).toBe(1);
 }}finally{db.close();}
});
