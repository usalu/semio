import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {closeSync,constants,mkdtempSync,openSync,readSync,rmSync,writeSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {offloadCommandV1} from "../../🟦️.ts";
import {GRPC_CODES_V1,GrpcErrorV1,startGrpcServerV1} from "../../../📡️wire/🚪️grpc/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";

test.skipIf(process.platform==="win32")("a delayed remote refusal retains the Cargo token for local fallback",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"token-retention-")),fifo=join(root,"fifo");
 const entered=Promise.withResolvers<void>(),finish=Promise.withResolvers<void>();
 const server=await startGrpcServerV1({host:"127.0.0.1",port:0,handlers:{"build.bazel.remote.execution.v2.Execution/Execute":async function*(){entered.resolve();await finish.promise;throw new GrpcErrorV1(GRPC_CODES_V1.RESOURCE_EXHAUSTED,"no worker");}}});
 try{
  expect(spawnSync("mkfifo",[fifo]).status).toBe(0);
  const fd=openSync(fifo,constants.O_RDWR|constants.O_NONBLOCK);
  try{
   const content={missing:async()=>[],release:async()=>{}} as unknown as RemoteExecutionContentV1;
   const run=offloadCommandV1({tool:{name:"wasm-opt",digest:"a".repeat(64)},arguments:[],inputs:new Map(),outputs:new Map(),root,environment:{MAKEFLAGS:`--jobserver-auth=fifo:${fifo}`},label:"test",key:null,ports:{content,endpoint:server.url,token:"test",instance:"main"}});
   await Promise.race([entered.promise,Bun.sleep(2000).then(()=>{throw Error("remote execution was not reached");})]);
   expect(()=>readSync(fd,Buffer.alloc(1),0,1,null)).toThrow();
   finish.resolve();
   expect(await run).toMatchObject({kind:"local"});
   expect(()=>readSync(fd,Buffer.alloc(1),0,1,null)).toThrow();
   writeSync(fd,"+");
   expect(readSync(fd,Buffer.alloc(8),0,8,null)).toBe(1);
  }finally{closeSync(fd);}
 }finally{finish.resolve();await server.stop();rmSync(root,{recursive:true,force:true});}
});
