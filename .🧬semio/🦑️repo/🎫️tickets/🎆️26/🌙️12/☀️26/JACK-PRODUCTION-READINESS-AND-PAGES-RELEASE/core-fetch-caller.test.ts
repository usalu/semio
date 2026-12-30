import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {createServer} from "node:http";
import {resolve} from "node:path";
import {test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./core-fetch-caller.json" with {type:"json"};

const owner="🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🗜️payload/🚚️fetch/🟦️.ts";
const original=resolve(import.meta.dirname,"🗑️generated","r","tree",owner);
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
assert.equal(hash(await readFile(original)),"485f0913088fec96505ad2180ab1d7dd5a46d94edc545bc49a1b00f2daaae70f");
const modulePath=process.env.JACK_CORE_FETCH_CANDIDATE===undefined?original:resolve(import.meta.dirname,"🗑️generated","core-fetch-post-r","fetch.ts");
if(modulePath!==original)assert.equal(hash(await readFile(modulePath)),"203fb51fdcaaae4193de18d37966eae20179ecaeadad9007995b95cf4427eb8b");
const {fetchPublishedCoreResponseV1}=await import(modulePath) as {fetchPublishedCoreResponseV1:(url:string,signal?:AbortSignal)=>Promise<Response>};
const workerFetch = new Function("return ("+fetchPublishedCoreResponseV1.toString()+")")() as typeof fetchPublishedCoreResponseV1;

async function within<T>(promise:Promise<T>):Promise<T>{
 let timer:ReturnType<typeof setTimeout>|undefined;
 try{return await Promise.race([promise,new Promise<never>((_,reject)=>{timer=setTimeout(()=>reject(new Error("Transport did not settle")),1800);})]);}
 finally{clearTimeout(timer);}
}

for(const [route,fetchCore] of [["module",fetchPublishedCoreResponseV1],["worker",workerFetch]] as const)for(const row of cases)test(route+": "+row.name,async()=>{
 let requests=0;
 const closed=Promise.withResolvers<void>();
 const server=createServer((_request,response)=>{
  requests++;
  response.once("close",()=>closed.resolve());
  response.writeHead(row.status,{"content-type":"application/octet-stream"});
  if(row.expectedDisconnect)response.write("first chunk");else response.end("core");
 });
 await new Promise<void>((ready,fail)=>{server.once("error",fail);server.listen(0,"127.0.0.1",ready);});
 try{
  const address=server.address();assert(address&&typeof address!=="string");
  const url=`http://127.0.0.1:${address.port}/core`;
  const caller=new AbortController();
  if(row.caller==="before")caller.abort(new Error("Owner revoked"));
  const request=fetchCore(url,caller.signal);
  if(row.outcome==="status")await assert.rejects(within(request),{message:`Component core fetch failed (503): ${url}`});
  else if(row.caller==="before")await assert.rejects(within(request),/Owner revoked/u);
  else{
   const response=await within(request);
   if(row.caller==="body"){
    const reader=response.body!.getReader();
    const first=await within(reader.read());
    assert.equal(new TextDecoder().decode(first.value),"first chunk");
    caller.abort();
    await assert.rejects(within(reader.read()),{name:"AbortError"});
   }else assert.equal(await within(response.text()),"core");
  }
  if(row.expectedDisconnect)await within(closed.promise);
  using oracle=new Database(":memory:");
  const expected=oracle.query(`
   select (case when ?1='before' then 0 else 1 end) as requests,
          (case when ?2 not between 200 and 299 or ?1='body' then 1 else 0 end) as disconnect,
          (case when ?2 not between 200 and 299 then 'status' when ?1 in ('before','body') then 'abort' else 'body' end) as outcome`)
    .get(row.caller,row.status) as {requests:number;disconnect:number;outcome:string};
  assert.deepEqual(expected,{requests:row.expectedRequests,disconnect:Number(row.expectedDisconnect),outcome:row.outcome});
  assert.equal(requests,expected.requests);
 }finally{
  server.closeAllConnections();
  await new Promise<void>(done=>server.close(()=>done()));
 }
});
