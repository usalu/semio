/** 🈵️ Law: when the fleet content store refuses with 507 (or refuses to grow into its free-space reserve) the file runs here with the typed bilingual notice, and every later file of the window runs here without asking the remote store again. A loopback HTTP server refuses the content write. */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import type {offloadCheckoutTestV1} from "../../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts";
import {FLEET_STORE_FULL_NOTICE_V1,fleetStoreRefusalV1} from "../../../🌐️remote-execution/🚀️offload/🈵️store-refusal/🟦️.ts";
import {testFileTextV1} from "../../📖️texts/🟦️.ts";
import {createTestFileRemoteV1} from "../../🌐️remote/🟦️.ts";

const root=(()=>{for(const start of [dirname(fileURLToPath(import.meta.url)),process.cwd()]){let directory=start;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);if(existsSync(join(directory,"MODULE.bazel")))return directory;}throw Error("checkout root not found");})();
type Offload=typeof offloadCheckoutTestV1;
const memoRoot=mkdtempSync(join(tmpdir(),"semio-store-full-"));
afterAll(()=>{rmSync(memoRoot,{recursive:true,force:true});});
const input=(language:"en"|"de"="en")=>({language,notice:()=>{}});

test("the refusal texts of the fleet store are recognised and nothing else is",()=>{
 expect(fleetStoreRefusalV1("Content store answered 507 for cas/ab: Insufficient storage")).toBe(true);
 expect(fleetStoreRefusalV1("The cache store would grow into its free-space reserve (74 GiB free)")).toBe(true);
 expect(fleetStoreRefusalV1("Content store answered 404 for cas/ab")).toBe(false);
 expect(fleetStoreRefusalV1("no response")).toBe(false);
});

test("a 507 runs the file here with the typed reason, and later files of the window do not ask the remote store again",async()=>{
 const calls:string[]=[];
 const cache=Bun.serve({port:0,hostname:"127.0.0.1",fetch:request=>{
  if(request.method!=="PUT")return new Response(null,{status:200});
  calls.push(request.method);
  return new Response(null,{status:507});
 }});
 try{
  const {openOffloadSessionV1}=await import("../../../🌐️remote-execution/🚀️offload/🟦️.ts");
  const environment={SEMIO_WORKSPACE_ROOT:memoRoot,SEMIO_REMOTE_EXECUTION_ENDPOINT:"grpc://127.0.0.1:1",SEMIO_REMOTE_CACHE_ENDPOINT:cache.url.origin,SEMIO_REMOTE_CACHE_INSTANCE:"main"};
  const offload:Offload=async request=>{
   const session=await openOffloadSessionV1({root:memoRoot,environment:request.environment});
   if("decline" in session)return{kind:"local",reason:session.decline,detail:session.detail,submitted:false};
   try{
    await session.content.write("main",{hash:"ca978112ca1bbdcafac231b39a23dc4da786eff8147c4e72b9807785afee48bb",size:1},new Uint8Array([97]));
   }catch(error){return{kind:"local",reason:"infrastructure",detail:String(error),submitted:false};}
   throw Error("expected HTTP 507");
  };
  const remote=(await createTestFileRemoteV1(root,environment,{memoRoot,host:async()=>"wait",idle:async()=>3,offload}))!;
  for(const file of ["a.ts","b.ts","c.ts","d.ts"])expect(await remote(file,1000,input())).toEqual({kind:"local",reason:"fleet-store-full",detail:"",attempted:true});
  expect(calls).toEqual(["PUT"]);
 }finally{cache.stop(true);}
});

test("the notice is typed and bilingual",()=>{
 expect(FLEET_STORE_FULL_NOTICE_V1).toEqual({en:"fleet store full; running locally",de:"Flottenspeicher voll; Lauf lokal"});
 expect(testFileTextV1("en","run.fleet-store-full",{file:"a.ts"})).toBe("[test-file] a.ts: fleet store full; running locally");
 expect(testFileTextV1("de","run.fleet-store-full",{file:"a.ts"})).toBe("[test-file] a.ts: Flottenspeicher voll; Lauf lokal");
});
