import {expect,test} from "bun:test";
import {placementIdleCountV1,type PlacementOperationV1,type PlacementWorkerV1,type RemoteExecutionLoadEntryV1} from "../../⚖️placement/🟦️.ts";
import {placementStandingPinClauseV1,placementStandingV1} from "../../⚖️placement/🗣️standing/🟦️.ts";

/** 🧪️ Contract: a decline of an action pinned to one worker names the one predicate that excluded the pinned worker, counted by the very predicate that decides (the standing and the idle count agree on headroom), and a worker of an older generation is typed apart from one that is short of memory. */
const properties=(origin:string)=>[{name:"Arch",value:"arm64"},{name:"OSFamily",value:"macos"},{name:"semio-pin",value:origin},{name:"semio-operation",value:"test"}];
const worker=(origin:string):PlacementWorkerV1=>({id:origin,name:origin,origin,properties:properties(origin),concurrency:10,running:0,waiting:true,draining:false,refusedUntilMs:0});
const entry=(origin:string,freeMegabytes:number,available:number|undefined):RemoteExecutionLoadEntryV1=>({receivedAtMs:0,offloadedIn:0,offloadedOut:0,refused:0,report:{version:1,origin,freeMegabytes,pressure:"normal",headroom:true,running:0,queued:0,load:1,capacity:{cores:10,memoryMegabytes:16384},...available===undefined?{}:{need:{availableMegabytes:available,floorMegabytes:0,admits:true}}} as never});
const operation=(pin:string,peak:number):PlacementOperationV1=>({id:"x",platform:[...properties(pin).filter(row=>row.name!=="Arch"&&row.name!=="OSFamily")],tried:new Set(),requester:"server",peakMegabytes:peak});
const table=(rows:readonly RemoteExecutionLoadEntryV1[])=>({get:(origin:string)=>rows.find(row=>row.report.origin===origin)});

test("the pinned worker's ledger is short of the declared peak: memory with both numbers",()=>{
 const rows=[entry("m15",2531,7315),entry("m02",3721,9173)],workers=[worker("m15"),worker("m02")],op=operation("m15",3072);
 const standing=placementStandingV1(op,workers,table(rows),0);
 expect(placementStandingPinClauseV1(standing)).toBe("m15 excluded by memory: 2531 of 3072 MB");
 expect(standing.headroom).toBe(placementIdleCountV1(op,workers,table(rows),0).headroom);
 expect(standing.fit).toBe(1);
});

test("a worker of an older generation that reports no physical memory is typed generation, not memory",()=>{
 const rows=[entry("m21",4000,undefined)],workers=[worker("m21")],op=operation("m21",3072);
 const standing=placementStandingV1(op,workers,table(rows),0);
 expect(placementStandingPinClauseV1(standing)).toBe("m21 excluded by generation");
 expect(standing.headroom).toBe(placementIdleCountV1(op,workers,table(rows),0).headroom);
 expect(standing.headroom).toBe(0);
});

test("physical memory above the reserve below the peak is typed physical",()=>{
 const rows=[entry("m03",5000,2000)],standing=placementStandingV1(operation("m03",3072),[worker("m03")],table(rows),0);
 expect(placementStandingPinClauseV1(standing)).toBe("m03 excluded by physical: 976 of 3072 MB");
});

test("a pin without a registered worker is absent, an open pinned worker has no clause, an unpinned action has none",()=>{
 const rows=[entry("m02",3721,9173)];
 expect(placementStandingPinClauseV1(placementStandingV1(operation("m07",3072),[worker("m02")],table(rows),0))).toBe("m07 excluded by absent");
 expect(placementStandingPinClauseV1(placementStandingV1(operation("m02",3072),[worker("m02")],table(rows),0))).toBeUndefined();
 expect(placementStandingPinClauseV1(placementStandingV1({...operation("m02",3072),platform:[]},[worker("m02")],table(rows),0))).toBeUndefined();
});
