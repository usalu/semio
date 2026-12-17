import {expect,test} from "bun:test";
import {EventEmitter} from "node:events";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {PassThrough} from "node:stream";
import {diskToolGuardOfV1,guardDiskToolV1,DiskToolRefusedErrorV1,readAttachedImagesV1,runDiskToolV1,type DiskProbePortsV1} from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const sleep=(milliseconds:number)=>new Promise<void>(done=>setTimeout(done,milliseconds));

function machine(ignoresSigterm:boolean){
 const spawned:string[]=[],signals:string[]=[],live=new Set<number>();let next=40000,concurrent=0,maximum=0;
 const children=new Map<number,EventEmitter&{pid:number;stdout:PassThrough;stderr:PassThrough}>();
 const finish=(pid:number,code:number)=>{const child=children.get(pid);if(child===undefined||!live.delete(pid))return;concurrent--;child.stdout.end();child.emit("close",code);};
 const ports=(directory:string,hang:boolean):DiskProbePortsV1=>({directory,policy:fixture.policy,alive:pid=>live.has(pid)||pid===process.pid,
  spawn:(program,args)=>{
   const pid=next++,child=Object.assign(new EventEmitter(),{pid,stdout:new PassThrough(),stderr:new PassThrough()});
   children.set(pid,child);live.add(pid);spawned.push([program,...args].join(" "));maximum=Math.max(maximum,++concurrent);
   if(!hang)setTimeout(()=>{child.stdout.write("ok\n");finish(pid,0);},1);
   return child as never;
  },
  signal:(pid,signal)=>{signals.push(signal);if(signal==="SIGKILL"||!ignoresSigterm)finish(pid,137);}});
 return {ports,spawned,signals,maximum:()=>maximum};
}

test("N concurrent samplers with a hung disk tool spawn one child, kill it on the timeout and back off afterwards",async()=>{
 const scenario=fixture.hung,directory=mkdtempSync(join(tmpdir(),"disk-probe-")),host=machine(scenario.ignoresSigterm);
 try{
  const hung=host.ports(directory,true),outcomes=await Promise.all(Array.from({length:scenario.samplers},()=>runDiskToolV1(scenario.verb,scenario.program,scenario.args,{},hung).then(()=>"ok",(error:unknown)=>error instanceof DiskToolRefusedErrorV1?error.reason:"other")));
  const reasons:Record<string,number>={};for(const reason of outcomes)reasons[reason]=(reasons[reason]??0)+1;
  expect(reasons).toEqual(scenario.expect.reasons);
  expect(host.spawned.length).toBe(scenario.expect.spawnsDuringStall);
  expect(host.maximum()).toBe(scenario.expect.maximumConcurrentChildren);
  await sleep(fixture.policy.graceMilliseconds*3);
  expect(host.signals).toEqual(scenario.expect.signals);
  const after=await runDiskToolV1(scenario.verb,scenario.program,scenario.args,{},hung).catch((error:DiskToolRefusedErrorV1)=>error.reason);
  expect(after).toBe(scenario.expect.reasonAfterStall);
  expect(host.spawned.length).toBe(scenario.expect.spawnsAfterStall);
  await sleep(fixture.policy.backoffInitialMilliseconds+20);
  expect(await runDiskToolV1(scenario.verb,scenario.program,scenario.args,{},host.ports(directory,false))).toBe(scenario.expect.outputAfterBackoff);
  expect(host.spawned.length).toBe(scenario.expect.spawnsAfterBackoff);
  expect(host.maximum()).toBe(1);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("A child that outlives its owner is killed before the lock is taken over, and a live child is never doubled",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"disk-probe-")),host=machine(false);
 try{
  const ports=host.ports(directory,true),first=runDiskToolV1("diskutil","/usr/sbin/diskutil",["info","/"],{timeoutMilliseconds:5000},ports);
  await sleep(10);
  await expect(runDiskToolV1("diskutil","/usr/sbin/diskutil",["info","/"],{},ports)).rejects.toMatchObject({reason:"busy"});
  expect(host.spawned.length).toBe(1);
  await expect(runDiskToolV1("diskutil","/usr/sbin/diskutil",["info","/"],{timeoutMilliseconds:5000,signal:AbortSignal.abort()},ports)).rejects.toMatchObject({reason:"failed"});
  expect(host.spawned.length).toBe(1);
  first.catch(()=>undefined);
 }finally{await sleep(5);rmSync(directory,{recursive:true,force:true});}
});

