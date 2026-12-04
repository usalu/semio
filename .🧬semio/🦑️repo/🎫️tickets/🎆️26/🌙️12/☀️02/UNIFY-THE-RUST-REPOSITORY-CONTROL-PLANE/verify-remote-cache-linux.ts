/** 🐧️ Exercises the public native status command against the real signed and sealed service in a private Linux namespace. */
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd();
const build=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const load=async(relative:string)=>import(pathToFileURL(join(build,"🌐️remote-cache",relative)).href);
const {fleetCacheLocalPathV1}=await load("🛰️fleet/🟦️.ts");
const {syncFleetIdentityV1,loadFleetSignerV1}=await load("🛰️fleet/🪪️identity/🟦️.ts");
const {publishFleetCacheFactsV1}=await load("🛰️fleet/📣️publication/🟦️.ts");
const {startRemoteCacheServerV1}=await load("🖥️server/🟦️.ts");
const environment={...process.env,SEMIO_WORKSPACE_ROOT:root,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"json"};
const require=(valid:unknown,detail:string)=>{if(!valid)throw Error(detail);};
const cli=async(...args:string[])=>{
 const process=Bun.spawn(["/repo","remote-cache","status",...args],{env:environment,cwd:root,stdout:"pipe",stderr:"pipe"});
 const [output,error,code]=await Promise.all([new Response(process.stdout).text(),new Response(process.stderr).text(),process.exited]);
 if(code!==0){
  const helper=join(build,"🌐️remote-cache/📊️status/🟦️.ts"),diagnosis=Bun.spawn(["/repo",helper],{env:{...environment,SEMIO_REPO_PROFILE:"off"},cwd:root,stdout:"pipe",stderr:"pipe"});
  const [detail,raw,diagnosisCode]=await Promise.all([new Response(diagnosis.stderr).text(),new Response(diagnosis.stdout).text(),diagnosis.exited]);
  console.error(JSON.stringify({diagnosisCode,detail,raw,args,policy:await Bun.file(join(build,"🔣️policy.json")).exists(),machine:await Bun.file(join(root,".cache/f/machine.json")).exists(),facts:await Bun.file(join(root,".cache/f/cache-facts.json")).exists()}));
  try{
   const {buildBackendIdsV1}=await import(pathToFileURL(join(build,"🔌️backends/🟦️.ts")).href);
   const {loadBuildBackendV1}=await import(pathToFileURL(join(build,"🔌️backends/🚚️loading/🟦️.ts")).href);
   const {observeRemoteCacheStatusV1}=await load("📊️status/📥️observation/🟦️.ts");
   const observation=await observeRemoteCacheStatusV1({root,environment,signal:new AbortController().signal,progress:async()=>{},tools:()=>Promise.all(buildBackendIdsV1().map(async (id:string)=>(await loadBuildBackendV1(id)).remoteCache()))});
   console.error(JSON.stringify({directObservation:observation.configured}));
  }catch(observed){console.error(observed);}

 }
 require(code===0&&error.includes("remote_cache_status::try_run"),error);
 const body=output.indexOf("{\n");
 return {document:JSON.parse(output.slice(body)),messages:output.slice(0,body),profile:error};
};
const off=await cli();
require(off.document.configured===false&&off.profile.includes("remote-cache.local-only"),"Native disconnected observation");
const store="/fleet",publisher="/publisher",declare=(workspace:string,originId:string)=>{
 mkdirSync(join(workspace,".cache/f"),{recursive:true});
 mkdirSync(join(store,"v1","origins",originId),{recursive:true});
 writeFileSync(join(workspace,".cache/f/machine.json"),JSON.stringify({version:1,originId,groupId:"g1",storeRoot:store,key:"test"}));
};
declare(publisher,"g1-server");declare(root,"g1-m01");
for(const workspace of [publisher,root])require((await syncFleetIdentityV1({root:workspace})).error===undefined,"durable private identity");
const server=await startRemoteCacheServerV1({directory:"/cache",host:"127.0.0.1",port:0,maximumBytes:2**26,maximumEntryBytes:2**20,maximumAgeDays:30,
 defaultInstance:"semio",tokens:{},fleet:{storeRoot:store,group:"g1",registryTtlMilliseconds:50,root:publisher,inGroup:"sealed"}});
try{
 const endpoint="http://127.0.0.1:"+server.port;
 await publishFleetCacheFactsV1({admin:loadFleetSignerV1(publisher,"admin"),storeRoot:store,directory:"/cache",group:"g1",instance:"semio",port:server.port,transport:"sealed"});
 const facts=await Bun.file(join(store,"v1/fleet/cache.json")).json();
 const now=Date.now();
 writeFileSync(fleetCacheLocalPathV1(root),JSON.stringify({version:1,fetchedAtMs:now,checkedAtMs:now,selectedEndpoint:endpoint,candidates:[endpoint],selectedExecution:null,facts}));
 require((await fetch(endpoint+"/status")).status===401,"Unsigned request must remain unauthorized");
 const observed=await cli("--text","--lang=de");
 require(observed.document.resolution.tokenFrom==="fleet-identity","Credential authority");
 require(observed.document.remote.authorised&&observed.document.server.fleet.transport.inGroup==="sealed","All authorized sealed probes plus server data");
 require(observed.document.probes.length===3&&observed.document.serverFault===null,"Complete configured observation");
 require(observed.messages.length>10,"German public human presentation");
 const waiting=Promise.withResolvers<boolean>();
 const hanging=Bun.serve({hostname:"127.0.0.1",port:0,fetch(request){
  waiting.resolve(request.method==="POST"&&new URL(request.url).pathname==="/v1/fleet/sealed"&&request.headers.has("x-semio-sealed"));
  return new Promise<Response>(()=>{});
 }});
 const blocked="http://127.0.0.1:"+hanging.port;
 writeFileSync(fleetCacheLocalPathV1(root),JSON.stringify({version:1,fetchedAtMs:now,checkedAtMs:now,selectedEndpoint:blocked,candidates:[blocked],selectedExecution:null,facts}));
 const child=Bun.spawn(["/repo","remote-cache","status"],{env:environment,cwd:root,stdout:"pipe",stderr:"pipe"});
 let timer:ReturnType<typeof setTimeout>|undefined;
 try{
  require(await Promise.race([waiting.promise,new Promise<boolean>(resolve=>{timer=setTimeout(()=>resolve(false),4000);})]),"The sealed request reached the held endpoint");
  const started=performance.now();
  child.kill("SIGINT");
  const [out,code]=await Promise.all([new Response(child.stdout).text(),child.exited]);
  const elapsed=performance.now()-started;
  require(code===130&&out===""&&elapsed<2000,"The native command cancelled promptly without success output");
  console.log("SEMIO_NATIVE_REMOTE_CACHE_LINUX_CANCEL ms="+Math.round(elapsed));
 }finally{
  if(timer!==undefined)clearTimeout(timer);
  if(child.exitCode===null){child.kill("SIGKILL");await child.exited;}
  await hanging.stop(true);
 }
 console.log("SEMIO_NATIVE_REMOTE_CACHE_LINUX_PASS ports=3 sealed=true source="+observed.document.resolution.factsState);
}finally{await server.stop();}
