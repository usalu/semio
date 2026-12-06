import {test,expect} from "bun:test";
import {createServer,type Server} from "node:http";
import {mkdirSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {Database} from "bun:sqlite";
import {withPrivateDevLocalHubSessionV1} from "../🟦️.ts";
import fixture from "./private-loopback.json" with {type:"json"};

async function listen(server:Server):Promise<number>{await new Promise<void>((ok,fail)=>{server.once("error",fail);server.listen(0,"127.0.0.1",()=>{server.off("error",fail);ok();});});const address=server.address();if(!address||typeof address==="string")throw Error("Loopback fixture required");return address.port;}
async function close(server:Server):Promise<void>{if(!server.listening)return;await new Promise<void>((ok,fail)=>server.close(error=>error?fail(error):ok()));}

test("actual private provider scopes the exact loopback run and retires its proxy",async()=>{
 const library=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),routing=await import("@semio-tech/process/routing"),{privateRepositoryWorkspaceV1}=await import(join(library,"🧪️testing/🧫️private-repository/🟦️.ts")),repository=await privateRepositoryWorkspaceV1(),root=repository.root,{withRepositoryCacheStoreV1}=await import("@semio-tech/repo-lib/storage"),{withArtifactScratchV1,withArtifactDestinationTaskV1,readNativeCallerAuthorityV1}=await import("@semio-tech/repo-lib/artifacts"),runId="a".repeat(32),otherRun="b".repeat(32),digest="c".repeat(64),secret="d".repeat(64),token="session.v1."+("e".repeat(32))+"."+("f".repeat(64));let readyRun=runId,replyProfile=fixture.profileId,brokerRequests=0;
 const hub=createServer((req,res)=>{if(req.method!=="GET"||req.url!=="/readyz"){res.writeHead(404);res.end();return;}res.setHeader("content-type","application/json");res.end(JSON.stringify({runId:readyRun}));}),hubPort=await listen(hub),origin="http://127.0.0.1:"+hubPort;
 const broker=createServer(async(req,res)=>{let text="";for await(const chunk of req)text+=chunk;const request=JSON.parse(text);if(req.method!=="POST"||req.url!=="/session"||req.headers.authorization!=="Bearer "+secret||request.schema!=="semio.hub.local-session-request/v1"||request.profileId!==fixture.profileId){res.writeHead(403);res.end();return;}brokerRequests++;res.setHeader("content-type","application/json");res.end(JSON.stringify({schema:"semio.hub.local-session/v1",profileId:replyProfile,token,userId:"fixture-user"}));}),brokerPort=await listen(broker);
 const runCase=async<T,>(body:(invocation:any,control:any,link:any,request:any)=>Promise<T>):Promise<T>=>repository.invoke(async invocation=>{
  const control=routing.createIssuedResourceControlV1(invocation,"test:private-loopback",60000),mode=readNativeCallerAuthorityV1(invocation.capabilities).original.buildMode;
  return withRepositoryCacheStoreV1(root,"diagnostics",invocation,control,(store,phase)=>withArtifactScratchV1({workspace:root,invocation,storage:store.storage,control:store.control,phaseControl:phase,request:{version:1,mode,owner:"test/private-loopback"}},scratch=>withArtifactDestinationTaskV1(scratch,invocation,async sink=>{
   const dir=join(sink.directory,"data");mkdirSync(dir,{mode:0o700});writeFileSync(join(dir,"local-session-broker.json"),JSON.stringify({schema:"semio.hub.local-session-broker/v1",hubOrigin:origin,runId,port:brokerPort,secret,profiles:[fixture.profileId]}),{mode:0o600});
   return body(invocation,sink.control,{version:1,directory:dir,runId,origin,profileId:fixture.profileId,sourceDigest:digest},{localOnly:false,hubUrl:origin,provider:{version:1,service:"local-hub",defaultProfileId:fixture.profileId}});
  })));
 },{owner:"test:private-loopback",maximumElapsedMilliseconds:60000});
 try{
  let endpoint="",proxySecret="";
  await runCase(async(invocation,control,link,request)=>{
   const db=new Database(":memory:");
   try{for(const fault of fixture.preflightFaults){const altered={...link,...fault==="origin"?{origin:"http://127.0.0.1:1"}:fault==="profile"?{profileId:"other"}:{sourceDigest:"0".repeat(64)}};expect(db.query("select ?1 <> ?2 as changed").get(JSON.stringify(altered),JSON.stringify(link))).toEqual({changed:1});expect(()=>withPrivateDevLocalHubSessionV1(invocation,control,JSON.stringify(altered),digest,request,async()=>{})).toThrow();}}finally{db.close();}
   await withPrivateDevLocalHubSessionV1(invocation,control,JSON.stringify(link),digest,request,async(session,phase)=>{
    if(!session)throw Error("Actual fixture session required");routing.requireIssuedResourceControlInvocationV1(phase,invocation);expect(session.hubUrl).toBe(origin);expect(session.profileId).toBe(fixture.profileId);expect(session.runtimeChannels).toHaveLength(1);const channel=session.runtimeChannels[0]!;endpoint=channel.endpoint;proxySecret=channel.secret;const response=await fetch(endpoint,{headers:{authorization:"Bearer "+proxySecret}});expect(response.status).toBe(200);const received=await response.json() as {profileId:string;token:string};expect(received.profileId).toBe(fixture.profileId);expect(received.token).toBe(token);
   });
  });
  expect(brokerRequests).toBe(2);await expect(fetch(endpoint,{headers:{authorization:"Bearer "+proxySecret},signal:AbortSignal.timeout(1000)})).rejects.toThrow();
  let called=false;
  await expect(runCase((invocation,control,link,request)=>withPrivateDevLocalHubSessionV1(invocation,control,JSON.stringify({...link,runId:otherRun}),digest,request,async()=>{called=true;}))).rejects.toThrow("Private Hub broker run changed");expect(called).toBe(false);
  readyRun=otherRun;
  await expect(runCase((invocation,control,link,request)=>withPrivateDevLocalHubSessionV1(invocation,control,JSON.stringify(link),digest,request,async()=>{called=true;}))).rejects.toThrow("Private Hub broker session unavailable");expect(called).toBe(false);readyRun=runId;
  replyProfile="other";
  await expect(runCase((invocation,control,link,request)=>withPrivateDevLocalHubSessionV1(invocation,control,JSON.stringify(link),digest,request,async()=>{called=true;}))).rejects.toThrow("Private Hub broker session unavailable");expect(called).toBe(false);expect(brokerRequests).toBe(3);
 }finally{await close(broker);await close(hub);}
},180000);