test("The attached image count comes from the registry once per host and freshness window, never from hdiutil",async()=>{
 const scenario=fixture.images,directory=mkdtempSync(join(tmpdir(),"disk-probe-"));let clock=1_000_000;const calls:string[]=[];
 const ports:DiskProbePortsV1={directory,policy:fixture.policy,now:()=>clock};
 const ok=async(verb:string,program:string,args:readonly string[])=>{calls.push(verb+" "+program+" "+args.join(" "));return (scenario.registry as Record<string,string>)[args[2]!]!;};
 try{
  expect(await readAttachedImagesV1(ports,ok)).toBe(scenario.expect.count);
  expect(calls.length).toBe(scenario.expect.spawnsFirst);
  expect(calls.every(call=>call.startsWith("ioreg "))).toBe(true);
  expect(await readAttachedImagesV1(ports,ok)).toBe(scenario.expect.count);
  expect(calls.length-scenario.expect.spawnsFirst).toBe(scenario.expect.spawnsWhileFresh);
  const refused=async()=>{throw new DiskToolRefusedErrorV1("ioreg","busy");};
  clock+=fixture.policy.imagesFreshMilliseconds+1;
  expect(await readAttachedImagesV1(ports,refused)).toBe(scenario.expect.staleStands);
  clock+=fixture.policy.imagesStaleMilliseconds;
  expect(await readAttachedImagesV1(ports,refused)).toBe(scenario.expect.tooStale);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("Only the short read and detach verbs are guarded; a guarded body that stalls is aborted, starts the back-off",async()=>{
 expect(diskToolGuardOfV1("/usr/bin/hdiutil",["info","-plist"],fixture.policy)).toEqual({verb:"hdiutil",timeoutMilliseconds:8000});
 expect(diskToolGuardOfV1("/usr/sbin/diskutil",["info","/"],fixture.policy)).toEqual({verb:"diskutil",timeoutMilliseconds:8000});
 expect(diskToolGuardOfV1("/usr/bin/hdiutil",["detach","/dev/disk4"],fixture.policy)?.timeoutMilliseconds).toBe(30000);
 for(const [command,args] of [["/usr/bin/hdiutil",["create","x"]],["/usr/sbin/diskutil",["image","attach","x"]],["/usr/bin/sysctl",["info"]]] as const)expect(diskToolGuardOfV1(command,args,fixture.policy)).toBeUndefined();
 const directory=mkdtempSync(join(tmpdir(),"disk-probe-")),ports:DiskProbePortsV1={directory,policy:fixture.policy};let started=0,release=()=>{};
 try{
  const stuck=(signal:AbortSignal)=>{started++;return new Promise<string>(resolve=>{release=()=>resolve("late");});};
  const outcomes=await Promise.all(Array.from({length:6},()=>guardDiskToolV1("hdiutil",stuck,{waitMilliseconds:0},ports).then(()=>"ok",(error:unknown)=>error instanceof DiskToolRefusedErrorV1?error.reason:"other")));
  expect(started).toBe(1);
  expect(outcomes.filter(reason=>reason==="busy").length).toBe(5);
  await sleep(fixture.policy.timeoutMilliseconds+20);
  release();await sleep(10);
  await expect(guardDiskToolV1("hdiutil",stuck,{waitMilliseconds:0},ports)).rejects.toMatchObject({reason:"backoff"});
  expect(started).toBe(1);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
