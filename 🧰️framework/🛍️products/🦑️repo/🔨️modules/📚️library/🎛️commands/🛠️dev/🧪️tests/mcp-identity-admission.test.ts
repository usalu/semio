import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {admittedMcpIdentityV1} from "../mcp-identity-timeout.ts";
import {withMcpBuildCapacityV1,type McpBuildGateV1} from "../../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/🟦️.ts";
import cases from "./mcp-identity-admission.json" with {type:"json"};

test("identity budget begins at capacity admission",async()=>{
 using db=new Database(":memory:");
 const reference=db.query("SELECT CASE WHEN ?1 THEN 'cancelled' WHEN ?2 >= ?3 THEN 'timeout' ELSE 'identity' END AS result, CASE WHEN ?1 THEN 0 ELSE 1 END AS starts");
 for(const row of cases){
  const controller=new AbortController();let starts=0;
  const gate:McpBuildGateV1=async(options,body)=>{
   await new Promise<void>((resolve,reject)=>{const timer=setTimeout(resolve,row.wait);options.control.signal.addEventListener("abort",()=>{clearTimeout(timer);reject(options.control.signal.reason);},{once:true});});
   options.control.signal.throwIfAborted();
   return body({id:"test",jobs:1,cpu:1,reservedMegabytes:1,plan:{} as never,inherited:false,adopted:false,bypassed:false,environment:{}});
  };
  const work=admittedMcpIdentityV1(controller.signal,row.budget,body=>withMcpBuildCapacityV1("identity",controller.signal,()=>{},body,{gate,environment:{}}),async signal=>{
   starts++;
   await new Promise<void>((resolve,reject)=>{const timer=setTimeout(resolve,row.compute);signal.addEventListener("abort",()=>{clearTimeout(timer);reject(signal.reason);},{once:true});});
   return "identity";
  });
  if(row.cancel)setTimeout(()=>controller.abort(Error("cancelled")),5);
  const result=await work.then(value=>value??"timeout",()=>"cancelled");
  const observed={result,starts};
  expect(observed,row.name).toEqual({result:row.result,starts:row.starts});
  expect(observed,row.name).toEqual(reference.get(Number(row.cancel),row.compute,row.budget));
 }
});
