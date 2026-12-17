import {expect,test} from "bun:test";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {offloadRustcUnitV1} from "../../🟦️.ts";
import {offloadTextV1} from "../../📐️policy/🟦️.ts";
import {createTestCheckoutV1,testRustEnvironmentV1} from "../🧰️workspace/🟦️.ts";
import cases from "./🔣️.json";

/** 🔐️ Contract: a content store that answers 401 or 403 to a write ends the offload of the unit as `no-credential` after one upload round, is remembered for `limits.writeDeniedMemoMilliseconds`, and never keeps a unit that waits for a larger machine in an upload loop.
 * @see ../../🈵️store-refusal/🟦️.ts */
const serve=(status:number)=>{const log={puts:0,probes:0};const server=Bun.serve({port:0,hostname:"127.0.0.1",fetch(request){const path=new URL(request.url).pathname;if(path==="/healthz"){log.probes++;return new Response("{\"status\":\"ok\"}");}if(request.method==="PUT"){log.puts++;return new Response("Unauthorized",{status});}return new Response("no",{status:404});}});return{server,log};};
const unit=(label:string)=>{const checkout=createTestCheckoutV1(label);checkout.compile("a","pub fn a()->u32{1}\n");checkout.compile("b","pub fn b()->u32{a::a()+1}\n",["a"]);checkout.crate("c","pub fn c()->u32{b::b()+1}\n");return checkout;};

for(const row of cases.cases)test(row.name+": the offload ends at once, is remembered, and a unit beyond the host does not loop",async()=>{
 const {server,log}=serve(row.status);
 try{
  const raw=await fetch(`http://127.0.0.1:${server.port}/main/cas/${"a".repeat(64)}`,{method:"PUT",body:"x"});
  expect(raw.status,"independent oracle: the store itself refuses the write").toBe(row.status);log.puts=0;
  const checkout=unit("denied"),root=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"offload-denied-")));
  const environment={...checkout.environment("c"),...testRustEnvironmentV1(),SEMIO_REMOTE_EXECUTION_ENDPOINT:"grpc://127.0.0.1:1",SEMIO_REMOTE_CACHE_ENDPOINT:`http://127.0.0.1:${server.port}`,SEMIO_REMOTE_CACHE_INSTANCE:"main"};
  const run=(key:string,extra:object={})=>offloadRustcUnitV1({args:checkout.arguments("c",["b"]),environment,cwd:checkout.root,root,crate:"c",key,compiler:["rustc"],...extra});
  const started=Date.now(),first=await run("1".repeat(64));
  expect(first).toMatchObject({kind:"local",reason:cases.expected.reason});expect(String((first as {detail:string}).detail)).toContain(String(row.status));
  expect(log.puts,"the first attempt did try to write").toBeGreaterThan(0);
  const after=log.puts,second=await run("2".repeat(64));
  expect(second).toMatchObject({kind:"local",reason:cases.expected.reason});expect(log.puts-after).toBe(cases.expected.uploadsOfLaterAttempts);
  const lines:string[]=[],third=await run("3".repeat(64),{beyondHost:{report:(text:string)=>lines.push(text)}});
  expect(third).toMatchObject({kind:"local",reason:cases.expected.beyondHostReason});expect(log.puts-after).toBe(cases.expected.uploadsOfLaterAttempts);
  expect(Date.now()-started).toBeLessThan(cases.expected.maximumMilliseconds);
  const last=lines.at(-1)!.split("\n");expect(last.length).toBe(2);expect(last[0]).toContain("compiles here alone");expect(last[1]).toContain("allein");
  expect(offloadTextV1("en","reason.no-credential")).toContain("write");expect(offloadTextV1("de","reason.no-credential")).toContain("Schreibrecht");
  rmSync(root,{recursive:true,force:true});
 }finally{server.stop(true);}
});
