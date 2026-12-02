import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import {placementFreeInMillisecondsV1,type PlacementRunV1,type PlacementWorkerV1} from "../../⚖️placement/🟦️.ts";
import {checkoutTestPlatformV1} from "../../../🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts";
import {remoteExecutionLoadSaturatedV1} from "../../../🌡️load/🟦️.ts";
import {remoteExecutionHostPropertiesV1} from "../../../🟦️.ts";

const oracle=(()=>{const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});expect(run.status).toBe(0);return JSON.parse(run.stdout) as Record<string,number|null>;})();
type Row=(typeof fixture.machines)[number];
const value=(row:Row,name:string)=>row.properties.find(text=>text.startsWith(name+"="))!.slice(name.length+1);
const workers:PlacementWorkerV1[]=fixture.machines.map(row=>({id:row.origin,name:row.origin,origin:row.origin,properties:row.properties.map(text=>({name:text.slice(0,text.indexOf("=")),value:text.slice(text.indexOf("=")+1)})),concurrency:row.concurrency,running:row.running,waiting:true,draining:row.draining,refusedUntilMs:0,cooldowns:[],committedMegabytes:0}));
const table={get:(origin:string)=>{
 const row=fixture.machines.find(item=>item.origin===origin);
 if(row===undefined||!row.reported)return undefined;
 const host={load:row.load as number,cores:row.cores as number};
 return {receivedAtMs:0,offloadedIn:0,offloadedOut:0,refused:0,report:{origin,capacity:{cores:row.cores,memoryMegabytes:row.totalMegabytes},pressure:row.pressure,platform:{os:value(row,"OSFamily"),arch:value(row,"Arch"),toolchain:value(row,"semio-toolchain"),target:value(row,"semio-target")},need:{admits:!remoteExecutionLoadSaturatedV1(host),availableMegabytes:row.availableMegabytes,floorMegabytes:row.floorMegabytes,swapOutMegabytesPerSecond:row.swapOutMegabytesPerSecond,warden:null,background:[]}}} as never;
}};
const operation=(need:number)=>({id:"gate",platform:checkoutTestPlatformV1(remoteExecutionHostPropertiesV1("darwin","arm64"),fixture.requester,undefined,"cargo",need),tried:new Set<string>(),requester:fixture.requester,peakMegabytes:need,needClass:"cargo" as const});

test("on the captured fleet the scheduler predicts when a compatible worker frees the room of a gate action, as the independent Python oracle does (and predicts nothing when nobody frees enough soon)",()=>{
 for(const row of fixture.cases){
  const runs=(worker:PlacementWorkerV1):readonly PlacementRunV1[]=>((row.runs as Record<string,readonly {megabytes:number;elapsedMs:number;expectedMs:number|null}[]>)[worker.origin]??[]).map(run=>({...run,expectedMs:run.expectedMs??undefined}));
  expect(placementFreeInMillisecondsV1(operation(fixture.need),workers,table as never,0,runs)??null,row.name).toBe(oracle[row.name]!);
 }
 expect(Object.values(oracle).filter(row=>row===null).length).toBeGreaterThan(2);
 expect(Object.values(oracle).some(row=>typeof row==="number")).toBe(true);
});

test("a gate action without a need class is never predicted, and a draining or cooling worker is never counted",()=>{
 const runs=()=>[{megabytes:9000,elapsedMs:0,expectedMs:1000}];
 expect(placementFreeInMillisecondsV1({...operation(fixture.need),needClass:undefined as never},workers,table as never,0,runs)).toBeUndefined();
 expect(placementFreeInMillisecondsV1(operation(fixture.need),workers.map(worker=>({...worker,draining:true})),table as never,0,runs)).toBeUndefined();
 expect(placementFreeInMillisecondsV1(operation(fixture.need),workers.map(worker=>({...worker,refusedUntilMs:10})),table as never,0,runs)).toBeUndefined();
});
