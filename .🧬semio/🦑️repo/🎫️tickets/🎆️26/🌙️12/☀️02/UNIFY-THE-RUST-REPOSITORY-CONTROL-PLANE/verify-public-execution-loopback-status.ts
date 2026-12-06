/** 📊 Compare the public Rust loopback monitor with the retained transport on a genuine scheduler. */
import assert from "node:assert/strict";
import {mkdtempSync,mkdirSync,rmSync} from "node:fs";
import {join} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {startClusterV1,eventuallyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🧪️tests/🧰️cluster/🟦️.ts";
import {observeExecutionStatusV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/📊️status/📥️observation/🟦️.ts";
import texts from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/📖️texts/🔣️.json" with {type:"json"};

const [root,scratch,retained,candidate]=process.argv.slice(2);
assert(join(scratch!,"es-xxxxxx","machine").length<=120);
const work=mkdtempSync(join(scratch!,"es-")),machine=join(work,"machine");
mkdirSync(machine);
const write="owned-status-write-credential",read="owned-status-read-credential";
const control=new AbortController();
const inherited={...process.env};
for(const name of ["SEMIO_RUN_DIRECTORY","SEMIO_RUN_ID","SEMIO_SCRIPT_PROCESS_INVOCATION","SEMIO_REMOTE_CACHE_ENDPOINT",
 "SEMIO_REMOTE_CACHE_TOKEN_ENVIRONMENT","SEMIO_REMOTE_EXECUTION_ENDPOINT","SEMIO_REMOTE_EXECUTION_SCHEDULER",
 "SEMIO_REMOTE_EXECUTION_WORKER_TOKEN","SEMIO_REMOTE_CACHE_SERVER_WRITE_TOKEN","SEMIO_REMOTE_CACHE_SERVER_READ_TOKEN","SEMIO_REMOTE_CACHE_TOKEN"])delete inherited[name];
const environment={...inherited,SEMIO_MACHINE_STATE_DIRECTORY:machine,SEMIO_REPO_PROFILE:"1"};
process.env.SEMIO_MACHINE_STATE_DIRECTORY=machine;
const cluster=await startClusterV1({root:work,workers:0,scheduler:{unmatchedSeconds:90},tokens:{read,write}});
const url=cluster.server.workerUrl.replace(/\/+$/u,"");
const clients:{kill:(signal?:number|NodeJS.Signals)=>void;exited:Promise<number>}[]=[];
const receipts:unknown[]=[];
let local:ReturnType<typeof Bun.serve>|undefined;

function request(binary:string,language:"en"|"de",address:string,tokens:Record<string,string>,configured=false,wrapped=false){
 const launched=performance.now();
 const child=Bun.spawn([binary,"--repo",root!,"--lang="+language,...(wrapped?["build"]:[]),"remote-execution","status",...(configured?[]:["--join",address])],{
  cwd:root,env:{...environment,...tokens,...(configured?{SEMIO_REMOTE_EXECUTION_SCHEDULER:address}:{})},stdout:"pipe",stderr:"pipe",
 });
 clients.push(child);
 return {child,stdout:new Response(child.stdout).text(),stderr:new Response(child.stderr).text(),launched};
}

async function result(binary:string,language:"en"|"de",address:string,tokens:Record<string,string>,configured=false,wrapped=false){
 const turn=request(binary,language,address,tokens,configured,wrapped);
 const [code,stdout,stderr]=await Promise.all([turn.child.exited,turn.stdout,turn.stderr]);
 assert.equal(code,0,stderr);
 for(const token of [read,write])assert(!stdout.includes(token)&&!stderr.includes(token));
 return {document:JSON.parse(stdout),stdout,stderr,milliseconds:performance.now()-turn.launched};
}

try{
 const action=await cluster.action({arguments:["fixture"],salt:"status-proof"});
 const running=cluster.execute(action,{signal:control.signal});
 void running.catch(()=>undefined);
 await eventuallyV1(()=>{
  const tasks=cluster.server.scheduler.fleetLoad().tasks as {action:string}[];
  return tasks.some(row=>row.action===action.hash.slice(0,12));
 },6000,"the scheduler has a real queue");

 const bearer={SEMIO_REMOTE_CACHE_SERVER_READ_TOKEN:read};
 const reference=await observeExecutionStatusV1(root!,{...environment,...bearer},url,control.signal);
 assert(reference.server);
 const expected={version:1,configured:false,contract:null,scheduler:url,grpc:null,server:JSON.parse(reference.server),
  token:{environment:"SEMIO_REMOTE_EXECUTION_WORKER_TOKEN",present:false},resolution:null};
 assert.equal(expected.server.counters.queued,1);

 for(const language of ["en","de"] as const){
  const configured=language==="de";
  const old=await result(retained!,language,url,bearer,configured);
  assert.match(old.stderr,/remote-execution\.status\.observe/u);
  assert.deepEqual(old.document,expected);
  if(!candidate){receipts.push({language,retainedMs:old.milliseconds});continue;}
  const now=await result(candidate,language,url,bearer,configured);
  assert.match(now.stderr,/remote-execution\.status\.native-loopback/u);
  assert.doesNotMatch(now.stderr,/remote-execution\.status\.observe|door\.runtime/u);
  assert.deepEqual(now.document,expected);
  assert.equal(now.stdout,old.stdout);
  receipts.push({language,retainedMs:old.milliseconds,nativeMs:now.milliseconds});
 }

 if(candidate){
  const wrapped=await result(candidate,"en",url,bearer,false,true);
  assert.match(wrapped.stderr,/remote-execution\.status\.native-loopback/u);
  assert.deepEqual(wrapped.document,expected);
  const declined=await result(candidate,"en",url,{...bearer,SEMIO_BUILD_MODE:"prototype"});
  assert.match(declined.stderr,/remote-execution\.status\.observe/u);
  assert.doesNotMatch(declined.stderr,/remote-execution\.status\.native-loopback/u);
  assert.deepEqual(declined.document,expected);
  const wrong=await result(candidate,"en",url,{SEMIO_REMOTE_EXECUTION_WORKER_TOKEN:"not-an-operator",SEMIO_REMOTE_CACHE_SERVER_READ_TOKEN:read});
  assert.equal(wrong.document.server,null);
  assert.equal(wrong.document.token.present,true);
  const oldWrong=await result(retained!,"en",url,{SEMIO_REMOTE_EXECUTION_WORKER_TOKEN:"not-an-operator",SEMIO_REMOTE_CACHE_SERVER_READ_TOKEN:read});
  assert.deepEqual(wrong.document,oldWrong.document);
  const confirmed=Promise.withResolvers<void>(),release=Promise.withResolvers<void>();
  let seen=0;
  local=Bun.serve({hostname:"127.0.0.1",port:0,async fetch(request){
   assert.equal(request.method,"GET");
   assert.equal(new URL(request.url).pathname,"/status");
   assert.equal(request.headers.get("authorization"),"Bearer "+read);
   if(++seen===1){confirmed.resolve();await release.promise;}
   return Response.json({notAStatus:true});
  }});
  const pending=request(candidate,"de",local.url.toString(),bearer);
  try{
   await Promise.race([confirmed.promise,pending.child.exited.then(code=>{throw Error("status exited before GET: "+code);}),
    delay(5000,undefined,{ref:false}).then(()=>{throw Error("GET timeout");})]);
   await delay(1100);
   const at=performance.now();
   pending.child.kill("SIGINT");
   assert.equal(await pending.child.exited,130);
   assert.equal(await pending.stdout,"");
   const stderr=await pending.stderr;
   assert(stderr.includes(texts.messages["status.progress"].de),stderr);
   assert.match(stderr,/remote-execution\.status\.native-loopback/u);
   assert.equal(seen,1);
   receipts.push({cancelMs:performance.now()-at,requests:seen});
  }finally{release.resolve();}
  const refused=await result(candidate,"en",local.url.toString(),bearer);
  assert.equal(refused.document.server,null);
  assert.equal(seen,2);
 }
 console.log(JSON.stringify({retained,candidate:candidate??null,queued:expected.server.counters.queued,receipts}));
}finally{
 control.abort();
 for(const child of clients)child.kill();
 await Promise.allSettled(clients.map(child=>child.exited));
 local?.stop(true);
 await cluster.stop();
 rmSync(work,{recursive:true,force:true});
}
