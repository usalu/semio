import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,watch as watchTree,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {basename,dirname,join} from "node:path";
import {testPythonV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {createWatchSupervisorV1} from "../../🏡️resident/🔭️watch/🟨️.mjs";
import {createWatchCanaryV1,formatWatchResubscribedV1,WATCH_LIVENESS_POLICY_V1,type WatchListenerV1,type WatchPortV1} from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {observeActivationReceipts,publishActivationReceipt} from "../../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import {startNativeSourceWatchV1} from "../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/👁️watch/📋️plan/🟦️.ts";

/** 🤫️ A watcher port over an event service that a restart silences: streams opened before it stay open and never deliver again. */
function world(){
 let service=0;const streams=new Set<{path:string;service:number;listener:WatchListenerV1}>(),log:string[]=[];
 const watch:WatchPortV1=(path,_options,listener)=>{const stream={path,service,listener};streams.add(stream);log.push("open "+basename(path));return{close:()=>{if(streams.delete(stream))log.push("close "+basename(path));},on:()=>undefined};};
 const touch=(file:string):void=>{for(const stream of [...streams])if(stream.service===service&&stream.path===dirname(file))stream.listener("change",basename(file));};
 return{watch,touch,log,restart:()=>{service++;},open:()=>streams.size};
}
function clock(){
 let now=0,tick:(()=>void)|undefined;
 return{now:()=>now,schedule:(run:()=>void)=>{tick=run;return()=>{tick=undefined;};},running:()=>tick!==undefined,advance:async(to:number,step:number,each?:(at:number)=>void)=>{while(now<to){now+=step;each?.(now);tick?.();await new Promise(resolve=>setImmediate(resolve));}}};
}

const python=testPythonV1(),oracle=python===null?null:Bun.spawnSync([python,join(import.meta.dirname,"🐍️.py"),join(import.meta.dirname,"🧫️fixtures","🔣️.json")]).stdout.toString().trim().split("\n").map(line=>JSON.parse(line) as [string,number[]]);

test("the schema declares the probe policy of the fixture and both languages",()=>{
 expect({...WATCH_LIVENESS_POLICY_V1}).toEqual(fixture.policy);
 expect(formatWatchResubscribedV1("en",2)).toContain("2 probes");
 expect(formatWatchResubscribedV1("de",2)).toContain("2 Sonden");
});

for(const row of fixture.rows)test(`a silently dead stream is replaced: ${row.name}, alike with the Python oracle`,async()=>{
 const service=world(),time=clock(),resubscribed:number[]=[],events:string[]=[];
 const canary=createWatchCanaryV1({watch:service.watch,touch:service.touch,directory:()=>"/canary",policy:fixture.policy,now:time.now,schedule:time.schedule,report:()=>resubscribed.push(time.now())});
 let caught=0;
 const live=canary.watch("/tree",{recursive:true},(_event,name)=>events.push(String(name)),{resubscribed:()=>{caught++;}});
 if(row.deaths.includes(0))service.restart();
 await time.advance(row.endMs,fixture.policy.tickMs,at=>{if(row.deaths.includes(at))service.restart();});
 expect(resubscribed).toEqual(row.resubscribedMs);
 expect(caught).toBe(row.resubscribedMs.length);
 if(oracle!==null)expect(oracle).toContainEqual([row.name,row.resubscribedMs]);
 service.touch("/tree/file");
 expect(events).toEqual(["file"]);
 live.close();
 expect(service.open()).toBe(0);
 expect(time.running()).toBe(false);
});

test("every stream of the process closes before any opens again, and a closed watch stays closed",async()=>{
 const service=world(),time=clock(),canary=createWatchCanaryV1({watch:service.watch,touch:service.touch,directory:()=>"/canary",policy:fixture.policy,now:time.now,schedule:time.schedule,report:()=>undefined});
 const first=canary.watch("/first",{},()=>undefined),second=canary.watch("/second",{},()=>undefined),gone=canary.watch("/gone",{},()=>undefined);
 gone.close();service.log.length=0;service.restart();
 await time.advance(11000,1000);
 await canary.settled();
 expect(service.log).toEqual(["close first","close second","close canary","open canary","open first","open second"]);
 first.close();second.close();
 expect(service.open()).toBe(0);
});

test("a watch that cannot be opened again reports its error instead of staying silent",async()=>{
 const service=world(),time=clock(),errors:unknown[]=[];let refuse=false;
 const canary=createWatchCanaryV1({watch:(path,options,listener)=>{if(refuse&&path==="/tree")throw Error("gone");return service.watch(path,options,listener);},touch:service.touch,directory:()=>"/canary",policy:fixture.policy,now:time.now,schedule:time.schedule,report:()=>undefined});
 const live=canary.watch("/tree",{},()=>undefined).on("error",error=>errors.push(error));
 refuse=true;service.restart();
 await time.advance(11000,1000);
 await canary.settled();
 expect(errors.map(String)).toEqual(["Error: gone"]);
 live.close();
});

test("the real file system watcher answers the canary and is never taken for dead",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"watch-liveness-")),resubscribed:number[]=[],events:string[]=[];
 const canary=createWatchCanaryV1({policy:{tickMs:25,graceMs:1000,liveEveryMs:100,provingEveryMs:50,deadMisses:2},report:misses=>resubscribed.push(misses)});
 const live=canary.watch(directory,{},(_event,name)=>events.push(String(name)));
 try{
  await new Promise(resolve=>setTimeout(resolve,1500));
  writeFileSync(join(directory,"file"),"x");
  for(let turn=0;turn<200&&!events.includes("file");turn++)await new Promise(resolve=>setTimeout(resolve,10));
  expect(events).toContain("file");
  expect(resubscribed).toEqual([]);
 }finally{live.close();rmSync(directory,{recursive:true,force:true});}
});

