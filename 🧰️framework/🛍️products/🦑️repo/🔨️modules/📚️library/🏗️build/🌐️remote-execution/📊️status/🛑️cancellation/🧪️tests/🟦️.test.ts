import {expect, test} from "bun:test";
import Ajv from "ajv";
import {isIP} from "node:net";
import {parseRemoteExecutionArgumentsV1,remoteExecutionTextV1} from "../../../⌨️command/🟦️.ts";
import contract from "../🧬️schema/🔣️.json" with {type:"json"};
import {requestRemoteCancellationV1} from "../📡️request/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("the retained parser agrees with the neutral cancellation vectors",()=>{
 for(const item of fixture.cases){
  if("error" in item){
   expect(()=>parseRemoteExecutionArgumentsV1(["cancel",...item.argv])).toThrow();
   continue;
  }
  const plan=parseRemoteExecutionArgumentsV1(["cancel",...item.argv]);
  expect(plan.values.target).toBe(item.target);
  expect(plan.values["--join"]).toBe(item.join);
  expect(plan.values["--language"]).toBe(("language" in item?item.language:undefined) as never);
 }
 expect(remoteExecutionTextV1("en","error.target")).not.toBe(remoteExecutionTextV1("de","error.target"));
});

test("only literal numeric loopback endpoints have local wire authority",()=>{
 const accepts=(value:string)=>{
  const url=new URL(value),host=url.hostname.replace(/^\[|\]$/gu,"");
  return url.protocol==="http:"&&url.pathname==="/"&&url.username===""&&url.password===""&&url.search===""&&url.hash===""
   &&Number(url.port)>0&&isIP(host)>0&&["127.0.0.1","::1"].includes(host);
 };
 for(const value of fixture.eligible)expect(accepts(value)).toBe(true);
 for(const value of fixture.retained)expect(accepts(value)).toBe(false);
});

test("an independent schema engine classifies the neutral cancellation frame envelope",()=>{
 const check=new Ajv({strict:true}).compile(contract.definitions.Frame);
 for(const row of fixture.bridge)expect(check(row.input),row.id).toBe(!["unsupported-frame","unexpected-frame-field"].includes(row.id));
});

test("shared cancellation custody issues only one exact POST with the selected credential",async()=>{
 const requests:[string,string,string|null][]=[];
 const server=Bun.serve({hostname:"127.0.0.1",port:0,fetch(request){
  const path=new URL(request.url).pathname,authorization=request.headers.get("authorization");
  requests.push([request.method,path,authorization]);
  if(authorization!=="Bearer owner-fixture")return new Response("",{status:403});
  return Response.json({cancelled:[]});
 }});
 try{
  const locale=process.cwd(),join=server.url.toString(),signal=AbortSignal.timeout(5000);
  expect(await requestRemoteCancellationV1(locale,{SEMIO_REMOTE_EXECUTION_WORKER_TOKEN:"owner-fixture"},"bad/path",join,signal)).toEqual({version:1,kind:"invalid"});
  expect(requests).toEqual([]);
  expect(await requestRemoteCancellationV1(locale,{SEMIO_REMOTE_EXECUTION_WORKER_TOKEN:"owner-fixture"},"12345678",join,signal)).toEqual({version:1,kind:"reply",status:200,body:{cancelled:[]}});
  expect(await requestRemoteCancellationV1(locale,{SEMIO_REMOTE_EXECUTION_WORKER_TOKEN:"read-fixture"},"12345678",join,signal)).toEqual({version:1,kind:"reply",status:403,body:null});
  expect(requests).toEqual([["POST","/v1/operations/12345678/cancel","Bearer owner-fixture"],["POST","/v1/operations/12345678/cancel","Bearer read-fixture"]]);
 }finally{server.stop(true);}
});
