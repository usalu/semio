import {expect,test} from "bun:test";
import {mkdtempSync,mkdirSync,rmSync,readFileSync,readdirSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import schema from "../../../🧬️schema/🔣️.json" with {type:"json"};
import build from "../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import {readHostCapacityPolicyV1} from "../../../📏️decision/🟦️.ts";
import {readHostCapacityStatusV1,writeJson} from "../🟦️.ts";
import bytesFixture from "./record-bytes.json" with {type:"json"};
import fixture from "./roster.json" with {type:"json"};
import wardenFreshness from "./warden-freshness.json" with {type:"json"};
import {hostWardenStateFreshV1,HOST_WARDEN_POLICY_V1} from "../../../🛡️warden/🟦️.ts";

test("Warden publication uses the inclusive clock window",()=>{
 for(const row of wardenFreshness){
  expect(hostWardenStateFreshV1(row.publishedAtMs??NaN,row.nowMs,HOST_WARDEN_POLICY_V1.staleMilliseconds),row.name).toBe(row.fresh);
 }
});


const executable=process.env.SEMIO_NATIVE_CAPACITY_CLI,output=process.env.SEMIO_NATIVE_CAPACITY_FIXTURES;
const policy=readHostCapacityPolicyV1(build.hostCapacity),root=resolve(process.cwd());
const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined};
const env={...process.env,SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:"",SEMIO_HOST_CAPACITY_CORES:""};
function probe(directory:string){
 const arguments_=[executable!,schema.definitions.StatusReader.const.argument,root];
 const result=Bun.spawnSync(arguments_,{env:{...env,SEMIO_HOST_CAPACITY_DIRECTORY:directory},stdout:"pipe",stderr:"pipe"});
 expect(result.exitCode,result.stderr.toString()).toBe(0);
 return JSON.parse(result.stdout.toString());
}
function snapshot(path:string):unknown{
 return Object.fromEntries(readdirSync(path).sort().map(name=>{
  const child=join(path,name),facts=statSync(child);
  return [name,facts.isDirectory()?snapshot(child):[facts.mtimeMs,readFileSync(child).toString("base64")]];
 }));
}

test.skipIf(!executable||!output)("both machine observers read the same physical roster without writing it",async()=>{
 const directory=mkdtempSync(join(output!,"roster-")),now=Date.now();
 mkdirSync(join(directory,"grants"));mkdirSync(join(directory,"queue"));
 const write=(name:string,value:unknown)=>writeFileSync(join(directory,name),JSON.stringify(value));
 const admittedAtMs=now-1800,bootAtMs=fixture.bootAtMs,owner={...fixture.owner,pid:process.pid,admittedAtMs,bootAtMs};
 write("sample.json",{host:{...fixture.sample,atMs:now},swappedOutMegabytes:0});
 write("boot.json",{bootAtMs,uptimeMs:0});
 write(`grants/${owner.id}.json`,owner);
 write(`grants/${owner.id}.format`,{format:schema.definitions.Protocol.const.grantFormat});
 write(`grants/${owner.id}.stats`,fixture.stats);
 write(`grants/${fixture.foreign.id}.json`,{...owner,id:fixture.foreign.id,reservedMegabytes:fixture.foreign.reservedMegabytes});
 write(`grants/${fixture.foreign.id}.format`,{format:fixture.foreign.format});
 write(`grants/${fixture.missingFormat.id}.json`,fixture.missingFormat);
 write(`grants/${fixture.stale.id}.json`,{...owner,id:fixture.stale.id});
 write(`grants/${fixture.stale.id}.format`,{format:schema.definitions.Protocol.const.grantFormat});
 const old=(name:string,age:number)=>utimesSync(join(directory,name),(now-age)/1000,(now-age)/1000);
 old(`grants/${fixture.stale.id}.json`,fixture.stale.ageMilliseconds);
 write(`queue/${fixture.request.id}.json`,{pid:process.pid,arrivedAtMs:admittedAtMs,request:fixture.request});
 write("queue/waiter-stale.json",{pid:process.pid,arrivedAtMs:admittedAtMs,request:{...fixture.request,id:"waiter-stale"}});
 old("queue/waiter-stale.json",fixture.waiterStaleMilliseconds);
 write("top-marks.json",{marks:[{target:fixture.request.id,atMs:now}]});
 const before=snapshot(directory),native=probe(directory);
 const oracle=await readHostCapacityStatusV1({directory,policy,control:control as never,environment:env,now:()=>now});
 expect(native).toEqual(JSON.parse(JSON.stringify(oracle)));
 expect(native.grants.map((row:{id:string})=>row.id).sort()).toEqual([fixture.foreign.id,owner.id,fixture.missingFormat.id]);
 expect(native.grants.find((row:{id:string})=>row.id===owner.id).peakMegabytes).toBe(fixture.stats.peakMegabytes);
 expect(native.waiters.map((row:{request:{priority:string}})=>row.request.priority)).toEqual(["top"]);
 expect(snapshot(directory)).toEqual(before);
});

test.skipIf(!executable||!output)("physical host facts are sampled without establishing a gate",async()=>{
 const base=mkdtempSync(join(output!,"read-")),directory=join(base,"missing");
 const actual=probe(directory);
 const oracle=await readHostCapacityStatusV1({directory,policy,control:control as never,environment:env});
 for(const field of ["version","platform","cores","totalMegabytes","openFilesMaximum"] as const)expect(actual.host[field],field).toBe(oracle.host[field]);
 expect(actual.host.availableMegabytes).toBeGreaterThanOrEqual(0);
 expect(actual.host.availableMegabytes).toBeLessThanOrEqual(actual.host.totalMegabytes);
 expect(actual.grants).toEqual([]);expect(actual.waiters).toEqual([]);
 expect(readdirSync(base)).toEqual([]);
});

test("gate publications enforce the encoded byte limit and preserve the last complete row",()=>{
 const dir=mkdtempSync(join(tmpdir(),"capacity-bytes-")),target=join(dir,"row.json");
 const maximum=schema.definitions.Protocol.const.maximumFileBytes;
 try{
  for(const character of bytesFixture.characters){
   const width=new TextEncoder().encode(character).length;
   for(const boundary of bytesFixture.sizes){
    const size=maximum+Number(boundary==="limit+1"),payload=size-2;
    const value=character.repeat(Math.floor(payload/width))+"a".repeat(payload%width);
    expect(new TextEncoder().encode(JSON.stringify(value)).length).toBe(size);
    if(size===maximum){writeJson(target,value);expect(statSync(target).size).toBe(maximum);}
    else{const before=readFileSync(target);expect(()=>writeJson(target,value)).toThrow();expect(readFileSync(target).equals(before)).toBe(true);}
    expect(readdirSync(dir)).toEqual(["row.json"]);
   }
  }
 }finally{rmSync(dir,{recursive:true,force:true});}
});
