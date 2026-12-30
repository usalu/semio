import {expect,test} from "bun:test";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {offloadRustcUnitV1} from "../../🟦️.ts";
import {startGrpcServerV1} from "../../../📡️wire/🚪️grpc/🟦️.ts";
import {encodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import {createTestCheckoutV1,testRustEnvironmentV1} from "../🧰️workspace/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

/** 🈵️ Contract: a worker that could not hand in its outputs because the store is full ends the offload as `infrastructure` with the words of the store, and the machine offers no unit again for `limits.storeFullMemoMilliseconds`.
 * @see ../../🈵️store-refusal/🟦️.ts */
test("a unit whose outputs found the store full compiles here, and the next one is not offered",async()=>{
 let puts=0,offers=0;
 const store=Bun.serve({port:0,hostname:"127.0.0.1",async fetch(request){if(new URL(request.url).pathname==="/healthz")return new Response("{\"status\":\"ok\"}");if(request.method==="POST")return Response.json({version:1,missing:(await request.json() as {hashes:string[]}).hashes});if(request.method==="PUT"){puts++;return new Response(null,{status:200});}return new Response("no",{status:404});}});
 const any=(type:string,value:Uint8Array)=>({type_url:`type.googleapis.com/${type}`,value});
 const scheduler=await startGrpcServerV1({host:"127.0.0.1",port:0,handlers:{"build.bazel.remote.execution.v2.Execution/Execute":async function*(input:{action_digest:unknown}){
  offers++;
  const row=(stage:string,done:boolean)=>({name:"operations/one",metadata:any(REAPI_V1.executeMetadata,encodeProtobufV1(REAPI_V1.executeMetadata,{stage,action_digest:input.action_digest})),done});
  yield row("EXECUTING",false);
  yield {...row("COMPLETED",true),response:any(REAPI_V1.executeResponse,encodeProtobufV1(REAPI_V1.executeResponse,{status:fixture.status}))};
 }}});
 const root=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"offload-full-")));
 try{
  const checkout=createTestCheckoutV1("full");checkout.crate("c","pub fn c()->u32{1}\n");
  const environment={...checkout.environment("c"),...testRustEnvironmentV1(),SEMIO_REMOTE_EXECUTION_ENDPOINT:`grpc://127.0.0.1:${scheduler.port}`,SEMIO_REMOTE_CACHE_ENDPOINT:`http://127.0.0.1:${store.port}`,SEMIO_REMOTE_CACHE_INSTANCE:"main"};
  const run=(key:string)=>offloadRustcUnitV1({args:checkout.arguments("c",[]),environment,cwd:checkout.root,root,crate:"c",key,compiler:["rustc"]});
  const first=await run("1".repeat(64));
  expect(first).toMatchObject({kind:"local",reason:fixture.expected.reason});expect((first as {detail:string}).detail).toContain("answered 507");
  expect(offers).toBe(fixture.expected.offers);expect(puts,"the inputs were uploaded").toBeGreaterThan(0);
  const after=puts,second=await run("2".repeat(64));
  expect(second).toMatchObject({kind:"local",reason:fixture.expected.reason});expect((second as {detail:string}).detail).toContain("memo");
  expect(offers).toBe(fixture.expected.offers);expect(puts-after).toBe(fixture.expected.uploadsOfLaterAttempts);
 }finally{rmSync(root,{recursive:true,force:true});await scheduler.stop();store.stop(true);}
});
