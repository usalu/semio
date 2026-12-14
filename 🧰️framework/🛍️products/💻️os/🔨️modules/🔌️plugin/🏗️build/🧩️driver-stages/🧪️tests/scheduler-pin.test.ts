import {test,expect} from "bun:test";
import {AsyncLocalStorage} from "node:async_hooks";
import {Database} from "bun:sqlite";
import fixture from "./scheduler-pin.json" with {type:"json"};
import {withComponentSchedulerPinV1} from "../scheduler-pin.ts";

test("the scheduler pin retains exact source and restores the compiler lease task",async()=>{
 const context=new AsyncLocalStorage<string>(),db=new Database(":memory:");
 try{for(const row of fixture.cases){
  const events:string[]=[],invocation={},control={},refined={},store={},workspace="/workspace",sourceRoot="/cut";
  const ports={prepare:async(i:any,c:any,w:any,s:any,r:any)=>{events.push("prepare");expect([i,c,w,s,r,context.getStore()]).toEqual([invocation,control,workspace,store,sourceRoot,"compiler"]);return "/compiler/scheduler";},pin:async(input:any,body:any)=>{events.push("pin");expect(input).toEqual({workspace,sourceRoot,invocation,control,source:"/compiler/scheduler"});expect(context.getStore()).toBe("compiler");try{return await body("/products/pinned",refined);}finally{events.push("unpin");}}};
  const run=()=>context.run("compiler",()=>withComponentSchedulerPinV1({workspace,sourceRoot,invocation:invocation as never,control:control as never,store:store as never},async(scheduler,phase)=>{events.push("body");expect([scheduler,phase,context.getStore()]).toEqual(["/products/pinned",refined,"compiler"]);if(row.cancelled)throw Error("cancelled");return "done";},ports as never));
  if(row.cancelled)await expect(run()).rejects.toThrow("cancelled");else expect(await run()).toBe("done");
  expect(events).toEqual(row.events);
  expect(db.query("select json_extract(?1,'$[0]')='prepare' and json_extract(?1,'$[3]')='unpin'").values(JSON.stringify(events))[0]![0]).toBe(1);
 }}finally{db.close();}
});
