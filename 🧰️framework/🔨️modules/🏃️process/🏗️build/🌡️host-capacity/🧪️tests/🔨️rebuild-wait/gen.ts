/** 🏭️ Generator of the rebuild-wait vectors: the TypeScript decision of each case, held against the committed `./🔣️.json` (`SEMIO_FIXTURES_UPDATE=1` rewrites it). */
import {fileURLToPath} from "node:url";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import {expectFixtureV1} from "../../../../../🧪️test/🧫️fixture-update/🟦️.ts";
import {hostRebuildCarriesV1,readHostCapacityPolicyV1} from "../../🟦️.ts";
const policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity as never),now=1_000_000_000;
const host=(availableMegabytes:number)=>({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null});
const service=(over:Record<string,unknown>={})=>({id:"servicexx1",operation:"interactive-service",priority:"interactive",jobs:1,cpu:1,reservedMegabytes:4096,admittedAtMs:now-3600000,observedMegabytes:300,pid:900,startMs:1,bootAtMs:0,retainReservation:true,servingSinceMs:now-600000,...over});
const other=(id:string,reserved:number,observed:number)=>({id,operation:"command",priority:"batch",jobs:1,cpu:1,reservedMegabytes:reserved,admittedAtMs:now-3600000,observedMegabytes:observed,pid:901,startMs:1,bootAtMs:0});
const waiter=(id:string,megabytes:number)=>({arrivedAtMs:now-5000,pid:902,startMs:1,request:{id,operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1}});
const cases=[
 {name:"a free host carries the whole reservation again",host:host(24000),grant:service(),ledger:[service()],waiters:[]},
 {name:"a host with the memory only above the serving charge does not",host:host(1500),grant:service(),ledger:[service(),other("busyxxxx1",20000,20000)],waiters:[]},
 {name:"a waiting batch request that fits does not keep a serving interactive service out",host:host(20000),grant:service(),ledger:[service()],waiters:[waiter("waitingx1",3000)]},
 {name:"a service that never served is quoted like any grant",host:host(24000),grant:service({servingSinceMs:undefined}),ledger:[service({servingSinceMs:undefined})],waiters:[]},
 {name:"a starved host under pressure refuses",host:{...host(24000),pressure:"critical"},grant:service(),ledger:[service()],waiters:[]},
].map(row=>JSON.parse(JSON.stringify(row)));
const out={nowMs:now,cases:cases.map(row=>({...row,carries:hostRebuildCarriesV1(policy,row.host,row.grant,row.ledger,row.waiters,now)}))};
console.log(expectFixtureV1(fileURLToPath(new URL("./🔣️.json",import.meta.url)),JSON.stringify(out,null,1)+"\n"));
console.log(out.cases.map(row=>row.name+": "+row.carries).join("\n"));
