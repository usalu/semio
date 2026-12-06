/** 🛑 Exercise the public cancellation route against the genuine scheduler and a controlled bad response. */
import assert from "node:assert/strict";
import {mkdtempSync,mkdirSync,readdirSync,readFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import {setTimeout as pause} from "node:timers/promises";
import {startClusterV1,eventuallyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🧪️tests/🧰️cluster/🟦️.ts";
import {remoteExecutionCancelV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/⌨️command/🟦️.ts";

const [root,scratch,binary]=process.argv.slice(2);
assert(join(scratch!,"ec-xxxxxx","machine").length<=120,"private machine state must fit the authored directory contract");
const work=mkdtempSync(join(scratch!,"ec-")),machine=join(work,"machine");
mkdirSync(machine);
const token="owned-loopback-cancel-fixture";
process.env.SEMIO_MACHINE_STATE_DIRECTORY=machine;
const inherited={...process.env};
for(const name of ["SEMIO_RUN_DIRECTORY","SEMIO_RUN_ID","SEMIO_SCRIPT_PROCESS_INVOCATION","SEMIO_REMOTE_CACHE_ENDPOINT","SEMIO_REMOTE_CACHE_TOKEN_ENVIRONMENT"])delete inherited[name];
let advance=0;
const cluster=await startClusterV1({root:work,workers:0,scheduler:{unmatchedSeconds:90,stuckSeconds:15,now:()=>Date.now()+advance},tokens:{read:"read-only",write:token}});
const environment={...inherited,SEMIO_MACHINE_STATE_DIRECTORY:machine,SEMIO_REMOTE_EXECUTION_WORKER_TOKEN:token,SEMIO_REPO_PROFILE:"1"};
const url=cluster.server.workerUrl.replace(/\/+$/u,"");
const control=new AbortController();
const owned:{kill:(signal?:number|NodeJS.Signals)=>void;exited:Promise<number>}[]=[];
const progress=async()=>{};
const started=performance.now();

async function native(language:string,target:string,endpoint=url,credential=token,configured=false){
 const child=Bun.spawn([binary!,"--repo",root!,"--lang="+language,"remote-execution","cancel",target,...configured?[]:["--join",endpoint]],{
  cwd:root,env:{...environment,SEMIO_REMOTE_EXECUTION_WORKER_TOKEN:credential,...configured?{SEMIO_REMOTE_EXECUTION_SCHEDULER:endpoint}:{}},stdout:"pipe",stderr:"pipe",
 });
 owned.push(child);
 return {child,stdout:new Response(child.stdout).text(),stderr:new Response(child.stderr).text()};
}

function decode(output:string){
 const marker=output.indexOf("{\n");
 assert(marker>=0,output);
 return {lines:output.slice(0,marker).trimEnd().split("\n"),document:JSON.parse(output.slice(marker))};
}

async function operation(salt:string){
 const action=await cluster.action({arguments:["fixture"],salt});
 const running=cluster.execute(action,{signal:control.signal});
 void running.catch(()=>undefined);
 await eventuallyV1(()=>{
  const tasks=cluster.server.scheduler.fleetLoad().tasks as {action:string}[];
  return tasks.some(row=>row.action===action.hash.slice(0,12));
 },6000,"the real scheduler reported the action");
 return {id:action.hash.slice(0,12),running};
}

const baseline=[];
let stalled:ReturnType<typeof Bun.serve>|undefined;
try {
 for(const language of ["en","de"]){
  const before=await operation("retained-"+language),lines:string[]=[];
  const old=await remoteExecutionCancelV1([before.id,"--join",url,"--lang",language],{
   root:root!,environment,signal:control.signal,progress,write:line=>lines.push(line),spawnWorker:()=>{throw Error("unexpected worker");},
  });
  assert.equal((await before.running).response.status.code,1);
  assert.equal(old.exitCode,0);
  baseline.push({language,lines,document:old.result});
  if(!binary)continue;

  const live=await operation("native-"+language),observation=await native(language,live.id,url,token,language==="de");
  const stdout=await observation.stdout,stderr=await observation.stderr;
  assert.equal(await observation.child.exited,0,stderr);
  assert.match(stderr,/remote-execution\.cancel\.native/u);
  assert.doesNotMatch(stderr,/door\.runtime/u);
  const actual=decode(stdout),report=actual.document.cancelled[0];
  const settled=await live.running;
  assert.equal(settled.response.status.code,1);
  assert.equal(actual.document.target,live.id);
  assert.equal(actual.document.cancelled.length,1);
  assert.equal(report.id,settled.operation.split("/").at(-1));
  assert.equal(report.action,live.id);
  assert.equal(report.stage,"QUEUED");
  assert.equal(report.worker,null);
  const expected=old.result as {target:string;cancelled:{id:string;action:string;elapsedSeconds:number}[]};
  const normalize=(text:string, target:string, id:string, seconds:number)=>text.replaceAll(id,"{id}").replaceAll(target,"{action}").replaceAll(seconds+" s","{seconds} s");
  assert.deepEqual(actual.lines.map(line=>normalize(line,live.id,report.id,report.elapsedSeconds)),
   lines.map(line=>normalize(line,expected.target,expected.cancelled[0]!.id,expected.cancelled[0]!.elapsedSeconds)));

  const first=await native(language,"00000000");
  const noOp=decode(await first.stdout);
  assert.equal(await first.child.exited,0,await first.stderr);
  assert.deepEqual(noOp.document,{version:1,target:"00000000",cancelled:[]});
  const reference:string[]=[];
  await remoteExecutionCancelV1(["00000000","--join",url,"--lang",language],{
   root:root!,environment,signal:control.signal,progress,write:line=>reference.push(line),spawnWorker:()=>{throw Error("unexpected worker");},
  });
  assert.deepEqual(noOp.lines,reference);
 }

 if(binary){
  const stale=await operation("old"),basis=15_500;
  advance=basis;
  const fresh=await operation("recent");
  const sweep=await native("en","all-stuck");
  const sweepResult=decode(await sweep.stdout);
  assert.equal(await sweep.child.exited,0,await sweep.stderr);
  assert.deepEqual(sweepResult.document.cancelled.map((row:{action:string})=>row.action),[stale.id]);
  assert.equal((await stale.running).response.status.code,1);
  assert((cluster.server.scheduler.fleetLoad().tasks as {action:string}[]).some(row=>row.action===fresh.id));
  const settled=await native("en",fresh.id);
  assert.equal(await settled.child.exited,0,await settled.stderr);
  assert.equal((await fresh.running).response.status.code,1);

  const denied=await native("en","aaaaaaaa",url,"read-only");
  assert.equal(await denied.child.exited,1);
  assert.match(await denied.stderr,/401|403/u);
  assert.doesNotMatch(await denied.stdout,/\{"version"|\n\{/u);

  const posted=Promise.withResolvers<void>(),released=Promise.withResolvers<void>();
  let requests=0;
  stalled=Bun.serve({hostname:"127.0.0.1",port:0,async fetch(request){
   assert.equal(request.method,"POST");
   assert.equal(new URL(request.url).pathname,"/v1/operations/aaaaaaaa/cancel");
   requests++;
   posted.resolve();
   await released.promise;
   return Response.json({cancelled:[{unexpected:true}]});
  }});
  const pending=await native("de","aaaaaaaa",stalled.url.toString());
  try{
   await Promise.race([posted.promise,pending.child.exited.then(code=>{throw Error("caller exited before POST: "+code);}),pause(8000).then(()=>{throw Error("POST timeout");})]);
   const cancelAt=performance.now();
   pending.child.kill("SIGINT");
   assert.equal(await pending.child.exited,130,await pending.stderr);
   assert.doesNotMatch(await pending.stdout,/\n\{/u);
   assert.equal(requests,1);
   console.log(JSON.stringify({signalToExitMs:performance.now()-cancelAt,requests}));
  }finally{released.resolve();}
  const invalid=await native("en","aaaaaaaa",stalled.url.toString());
  assert.equal(await invalid.child.exited,1,await invalid.stderr);
  assert.doesNotMatch(await invalid.stdout,/\n\{/u);
  assert.equal(requests,2);
  const syntax=await native("de","short",stalled.url.toString());
  assert.equal(await syntax.child.exited,1);
  assert.equal(await syntax.stdout,"");
  assert.doesNotMatch(await syntax.stderr,/remote-execution\.cancel\.native/u);
  assert.equal(requests,2);
  const runs=join(machine,"f","runs");
  const statuses=readdirSync(runs).map(id=>JSON.parse(readFileSync(join(runs,id,"run.json"),"utf8")))
   .filter(row=>row.command.includes(" remote-execution cancel "));
  assert(statuses.some(row=>row.state==="finished"&&row.exitCode===130));
  assert(statuses.filter(row=>row.state==="finished"&&row.exitCode===0).length>=6);

 }
 console.log(JSON.stringify({baseline,publicNative:!!binary,elapsedMs:performance.now()-started}));
}finally{
 control.abort();
 for(const child of owned)child.kill();
 await Promise.allSettled(owned.map(child=>child.exited));
 stalled?.stop(true);
 await cluster.stop();
 rmSync(work,{recursive:true,force:true});
}
