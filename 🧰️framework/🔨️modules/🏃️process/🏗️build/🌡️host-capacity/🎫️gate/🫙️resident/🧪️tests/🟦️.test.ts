import {expect,test} from "bun:test";
import {execFileSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts";
import {hostChargeViewV1,type HostGrantV1,type HostSampleV1} from "../../../📏️decision/🟦️.ts";
import {withResidentGrantTreesV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const now=1_000_000;
const oracle=JSON.parse(execFileSync(process.platform==="win32"?"python":"python3",[fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"})) as {resident:number[];unrealized:number[]}[];

vectors.cases.forEach((row,index)=>test(row.name,()=>{
 const grants=row.grants.map((grant,at)=>({id:`grant-${at}-row`,operation:"command",jobs:1,cpu:1,reservedMegabytes:grant.bookedMegabytes,admittedAtMs:now-120_000,retainReservation:true,observedMegabytes:grant.measuredMegabytes,pid:grant.pid,startMs:at+1,bootAtMs:0}) as HostGrantV1);
 const read=withResidentGrantTreesV1(grants,{table:()=>row.processes.map(each=>({pid:each.pid,parent:each.parent,rssKilobytes:each.megabytes*1024})),same:grant=>row.grants[grant.startMs!-1]!.same});
 const host={version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:row.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1} as HostSampleV1;
 const view=hostChargeViewV1(BUILD_HOST_CAPACITY_POLICY_V1,host,read,now);
 expect(read.map(grant=>grant.residentMegabytes??0)).toEqual(row.resident);
 expect(oracle[index]!.resident).toEqual(row.resident);
 expect(read.map(grant=>view.unrealizedOf(grant))).toEqual(oracle[index]!.unrealized);
}));

test("without a process table every grant keeps its whole booking",()=>{
 const grants=[{id:"grant-row-none",operation:"command",jobs:1,cpu:1,reservedMegabytes:2048,admittedAtMs:now,observedMegabytes:null,pid:1234,startMs:1,bootAtMs:0} as HostGrantV1];
 expect(withResidentGrantTreesV1(grants,{table:()=>undefined,same:()=>true})).toEqual(grants);
});
