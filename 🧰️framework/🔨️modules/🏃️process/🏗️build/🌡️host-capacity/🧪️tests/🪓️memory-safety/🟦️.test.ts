/** 🪓️ Contract: host admission counts compressed and swapped memory as consumed and keeps a machine ceiling (2026-12-06, the host panicked at 138 percent of its memory compressed and swapped): the pressure of a sample equals an independent Python oracle (the panic snapshot is critical), a critical host refuses every request, growth and essential request included, and the sum of all reservations never passes the physical memory minus the floor minus the interactive reserve, with or without earlier grants.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import {reduceHostSampleV1} from "../../📡️sampling/🟦️.ts";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json";

const policy=readHostCapacityPolicyV1((buildPolicy as unknown as {hostCapacity:unknown}).hostCapacity);
const oracle=(()=>{const done=Bun.spawnSync([testPythonV1()??Bun.which("python3")??"python3","-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))]);if(done.exitCode!==0)throw Error(done.stderr.toString());return JSON.parse(done.stdout.toString()) as {pressure:string[];ceiling:number[]};})();
const sampled=(physical:number,counters:(typeof fixture.pressureCases)[number]["counters"],atMs=1000000)=>reduceHostSampleV1(policy as never,{platform:"darwin",cores:16,totalMegabytes:physical,atMs,load:0},{availableBytes:counters.availableBytes,compressedBytes:counters.compressedBytes,constrainedBytes:null,swapUsedBytes:counters.swapUsedBytes,swappedOutBytes:null,pressureLevel:null,stallPercent:null,openFiles:null,openFilesMaximum:null,attachedImages:null} as never);
const request=(id:string,megabytes:number,extra:Record<string,unknown>={})=>({id,operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,...extra}) as never;
const waiter=(id:string,megabytes:number,at:number,extra:Record<string,unknown>={},request_:Record<string,unknown>={}):HostWaiterV1=>({request:request(id,megabytes,request_),arrivedAtMs:1000000-1000+at,pid:1,session:`session${at%4}`,...extra}) as never;
const grant=(id:string,megabytes:number):HostGrantV1=>({id,operation:"run",jobs:1,cpu:1,reservedMegabytes:megabytes,admittedAtMs:0,observedMegabytes:megabytes,priority:"interactive",pid:1,bootAtMs:0,session:"earlier"}) as never;

test("the pressure of every counter set equals the independent oracle, the panic snapshot is critical",()=>{
 fixture.pressureCases.forEach((row,index)=>expect(sampled(row.physicalMegabytes,row.counters).pressure,row.name).toBe(oracle.pressure[index] as never));
 expect(oracle.pressure[0]).toBe("critical");
});

test("a critical host admits nothing: a new request, an essential one, a quiet one and the growth of a running grant all wait",()=>{
 const host:HostSampleV1=sampled(16384,fixture.pressureCases[0]!.counters);
 expect(host.pressure).toBe("critical");
 const ledger=[grant("running0000",2000)],queue=[waiter("new0000000",800,1),waiter("essential0",300,2,{},{essential:true,prerequisite:true}),waiter("quiet00000",200,3,{},{quiet:true}),waiter("running0000",3000,4,{upgrade:true,grow:true},{retainReservation:true})];
 const evaluation=evaluateHostCapacityV1(policy,host,ledger,queue,1000000);
 for(const row of queue)expect(evaluation.decisions.find(decision=>decision.id===row.request.id)!.verdict,row.request.id).toBe("wait");
 expect(evaluation.decisions.every(decision=>decision.verdict==="wait"&&decision.reason==="pressure-critical")).toBe(true);
});

test("the sum of all reservations never passes the machine ceiling, from an empty ledger or beside earlier grants of other sessions",()=>{
 fixture.totals.forEach((total,index)=>{
  const host:HostSampleV1={version:1,atMs:1000000,platform:"darwin",cores:64,totalMegabytes:total,availableMegabytes:total,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null} as never;
  const ceiling=oracle.ceiling[index]!;
  for(const earlier of[0,Math.floor(ceiling/4)]){
   const ledger=earlier>0?[grant("earlier0000",earlier)]:[],queue=Array.from({length:40},(_,at)=>waiter(`request${String(at).padStart(4,"0")}`,Math.max(64,Math.floor(ceiling/5)),at));
   const evaluation=evaluateHostCapacityV1(policy,host,ledger,queue,1000000),admitted=evaluation.decisions.filter(decision=>decision.verdict==="admit").reduce((sum,decision)=>sum+decision.reservedMegabytes,0);
   expect(admitted+earlier,`${total} MB host, ${earlier} MB held`).toBeLessThanOrEqual(ceiling);
  }
 });
});
