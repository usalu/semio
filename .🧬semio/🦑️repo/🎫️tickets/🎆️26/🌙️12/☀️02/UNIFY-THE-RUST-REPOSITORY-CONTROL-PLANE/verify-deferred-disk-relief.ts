/** 📬 Replay durable disk relief through the owned admission and two real process lifecycles. */
import assert from "node:assert/strict";
import {createInterface} from "node:readline";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import {join} from "node:path";
import Ajv from "ajv";
import fixture from "./deferred-disk-relief.json";
import {admitBuildDiskV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/💽️disk/🟦️.ts";
import {judgeDiskV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🟦️.ts";
import {casPartitionBudgetV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🌡️partition/🟦️.ts";
import {createDiskWatermarkV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts";
import {takeDiskWatermarkLeaseV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts";
import {diskReliefScopeV1,enableDiskReliefV1,handOffDiskReliefV1,pendingDiskReliefV1,publishDiskReliefAuthorityV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/📬️relief/🟦️.ts";
import {DISK_WATERMARK_POLICY_V1,isDiskReliefRequestV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧬️schema/🔣️.json";
import {ownProcessIdentityV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";

const GIB=1024**3,totalBytes=256*GIB,partition="/private",budget=casPartitionBudgetV1(totalBytes);
const initial=Math.ceil((budget.cushionBytes+budget.reserveBytes)/2);
const marks={hard:{bytes:Math.floor(initial/4),percent:5},soft:{bytes:Math.floor(initial/2),percent:12},hysteresis:{bytes:32*GIB,percent:30}};
const [mode,base,extra]=process.argv.slice(2);
assert.ok(mode&&base);
const root=join(base,"cas"),workspace=join(base,"ws"),wardenDirectory=join(base,"warden");
const initialBinding={workspace,root,facts:{partition,totalBytes,freeBytes:initial}};
const policy={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const};
const stateFile=join(wardenDirectory,policy.state.file);

if(mode==="owner"){
 const ownerScope=diskReliefScopeV1(initialBinding)!;
 assert.ok(enableDiskReliefV1(wardenDirectory,ownerScope));
 let freeBytes=initial,mode:"observe"|"enforce"="enforce",enabled=true,runs=0,finish:((value:{exitCode:number})=>void)|undefined;
 const facts=()=>({partition,totalBytes,freeBytes});
 const controller=createDiskWatermarkV1({
  platform:process.platform,pid:process.pid,now:Date.now,policy,facts,
  override:()=>({source:"machine-file",value:{...marks,enabled}}),write:()=>undefined,
  lease:()=>takeDiskWatermarkLeaseV1(join(wardenDirectory,policy.state.leaseFile)),
  run:request=>new Promise(resolve=>{runs++;finish=resolve;request.signal.addEventListener("abort",()=>resolve({exitCode:1}),{once:true});}),
  relief:{scope:value=>diskReliefScopeV1({...initialBinding,facts:value}),
   pending:(scope,value,target)=>pendingDiskReliefV1(wardenDirectory,scope,value,target)},
  publish:(state,scope)=>{
   writeFileSync(stateFile+".tmp",JSON.stringify(state));
   renameSync(stateFile+".tmp",stateFile);
   publishDiskReliefAuthorityV1(wardenDirectory,scope===undefined||state.thresholds===undefined?undefined:
    {version:1,scope,pid:process.pid,birthMs:ownProcessIdentityV1().startMs,atMs:state.atMs,targetBytes:state.thresholds.targetBytes});
  },
 });
 const tick=()=>{controller.tick(mode);const state=controller.state();console.log(JSON.stringify({runs,gc:state.gc.state,mode,enabled}));};
 tick();
 for await(const command of createInterface({input:process.stdin})){
  if(command==="exit"){await controller.stop();process.exit(0);}
  if(command==="observe")mode="observe";
  if(command==="disable")enabled=false;
  if(command==="enforce"){enabled=true;mode="enforce";}
  if(command==="finish"){
   freeBytes=totalBytes;
   finish?.({exitCode:0});
   await new Promise<void>(resolve=>setImmediate(resolve));
  }
  tick();
 }
}else if(mode==="caller"||mode==="fallback"){
 const environment={HOME:base,SEMIO_CAS_ROOT:root,SEMIO_LANGUAGE:"en"};
 const guard={admit:async()=>undefined} as never;
 let fallback=false;
 const relief=await admitBuildDiskV1(environment,{capacityDirectory:base,workspace,guard,partition:()=>initialBinding.facts,mount:()=>partition,
  expectedBytes:0,write:()=>{fallback=true;throw Error("Stop the fixture before real collectors start");}});
 console.log(JSON.stringify({phase:"body",target:judgeDiskV1(initialBinding.facts,0).targetFreeBytes}));
 await relief();
 assert.equal(fallback,mode==="fallback");
 console.log(JSON.stringify({phase:"returned",fallback}));
}else if(mode==="write"){
 assert.equal(handOffDiskReliefV1({wardenDirectory,...initialBinding,targetFreeBytes:Number(extra)}),true);
}else{
 const privateRoot=mkdtempSync(join(base,"dwr-"));
 for(const name of ["ws","cas","warden","alternate"])mkdirSync(join(privateRoot,name));
 const liveDirectory=join(privateRoot,"warden"),physical={...initialBinding,workspace:join(privateRoot,"ws"),root:join(privateRoot,"cas")};
 const scope=diskReliefScopeV1(physical)!;
 const liveQueue=join(liveDirectory,"disk-relief",scope);
 const validate=new Ajv({strict:false}).compile({$defs:schema.$defs,$ref:"#/$defs/ReliefRequest"});
 for(const row of fixture.cases){
  const request={version:1,scope:fixture.scope,targetFreeBytes:fixture.targets.low,...row.change};
  assert.equal(validate(request),row.valid,row.name);
  assert.equal(isDiskReliefRequestV1(request),row.valid,row.name);
 }
 const requested=judgeDiskV1(physical.facts,0);
 assert.equal(requested.action,"collect-background");
 const low=requested.targetFreeBytes,high=low+GIB;
 let rejected=0;
 const refused=(changes:Partial<Parameters<typeof handOffDiskReliefV1>[0]>={})=>{
  assert.equal(handOffDiskReliefV1({wardenDirectory:liveDirectory,...physical,targetFreeBytes:low,...changes}),false);
  rejected++;
 };
 const spawn=(actor:string,args:string[]=[])=>Bun.spawn([process.execPath,import.meta.path,actor,privateRoot,...args],{stdin:"pipe",stdout:"pipe",stderr:"pipe"});
 const actors:ReturnType<typeof spawn>[]=[];
 const owner=async()=>{
  const process=spawn("owner");actors.push(process);
  const reader=process.stdout.getReader(),decoder=new TextDecoder();
  let output="";
  const next=async()=>{
   while(!output.includes("\n")){
    const chunk=await reader.read();
    assert.equal(chunk.done,false,"owner report ended before a complete line");
    output+=decoder.decode(chunk.value,{stream:true});
   }
   const end=output.indexOf("\n"),line=output.slice(0,end);
   output=output.slice(end+1);
   return JSON.parse(line);
  };
  return{process,next,initial:await next(),send:async(command:string)=>{process.stdin.write(command+"\n");await process.stdin.flush();}};
 };
 let observed=0;
 try{
  refused();
  const first=await owner();
  assert.equal(first.initial.gc,"idle");
  const foreign={...physical,workspace:join(privateRoot,"alternate")};
  const foreignScope=diskReliefScopeV1(foreign)!;
  assert.ok(enableDiskReliefV1(liveDirectory,foreignScope));
  const foreignQueue=join(liveDirectory,"disk-relief",foreignScope);
  const foreignPath=join(foreignQueue,"00000000000000000000000000000000.json");
  writeFileSync(foreignPath,JSON.stringify({version:1,scope:foreignScope,targetFreeBytes:high}));

  refused({workspace:join(privateRoot,"alternate")});
  refused({facts:{...physical.facts,partition:"/other"}});
  refused({facts:{...physical.facts,totalBytes:totalBytes+1}});
  refused({targetFreeBytes:totalBytes});
  const cancelled=AbortSignal.abort();
  refused({signal:cancelled});
  await first.send("observe");assert.equal((await first.next()).mode,"observe");refused();
  await first.send("disable");assert.equal((await first.next()).enabled,false);refused();
  await first.send("enforce");assert.equal((await first.next()).mode,"enforce");
  renameSync(liveQueue,liveQueue+".held");mkdirSync(liveQueue);
  try{rmSync(liveQueue,{recursive:true});writeFileSync(liveQueue,"obstruction");refused();}
  finally{rmSync(liveQueue,{force:true});renameSync(liveQueue+".held",liveQueue);}
  const verifyCaller=async(actor:"caller"|"fallback")=>{
   const child=spawn(actor);actors.push(child);
   const terminal=await new Response(child.stdout).text();
   assert.equal(await child.exited,0,await new Response(child.stderr).text());
   assert.deepEqual(terminal.trim().split("\n").map(line=>JSON.parse(line)),
    [{phase:"body",target:low},{phase:"returned",fallback:actor==="fallback"}]);
  };
  await first.send("observe");assert.equal((await first.next()).mode,"observe");
  await verifyCaller("fallback");assert.deepEqual(readdirSync(liveQueue),[]);
  await first.send("enforce");assert.equal((await first.next()).mode,"enforce");
  await verifyCaller("caller");
  assert.equal(readdirSync(liveQueue).length,1);
  const writers=[low,high].map(target=>spawn("write",[String(target)]));actors.push(...writers);
  await first.send("tick");assert.equal((await first.next()).gc,"running");
  for(const writer of writers)assert.equal(await writer.exited,0,await new Response(writer.stderr).text());
  const values=readdirSync(liveQueue).map(name=>JSON.parse(readFileSync(join(liveQueue,name),"utf8")));
  const oracle=new Database(":memory:");
  try{
   const expected=oracle.query("SELECT MAX(json_extract(value, '$.targetFreeBytes')) AS target FROM json_each(?1)")
    .get(JSON.stringify(values)) as {target:number};
   assert.equal(expected.target,high);
   assert.equal(pendingDiskReliefV1(liveDirectory,scope,physical.facts,totalBytes),expected.target);
  }finally{oracle.close();}
  await first.send("exit");assert.equal(await first.process.exited,0);
  refused();
  assert.equal(readdirSync(liveQueue).length,3);
  const second=await owner();
  observed=second.initial.runs;
  assert.equal(second.initial.gc,"running");
  assert.equal(observed,1);
  await second.send("finish");
  assert.equal((await second.next()).gc,"idle");
  assert.deepEqual(readdirSync(liveQueue),[]);
  assert.deepEqual(readdirSync(foreignQueue),["00000000000000000000000000000000.json"]);
  await second.send("exit");assert.equal(await second.process.exited,0);
 }finally{
  await Promise.all(actors.map(async actor=>{if(actor.exitCode===null){actor.kill();await actor.exited;}}));
  rmSync(privateRoot,{recursive:true,force:true});
 }
 console.log(JSON.stringify({schemaCases:fixture.cases.length,recoveredAfterRestart:observed,callerRetiredBeforeCollection:true,rejectedAuthorityCases:rejected}));
}
