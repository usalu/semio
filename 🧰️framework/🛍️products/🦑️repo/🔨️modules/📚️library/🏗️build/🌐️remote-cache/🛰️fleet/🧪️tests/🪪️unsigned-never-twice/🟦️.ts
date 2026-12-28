/** 🪪️ Contract: a client without a workspace root finds its checkout or keeps its request; an unsigned request reaches a cache that demands signatures at most once per process. */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {ensureFleetIdentityV1} from "../../🪪️identity/🟦️.ts";
import {fleetCacheLocalPathV1,remoteCacheFetchV1} from "../../🟦️.ts";
import {startRemoteCacheServerV1} from "../../../🖥️server/🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const scratch:string[]=[],servers:{stop(force?:boolean):unknown}[]=[],python=testPythonV1();
afterAll(()=>{for(const server of servers)server.stop(true);for(const path of scratch)rmSync(path,{recursive:true,force:true});});

async function checkout(endpoint:string):Promise<string>{
 const root=mkdtempSync(join(tmpdir(),"fleet-late-"));scratch.push(root);mkdirSync(join(root,".cache","f"),{recursive:true});
 writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({originId:"m1",groupId:"g1"}));
 await ensureFleetIdentityV1({root,originId:"m1",group:"g1"});
 const port=Number(new URL(endpoint).port),now=Date.now();
 writeFileSync(fleetCacheLocalPathV1(root),JSON.stringify({version:1,fetchedAtMs:now,checkedAtMs:now,selectedEndpoint:endpoint,candidates:[endpoint],selectedExecution:null,facts:{version:1,group:"g1",generation:1,publishedAtMs:now,publisher:{origin:"g1-server",directory:root,port},cache:{instance:"main",access:"read-write",protocols:["bazel-http","nx-self-hosted"],protocolVersion:1,transport:"trusted-lan"},auth:{scheme:"semio-fleet-v1",roles:["cache-read","cache-write","submit","worker","admin"]}}}));
 return root;
}

for(const row of vectors.cases)test(row.name,async()=>{
 const arrived={unsigned:0,signed:0};
 const server=Bun.serve({port:0,hostname:"127.0.0.1",fetch:request=>{const header=request.headers.get("authorization");if(header?.startsWith("Semio-Fleet ")){arrived.signed++;return new Response(null,{status:200});}arrived.unsigned++;return new Response(null,{status:401,headers:{"www-authenticate":"Semio-Fleet"}});}});servers.push(server);
 const endpoint=`http://127.0.0.1:${server.port}`,empty=mkdtempSync(join(tmpdir(),"fleet-none-"));scratch.push(empty);
 const call=remoteCacheFetchV1(row.signed?{SEMIO_REMOTE_CACHE_SIGNED:"1"}:{},{checkoutStarts:[row.checkout?await checkout(endpoint):empty],retryRefused:false});
 let unsent=0;
 for(let index=0;index<vectors.requests;index++){const response=await call(`${endpoint}/main/cas/${"a".repeat(64)}`,{method:"HEAD"});if(response.headers.get("x-semio-refusal")==="unsigned")unsent++;}
 expect({unsignedArrivals:arrived.unsigned,signedArrivals:arrived.signed,unsent}).toEqual(row.expected);
});

test.skipIf(!python)("an independent Python model counts the same",()=>{
 const answer=Bun.spawnSync([python!,"-I",join(import.meta.dir,"🐍️.py")],{stdin:new TextEncoder().encode(JSON.stringify(vectors)),stdout:"pipe",stderr:"pipe"});
 expect(new TextDecoder().decode(answer.stderr)).toBe("");
 expect(JSON.parse(new TextDecoder().decode(answer.stdout)).results).toEqual(vectors.cases.map(row=>row.expected));
});

test("the server says in its log who was refused with 401, for which path shape and with what kind of credential",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"fleet-401-"));scratch.push(directory);const lines:string[]=[];
 const server=await startRemoteCacheServerV1({directory,host:"127.0.0.1",port:0,maximumBytes:1<<30,maximumEntryBytes:1<<20,maximumAgeDays:1,defaultInstance:"main",tokens:{read:"r"},report:line=>lines.push(line)});
 try{
  expect((await fetch(`${server.url}/main/cas/${"b".repeat(64)}`)).status).toBe(401);
  const line=lines.find(row=>row.includes("with 401"));
  expect(line).toContain("GET /main/cas/* (no authorization header)");expect(line).toContain("127.0.0.1");expect(line).toContain("mit 401 abgelehnt");
 }finally{await server.stop();}
});
