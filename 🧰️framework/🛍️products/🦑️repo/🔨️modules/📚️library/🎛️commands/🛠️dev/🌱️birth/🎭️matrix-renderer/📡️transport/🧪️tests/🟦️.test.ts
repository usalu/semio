import {test,expect} from "bun:test";
import Ajv from "ajv";
import schema from "../🔣️.json";
import fixture from "./🔣️.json";
import {readRendererFrameV1} from "../🟦️.ts";
import {withProcessMatrixRendererSessionV1,exchangeRendererSessionV1} from "../🏠️parent.ts";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} from "@semio-tech/process/routing";
import {withOwnedCommandChannelV1} from "@semio-tech/process/execution";
import {fileURLToPath} from "node:url";

test("renderer control frames agree with the neutral schema and Ajv",()=>{
 const ajv=new Ajv({strict:true});
 for(const row of fixture.cases){const kind=row.kind as keyof typeof schema.definitions;expect(ajv.validate(schema.definitions[kind],row.frame)).toBe(row.valid);if(row.valid)expect(readRendererFrameV1(kind,JSON.stringify(row.frame))).toEqual(row.frame);else expect(()=>readRendererFrameV1(kind,JSON.stringify(row.frame))).toThrow();}
 const request=fixture.cases[1]!.frame;expect(()=>readRendererFrameV1("Request",JSON.stringify({...request,hubOrigin:"http://127.0.0.1:99999"}))).toThrow();
});

test("renderer transport refuses an unissued parent",async()=>{
 await expect(withProcessMatrixRendererSessionV1({} as never,{} as never,{} as never,"http://127.0.0.1:12345","c".repeat(32),async()=>{})).rejects.toThrow();
});

test("owned transport exchanges request and finish and joins on refusal, failure, cancellation and early exit",async()=>{
 const child=fileURLToPath(new URL("./👷️child.ts",import.meta.url)),expected={digest:"b".repeat(64),hubOrigin:"http://127.0.0.1:12345",secret:"c".repeat(32)};
 for(const mode of ["ok","wrong","exit","failure","cancel"]){
  let called=false,checked=false,pid=0;const abort=new AbortController(),failure=Error(mode);
  const run=()=>withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:renderer-transport",maximumElapsedMilliseconds:10000},{},Date.now()),async invocation=>{
   const control=createIssuedResourceControlV1(invocation,"test:renderer-transport",8000,abort.signal);
   return withOwnedCommandChannelV1(process.execPath,[child,mode],process.cwd(),{control,output:{maximumBytes:8192,maximumLines:32}},channel=>{pid=channel.pid!;return exchangeRendererSessionV1(channel,control,expected,()=>{checked=true;},async ready=>{called=true;expect(ready.sourceDigest).toBe(expected.digest);if(mode==="failure")throw failure;if(mode==="cancel"){abort.abort(failure);await new Promise(()=>{});}if(mode==="exit")await new Promise(resolve=>setTimeout(resolve,300));return "done";});});
  });
  if(mode==="ok"){expect((await run()).value).toBe("done");expect(checked).toBe(true);}else if(mode==="failure"||mode==="cancel")await expect(run()).rejects.toBe(failure);else await expect(run()).rejects.toThrow();
  expect(called).toBe(mode!=="wrong");expect(()=>process.kill(pid,0)).toThrow();
 }
},30000);
