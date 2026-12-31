import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {createReadyMemoryMirrorV1,READY_POLICY_V1 as P} from "../🟦️.ts";
import {PUBLISHED_GRANTS_FILE_V1,createPublishedGrantsSourceV1,publishedGrantsProblemsV1,type PublishedGrantsV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🏆️published-grants/🟦️.ts";
import {PUBLISHED_WAITERS_FILE_V1,createPublishedWaitersSourceV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/⏳️published-waiters/🟦️.ts";
import warden from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../../🌡️host-capacity/🎛️control/🟦️.ts";

/** 🏆️ Contract: the readiness mirror that writes `memory.json` writes `grants.json` beside it at the same moment, from the last record of a source it refreshes without waiting for it; `memory.json` stays exactly what an older reader validates; a failing or absent source changes nothing; the worker that does not know the file never reads it. */
const NOW=1_800_000_000_000;
const host={version:1,atMs:NOW,platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:7000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:2,openFiles:null,openFilesMaximum:null,attachedImages:null,compressedMegabytes:0} as never;
const grant=(id:string,reserved:number)=>({id,operation:"remote-execution",label:"fleet:test-file",priority:"lent",jobs:1,cpu:1,reservedMegabytes:reserved,admittedAtMs:NOW-30_000,observedMegabytes:100,pid:process.pid,startMs:1,bootAtMs:0,retainReservation:true}) as never;
const state=JSON.parse(readFileSync(join(import.meta.dir,"memory-fixture.json"),"utf8"));

test("grants.json is written beside memory.json from the refreshed source, memory.json is unchanged for an older reader",async()=>{
 const files=new Map<string,string>();let clock=NOW,refreshes=0,fail=false;
 const source=createPublishedGrantsSourceV1({origin:"w1",policy:BUILD_HOST_CAPACITY_POLICY_V1,now:()=>clock,view:async()=>{refreshes++;if(fail)throw Error("ledger unreadable");return {host,grants:[grant("a",3072),grant("b",768)]};}});
 const mirror=createReadyMemoryMirrorV1({store:"/store",origin:"w1",now:()=>clock,ensure:()=>undefined,current:at=>({...state,atMs:at}) as never,write:(file,text)=>{files.set(file,text);},grants:source});
 expect(mirror.tick()).toBe(true);
 expect([...files.keys()]).toEqual(["/store/v1/origins/w1/"+P.memoryMirrorName]);
 await source.refresh();
 clock+=P.memoryMirrorMilliseconds;expect(mirror.tick()).toBe(true);
 const grants=JSON.parse(files.get("/store/v1/origins/w1/"+PUBLISHED_GRANTS_FILE_V1)!) as PublishedGrantsV1;
 expect(grants).toMatchObject({version:1,origin:"w1",count:2,top:[{operation:"remote-execution",label:"fleet:test-file",priority:"lent"},{}]});
 expect(publishedGrantsProblemsV1(grants)).toEqual([]);
 expect(validateJsonSchemaSubset({definitions:warden.definitions,$ref:"#/definitions/Mirror"} as never,JSON.parse(files.get("/store/v1/origins/w1/"+P.memoryMirrorName)!))).toEqual([]);
 expect(refreshes).toBe(2);
 fail=true;clock+=P.memoryMirrorMilliseconds;await source.refresh().catch(()=>undefined);
 expect(mirror.tick()).toBe(true);
 expect(JSON.parse(files.get("/store/v1/origins/w1/"+PUBLISHED_GRANTS_FILE_V1)!).count).toBe(2);
});

test("without a source nothing else is written; a throwing writer for grants.json never loses memory.json; refreshes are joined and never awaited by the tick",async()=>{
 const files=new Map<string,string>();
 const plain=createReadyMemoryMirrorV1({store:"/store",origin:"w1",now:()=>NOW,ensure:()=>undefined,current:at=>({...state,atMs:at}) as never,write:(file,text)=>{files.set(file,text);}});
 expect(plain.tick()).toBe(true);expect([...files.keys()].length).toBe(1);
 let release:()=>void=()=>undefined,started=0;
 const slow=createPublishedGrantsSourceV1({origin:"w1",policy:BUILD_HOST_CAPACITY_POLICY_V1,now:()=>NOW,view:()=>{started++;return new Promise(done=>{release=()=>done({host,grants:[grant("a",1000)]});});}});
 const first=slow.refresh(),second=slow.refresh();
 expect(second).toBe(first);expect(started).toBe(1);expect(slow.latest()).toBeUndefined();
 release();await first;expect(slow.latest()?.count).toBe(1);
 const guarded=createReadyMemoryMirrorV1({store:"/store",origin:"w1",now:()=>NOW,ensure:()=>undefined,current:at=>({...state,atMs:at}) as never,write:file=>{if(file.endsWith(PUBLISHED_GRANTS_FILE_V1))throw Error("disk");files.set(file,"x");},grants:slow});
 expect(guarded.tick()).toBe(true);
});

test("waiters.json is written beside the others from its own source, and a writer that fails for it costs neither memory.json nor grants.json",async()=>{
 const waiting={request:{id:"w",operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:512,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:NOW-60_000,pid:7,startMs:1} as never;
 for(const failing of [false,true]){
  const files=new Map<string,string>();let clock=NOW,views=0;
  const grants=createPublishedGrantsSourceV1({origin:"w1",policy:BUILD_HOST_CAPACITY_POLICY_V1,now:()=>clock,view:async()=>({host,grants:[grant("a",1000)]})}),waiters=createPublishedWaitersSourceV1({origin:"w1",policy:BUILD_HOST_CAPACITY_POLICY_V1,footprint:null,now:()=>clock,view:async()=>{views++;return{host,grants:[],waiters:[waiting]};},rows:async()=>[{pid:7,ppid:2,name:"bun",kilobytes:102400},{pid:2,ppid:1,name:"zsh",kilobytes:1}]});
  const mirror=createReadyMemoryMirrorV1({store:"/store",origin:"w1",now:()=>clock,ensure:()=>undefined,current:at=>({...state,atMs:at}) as never,write:(file,text)=>{if(failing&&file.endsWith(PUBLISHED_WAITERS_FILE_V1))throw Error("disk full");files.set(file,text);},grants,waiters});
  expect(mirror.tick()).toBe(true);expect(views).toBe(1);await Promise.all([grants.refresh(),waiters.refresh()]);
  clock+=P.memoryMirrorMilliseconds;expect(mirror.tick()).toBe(true);
  expect(files.has("/store/v1/origins/w1/"+PUBLISHED_GRANTS_FILE_V1)).toBe(true);expect(files.has("/store/v1/origins/w1/"+P.memoryMirrorName)).toBe(true);
  if(failing)expect(files.has("/store/v1/origins/w1/"+PUBLISHED_WAITERS_FILE_V1)).toBe(false);
  else expect(JSON.parse(files.get("/store/v1/origins/w1/"+PUBLISHED_WAITERS_FILE_V1)!)).toMatchObject({count:1,wantedMegabytes:512,programs:1,heldMegabytes:100,longest:[{waitingSeconds:60,callerAlive:true}]});
 }
});
