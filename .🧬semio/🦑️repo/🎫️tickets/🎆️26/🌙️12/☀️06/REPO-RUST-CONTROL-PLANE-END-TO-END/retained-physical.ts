#!/usr/bin/env bun
/** 🧪 Proves retained tests through the public Repo entry and physical scheduler. */
import assert from "node:assert/strict";
import {constants} from "node:fs";
import {access,lstat,mkdir,readFile,readdir,realpath,writeFile} from "node:fs/promises";
import {isAbsolute,join,relative,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const [frontendInput,controlInput,originInput,scratchInput,packageName,digestInput,...extra]=process.argv.slice(2);
assert(frontendInput&&controlInput&&originInput&&scratchInput&&packageName&&digestInput&&!extra.length,
 "Expected ABS_REPO_BINARY CONTROL_CHECKOUT FIXTURE_ORIGIN PRIVATE_SCRATCH PACKAGE DIGEST|capture");
assert(isAbsolute(frontendInput)&&isAbsolute(controlInput)&&isAbsolute(originInput)&&isAbsolute(scratchInput));
assert(/^[a-zA-Z0-9_][a-zA-Z0-9_-]{0,80}$/u.test(packageName));
assert(digestInput==="capture"||/^[0-9a-f]{64}$/u.test(digestInput));
const frontend=await realpath(frontendInput),control=await realpath(controlInput),origin=await realpath(originInput),scratch=await realpath(scratchInput);
assert(/^(repo|repo\.exe)$/u.test(frontendInput.split(/[\\/]/u).at(-1)??""),"Require the checked public Repo frontend");
const under=(root:string,path:string)=>{const tail=relative(root,path);return tail!==""&&!isAbsolute(tail)&&!tail.split(/[\\/]/u).includes("..");};
assert(under(scratch,origin)&&!under(control,origin)&&origin!==control,"Require a dedicated, already-paired fixture origin inside private scratch");
assert((await lstat(scratch)).isDirectory()&&(process.platform==="win32"||((await lstat(scratch)).mode&0o077)===0),"Fixture scratch must already be private");
const pathCheck=(path:string)=>{assert(path.length<=256&&Buffer.byteLength(path)<=256,"Fixture path bound exceeded");return path;};
pathCheck(scratch);pathCheck(origin);pathCheck(frontend);
assert(process.env.SEMIO_HOST_CAPACITY!=="off","Actual host admission must be enabled");
for(const key of ["SEMIO_SCHEDULED_JOB","SEMIO_HOST_CAPACITY_GRANT","SEMIO_HOST_CAPACITY_PLAN","SEMIO_HOST_CAPACITY_HANDOVER","SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES",
 "SEMIO_SOURCE_SNAPSHOT","SEMIO_SOURCE_SNAPSHOT_USED","SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT","SEMIO_SOURCE_SNAPSHOT_FRESH","SEMIO_SNAPSHOT_TERMINAL_REQUEST"]){
 assert(!process.env[key],"Run from a fresh physical Repo caller without inherited control");
}
const snapshotStore=pathCheck(join(scratch,"s")),marks=pathCheck(join(scratch,"m"));
if(digestInput==="capture")await mkdir(snapshotStore,{mode:0o700});
else{
 const prior=await lstat(snapshotStore);
 assert(prior.isDirectory()&&!prior.isSymbolicLink()&&(process.platform==="win32"||(prior.mode&0o077)===0),"Retained inputs require an existing private snapshot store");
}
await mkdir(marks,{mode:0o700});
process.env.SEMIO_LANGUAGE="en";
process.env.SEMIO_LAND_CACHE=snapshotStore;
const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_LAND_CACHE:snapshotStore,SEMIO_REPO_SELF_REINSTALL_ATTEMPTED:"2"};
const framework="🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
const schedulerSchema="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🧬️schema/🔣️.json";
const {withCheckoutSnapshotV1,withVerifiedCheckoutSnapshotV1}=await import(pathToFileURL(join(control,framework)).href);
const slots=JSON.parse(await readFile(join(control,schedulerSchema),"utf8")).definitions.Policy.const.maxConcurrent;
assert(Number.isSafeInteger(slots)&&slots>=1&&slots<=16);
const deadline=AbortSignal.timeout(240_000);
const alive=new Set<ReturnType<typeof Bun.spawn>>();
async function readBounded(stream:ReadableStream<Uint8Array>,maximum=128<<10):Promise<string>{
 const decoder=new TextDecoder("utf-8",{fatal:true});let text="",bytes=0;
 for await(const block of stream){
  bytes+=block.length;
  assert(bytes<=maximum,"Bounded child output exceeded");
  text+=decoder.decode(block,{stream:true});
 }
 return text+decoder.decode();
}
function launch(args:string[],directory:string){
 deadline.throwIfAborted();
 const child=Bun.spawn([frontend,"--repo",origin,"--language=en",...args],{cwd:origin,env:{...env,SEMIO_SCHEDULER_DIRECTORY:directory},stdin:"ignore",stdout:"pipe",stderr:"pipe"});
 alive.add(child);
 const stop=()=>child.kill();
 deadline.addEventListener("abort",stop,{once:true});
 const result=Promise.all([child.exited,readBounded(child.stdout),readBounded(child.stderr)]).then(([code,stdout,stderr])=>({code,stdout,stderr})).catch(error=>{stop();throw error;});
 void result.catch(()=>{});
 void child.exited.finally(()=>{alive.delete(child);deadline.removeEventListener("abort",stop);});
 return result;
}
const pause=(milliseconds:number)=>Bun.sleep(milliseconds);
async function wait<T>(label:string,check:()=>Promise<T|undefined>,milliseconds=45_000):Promise<T>{
 const end=Date.now()+milliseconds;
 do{
  deadline.throwIfAborted();
  const value=await check();
  if(value!==undefined)return value;
  await pause(250);
 }while(Date.now()<end);
 throw Error("Timed out waiting for "+label);
}
type Row={jobId:string;key:string;tickets:number;progress?:{phase:string}};
type Result={code:number;stdout:string;stderr:string};
type Event={type:string;jobId?:string;subscriber?:{ticket:string};parts?:Record<string,string>};
async function status(directory:string):Promise<{running:Row[];queued:Row[];finished:{jobId:string;cancelledTickets?:string[]}[]}>{
 const result=await launch(["scheduler","status","--json"],directory);
 assert.equal(result.code,0,result.stderr);
 const value=JSON.parse(result.stdout);
 assert(Array.isArray(value.running)&&Array.isArray(value.queued)&&Array.isArray(value.finished));
 return value;
}
async function events(directory:string):Promise<Event[]>{
 const journal=pathCheck(join(directory,"log.ndjson"));
 const info=await lstat(journal);
 assert(info.isFile()&&info.size<=512<<10,"Expected the bounded fixture scheduler journal");
 const lines=(await readFile(journal,"utf8")).split("\n");
 lines.pop();
 return lines.map(line=>JSON.parse(line).e);
}
function report(result:Result,exit:string,test:string){
 assert.equal(result.code,exit==="ok"?0:exit==="cancelled"?130:1,result.stderr);
 const value=JSON.parse(result.stdout);
 assert.equal(value.exit,exit,result.stderr);
 assert.deepEqual(value.paths,[packageName+"::"+test]);
 return value as {exit:string;paths:string[];jobId:string;shared:boolean};
}
async function exists(path:string):Promise<boolean>{
 try {await access(path,constants.F_OK);return true;}
 catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return false;throw error;}
}
const sentinel="import os,sys,time\np=sys.argv[1]\nt=time.monotonic()+80\nwhile not os.path.exists(p) and time.monotonic()<t: time.sleep(0.1)\nsys.exit(0 if os.path.exists(p) else 1)";
async function caseRun(digest:string,name:string,first:string,second:string,cancel:boolean){
 const directory=pathCheck(join(scratch,name));await mkdir(directory,{mode:0o700});
 const release=pathCheck(join(directory,"go")),prefix="retained-probe-"+name+"-";
 const sentinels=Array.from({length:slots},(_,index)=>launch(["scheduler","run","--key="+prefix+index,"--class=plan","--peak-mb=16","--",
 frontend,"--repo",origin,"--language=en","tools","exec","--light","python","--","-c",sentinel,release],directory));
 const run=(test:string)=>launch(["test-rust","--retained="+digest,"--json",packageName+"::"+test],directory);
 try{
  await wait("the private scheduler hold",async()=> (await status(directory)).running.filter(row=>row.key.startsWith(prefix)).length===slots?true:undefined);
  const owner=run(first);
  const queued=await wait("first retained ticket",async()=> (await status(directory)).queued.find(row=>row.key.startsWith("test-rust")&&row.tickets===1));
  const watcher=run(second);
  await wait("both retained tickets queued together",async()=>(await status(directory)).queued.find(row=>row.jobId===queued.jobId&&row.tickets===2));
  const attached=await events(directory);
  const follower=attached.find(row=>row.type==="attached"&&row.jobId===queued.jobId)?.subscriber?.ticket;
  assert(follower,"No watcher attached through the physical scheduler writer");
  assert(!attached.some(row=>row.type==="started"&&row.jobId===queued.jobId),"Retained job started before both tickets were observed");
  await writeFile(release,"ready\n",{flag:"wx",mode:0o600});
  if(cancel){
   await wait("the runner inside the retained test harness",async()=>await exists(join(marks,"hold"))?true:undefined);
   const result=await launch(["scheduler","cancel",follower],directory);
   assert.equal(result.code,0,result.stderr);
   assert.equal(report(await watcher,"cancelled",second).jobId,queued.jobId);
   assert((await status(directory)).running.some(row=>row.jobId===queued.jobId),"Cancelling the watcher stopped the retained owner");
   await writeFile(join(marks,"go"),"ready\n",{flag:"wx",mode:0o600});
   assert.equal(report(await owner,"ok",first).jobId,queued.jobId);
   const terminal=(await status(directory)).finished.find(row=>row.jobId===queued.jobId);
   assert(terminal?.cancelledTickets?.includes(follower),"Physical terminal record omitted the cancelled watcher");
  }else{
   const a=report(await owner,"ok",first),b=report(await watcher,"ok",second);
   assert.equal(a.jobId,queued.jobId);assert.equal(b.jobId,queued.jobId);
   assert.equal(a.shared,false);assert.equal(b.shared,true);
   const one=await readFile(join(marks,first),"utf8"),two=await readFile(join(marks,second),"utf8");
   assert.match(one,/^[1-9][0-9]*\n$/u);assert.equal(one,two,"Exact tests ran in distinct or repeated harnesses");
  }
  const done=await events(directory);
  assert.equal(done.filter(row=>row.type==="started"&&row.jobId===queued.jobId).length,1);
  assert(!(await status(directory)).running.some(row=>row.jobId===queued.jobId));
  return {job:queued.jobId,follower,cancelled:cancel};
 }finally{
  await writeFile(release,"ready\n",{mode:0o600});
  if(cancel)await writeFile(join(marks,"go"),"ready\n",{mode:0o600});
  await Promise.allSettled(sentinels);
 }
}
async function roster(root:string):Promise<string[]>{
 const pending=[root],out=[];
 while(pending.length){
  deadline.throwIfAborted();
  const parent=pending.pop()!;
  for(const entry of await readdir(parent,{withFileTypes:true})){
   const path=pathCheck(join(parent,entry.name));out.push(relative(root,path));
   assert(out.length<=128&&!entry.isSymbolicLink(),"Require a closed small physical fixture");
   if(entry.isDirectory())pending.push(path);
  }
 }
 return out.sort();
}