test("the watch supervisor replaces a portable stream that no longer answers its fence",async()=>{
 const root=mkdtempSync(join(tmpdir(),"watch-supervisor-")),time=clock(),lost:string[]=[],logged:string[]=[];
 let service=0;
 const watchImpl=((path:string,options:object,listener:(event:string,name:string)=>void)=>{const opened=service;return watchTree(path,options,(event,name)=>{if(opened===service)listener(event,String(name));});}) as typeof watchTree;
 mkdirSync(join(root,".fence"));
 const supervisor=createWatchSupervisorV1({root,policy:{fenceTimeoutMilliseconds:200,watcherLatencyMilliseconds:5},filter:{excluded:()=>false},backend:"portable",fenceDirectory:".fence",instance:"t",onBatch:async()=>{},onLost:(_scope,reason)=>{lost.push(reason);},log:kind=>logged.push(kind),watchImpl,liveness:{policy:fixture.policy,now:time.now,schedule:time.schedule}});
 try{
  await supervisor.start();
  service++;
  for(let at=1;at<=20&&!lost.includes("watcher-deaf");at++){await time.advance(at*1000,1000);await new Promise(resolve=>setTimeout(resolve,250));}
  await supervisor.drained();
  expect(lost).toContain("watcher-deaf");
  expect(logged).toContain("watch-deaf");
  expect((await supervisor.fence()).ok).toBe(true);
 }finally{await supervisor.stop();rmSync(root,{recursive:true,force:true});}
},10000);

test("activation receipts are read again after the stream was replaced",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"watch-activation-")),service=world(),time=clock(),seen:unknown[]=[],errors:unknown[]=[];
 const canary=createWatchCanaryV1({watch:service.watch,touch:service.touch,directory:()=>"/canary",policy:fixture.policy,now:time.now,schedule:time.schedule,report:()=>undefined});
 publishActivationReceipt(directory,{schema:"semio.dev.activation/v1",variant:"web",profile:"prototype",plugins:[]});
 const observer=observeActivationReceipts(directory,receipt=>seen.push(receipt),error=>errors.push(error),canary);
 try{
  const before=service.log.filter(line=>line==="open "+basename(directory)).length;
  service.restart();
  publishActivationReceipt(directory,{schema:"semio.dev.activation/v1",variant:"web",profile:"prototype",plugins:[{pluginId:"a",artifactSha256:"0".repeat(64),rebuiltAt:1}]});
  await time.advance(11000,1000);
  await canary.settled();
  expect(seen).toHaveLength(2);
  expect(service.log.filter(line=>line==="open "+basename(directory)).length).toBe(before+1);
  expect(errors).toEqual([]);
 }finally{observer.close();rmSync(directory,{recursive:true,force:true});}
 expect(service.open()).toBe(0);
});

test("the native source watch reports an edit it missed while its streams were dead",async()=>{
 const root=mkdtempSync(join(tmpdir(),"watch-plan-")),service=world(),time=clock(),changed:string[]=[];
 const canary=createWatchCanaryV1({watch:service.watch,touch:service.touch,directory:()=>"/canary",policy:fixture.policy,now:time.now,schedule:time.schedule,report:()=>undefined});
 writeFileSync(join(root,"a.txt"),"one");
 const source=await startNativeSourceWatchV1(root,{schema:"semio.framework.os.plugin.source-watch-plan/v1",includes:["*.txt"],excludes:[],files:[]},path=>changed.push(path),{canary});
 try{
  writeFileSync(join(root,"a.txt"),"two");
  service.restart();
  await time.advance(11000,1000);
  await canary.settled();
  for(let turn=0;turn<200&&!changed.length;turn++)await new Promise(resolve=>setTimeout(resolve,10));
  expect(changed).toEqual(["a.txt"]);
 }finally{await source.close();rmSync(root,{recursive:true,force:true});}
 expect(service.open()).toBe(0);
});
