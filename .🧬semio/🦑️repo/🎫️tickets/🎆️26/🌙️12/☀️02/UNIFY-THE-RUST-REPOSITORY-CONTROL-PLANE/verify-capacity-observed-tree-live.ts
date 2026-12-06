/** 🔬 Observe two real simultaneous grants produced by one default process sampler. */
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import {setTimeout as sleep} from "node:timers/promises";
import assert from "node:assert/strict";
import {hostInteractiveReserveMegabytesV1,newHostCapacityIdV1,readHostCapacityPolicyV1,readHostCapacityStatusV1,withHostCapacityV1,type HostGrantV1,type HostSampleV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json" with {type:"json"};
import raw from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};

const [scratch,workspace,binary]=process.argv.slice(2);
const directory=mkdtempSync(join(scratch!,"tw-")),policy=readHostCapacityPolicyV1(raw.hostCapacity);
const ended=Promise.withResolvers<void>(),controller=new AbortController();
const control={signal:controller.signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
const environment={...process.env,LANG:"en_US.UTF-8",[schema.definitions.Protocol.const.directoryEnvironment]:directory};
const ids=[newHostCapacityIdV1(),newHostCapacityIdV1()];
const jobs=ids.map(id=>withHostCapacityV1({directory,policy,control,environment,write:()=>undefined,
 request:{id,operation:"command",priority:"batch",fixedMegabytes:256,perJobMegabytes:0,cpuPerJob:1,minimumJobs:1,preferredJobs:1,retainReservation:true}},()=>ended.promise));
const all=Promise.all(jobs);
void all.catch(()=>undefined);
const timer=setTimeout(()=>controller.abort(Error("live paired grant fixture timed out")),65_000);

function check(source:string,status:{host:HostSampleV1;grants:readonly HostGrantV1[];evaluation:{unmanagedMegabytes?:number;loadRoom:number|null;headroomMegabytes:number}}){
 const selected=status.grants.filter(row=>ids.includes(row.id));
 assert.equal(selected.length,2);
 const [first,second]=selected;
 assert(first?.observedTree&&second?.observedTree, JSON.stringify({source,selected,stats:ids.map(id=>JSON.parse(readFileSync(join(directory,"grants",id+".stats"),"utf8")))}));
 assert.equal(first.pid,process.pid);
 assert.equal(first.pid,second.pid);
 assert.equal(first.startMs,second.startMs);
 assert.equal(first.bootAtMs,second.bootAtMs);
 assert.equal(first.observedTree.scope,second.observedTree.scope);
 const used=status.host.totalMegabytes-status.host.availableMegabytes;
 const readings=selected.map(row=>row.observedMegabytes??0);
 const unique=Math.max(...readings),double=readings[0]!+readings[1]!;
 const floor=hostInteractiveReserveMegabytesV1(policy,status.host);
 assert(unique>0);
 assert.equal(status.evaluation.unmanagedMegabytes,Math.max(floor,used-unique));
 assert.equal(selected.reduce((sum,row)=>sum+row.jobs,0),2);
 assert.equal(selected.reduce((sum,row)=>sum+row.reservedMegabytes,0),512);
 return {source,readings,used,unique,redundant:double-unique,unmanaged:status.evaluation.unmanagedMegabytes,oldUnmanaged:Math.max(floor,used-double),headroom:status.evaluation.headroomMegabytes};
}

try{
 const ready=ids.map(id=>join(directory,"grants",id+".stats"));
 const observed=()=>ready.every(path=>{try{return JSON.parse(readFileSync(path,"utf8")).observedTree!==undefined;}catch{return false;}});
 while(!observed()){
  controller.signal.throwIfAborted();
  await Promise.race([sleep(100),all]);
 }
 const ts=await readHostCapacityStatusV1({directory,policy,control,environment});
 for(const id of ids){
  const row=JSON.parse(readFileSync(join(directory,"grants",id+".json"),"utf8"));
  assert.equal(row.observedTree,undefined);
  assert(JSON.parse(readFileSync(join(directory,"grants",id+".stats"),"utf8")).observedTree);
 }
 const answer=[check("TypeScript gate",ts)];
 if(binary){
  const result=Bun.spawnSync([binary,"--repo",workspace!,"--lang=en","capacity","status","--json"],{env:environment,stdout:"pipe",stderr:"pipe",timeout:20_000});
  assert.equal(result.exitCode,0,result.stderr.toString());
  answer.push(check("Rust public status",JSON.parse(result.stdout.toString())));
 }
 console.log(JSON.stringify(answer));
}finally{
 clearTimeout(timer);
 ended.resolve();
 controller.abort();
 await Promise.allSettled(jobs);
 rmSync(directory,{recursive:true,force:true});
}