const verify=(digest:string)=>withVerifiedCheckoutSnapshotV1({workspace:origin,digest,signal:deadline,immutableFiles:true},async held=>{
 const root=await realpath(held.physicalRoot);assert(under(snapshotStore,root),"Snapshot lies outside the private checkout store");
 const before=await roster(root);
 for(const row of before)pathCheck(join(root,row));
 await held.requireFiles(["Cargo.toml","Cargo.lock","src/lib.rs"]);
 assert(!(await exists(join(root,"target"))),"Fixture already contains a Cargo output tree");
 const merge=await caseRun(digest,"merge","left","right",false);
 const cancellation=await caseRun(digest,"cancel","hold","peer",true);
 assert.deepEqual(await roster(root),before,"Retained checkout paths changed during test work");
 assert(!(await exists(join(marks,"unsolicited"))),"An unrequested test executed");
 console.log(JSON.stringify({version:1,digest,merge,cancellation}));
});
try{
 if(digestInput==="capture"){
  await withCheckoutSnapshotV1({workspace:origin,entries:["Cargo.toml","Cargo.lock","src"],settle:false,environment:env,signal:deadline},async snapshot=>verify(snapshot.digest));
 }else await verify(digestInput);
}finally{
 for(const child of alive)child.kill();
 await Promise.allSettled([...alive].map(child=>child.exited));
}
