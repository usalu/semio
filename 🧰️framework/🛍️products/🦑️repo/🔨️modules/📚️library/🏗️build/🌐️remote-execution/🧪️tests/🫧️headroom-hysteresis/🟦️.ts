/** 🫧️ Contract: the headroom a machine reports is a latch, not a reading: a momentary refusal shows only once it lasted, a recovery only once it held, every other refusal at once.
 * @see ../../🌡️load/🫧️hysteresis/🟦️.ts
 * @see ../../🌡️load/🧬️schema/🔣️.json */
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {expect,test} from "bun:test";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {buildRemoteExecutionLoadReportV1,createRemoteExecutionHeadroomSettlerV1,evaluateRemoteExecutionAdmissionV1,settleRemoteExecutionAdmissionV1,type RemoteExecutionAdmissionV1,type RemoteExecutionHeadroomLatchV1,type RemoteExecutionHostViewV1} from "../../🌡️load/🟦️.ts";
import {parseDarwinCountersV1,reduceHostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../🌡️host-capacity/🎛️control/🟦️.ts";
import vectors from "./🔣️.json";

const reading=(name:string):RemoteExecutionAdmissionV1=>name==="admit"?{admit:true}:{admit:false,reason:name as never};
const shown=(admission:RemoteExecutionAdmissionV1):string=>admission.admit?"admit":admission.reason;
const run=(steps:readonly {atMs:number;reading:string}[]):string[]=>{
 let latch:RemoteExecutionHeadroomLatchV1|undefined;
 return steps.map(step=>{const settled=settleRemoteExecutionAdmissionV1(latch,reading(step.reading),step.atMs);latch=settled.latch;return shown(settled.admission);});
};

test("every case reports what the vectors say",()=>{
 for(const row of vectors.cases)expect(run(row.steps),row.name).toEqual(row.steps.map(step=>step.reported));
});

test("every case equals the independent Python oracle",()=>{
 const process=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("../../🌡️load/🧬️schema/🔣️.json",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(process.status,process.stderr).toBe(0);
 expect((JSON.parse(process.stdout) as {cases:string[][]}).cases).toEqual(vectors.cases.map(row=>run(row.steps)));
});

test("the settler keeps the latch in a closure over the clock",()=>{
 let now=0;const settle=createRemoteExecutionHeadroomSettlerV1(()=>now),at=(ms:number,name:string)=>{now=ms;return shown(settle(reading(name)));};
 expect([at(0,"admit"),at(5000,"queue-order"),at(10000,"queue-order"),at(25000,"queue-order"),at(30000,"admit"),at(35000,"admit")]).toEqual(["admit","admit","admit","queue-order","queue-order","admit"]);
});

const view=(over:Partial<RemoteExecutionHostViewV1["host"]>,waiters:RemoteExecutionHostViewV1["waiters"]=[]):RemoteExecutionHostViewV1=>({host:{version:1,atMs:0,platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:7600,pressure:"normal",swapUsedMegabytes:100,swapOutMegabytesPerSecond:0,load:1.5,openFiles:1000,openFilesMaximum:200000,attachedImages:null,...over},grants:[],waiters} as never);
const waiter=(id:string):RemoteExecutionHostViewV1["waiters"][number]=>({request:{id,operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:5120,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:0,pid:process.pid,startMs:0} as never);
const report=(one:RemoteExecutionHostViewV1,nowMs:number,settle?:(value:RemoteExecutionAdmissionV1)=>RemoteExecutionAdmissionV1)=>buildRemoteExecutionLoadReportV1({origin:"g1-m07",identity:{key:"macos-arm64-none",os:"macos",arch:"arm64",toolchain:null,target:null},view:one,worker:{state:"idle",concurrency:10,running:0,sandbox:null,confinement:null,network:null},counters:{unit:{localHit:0,remoteHit:0,miss:0,stored:0},offload:{out:0,refused:0,fellBack:0}} as never,nowMs,...settle?{settle}:{}});

test("an idle 16 GB mini whose local request waits 15 s keeps reporting headroom, and loses it only when the wait lasts",()=>{
 const calm=view({}),waiting=view({},[waiter("a")]);
 expect(evaluateRemoteExecutionAdmissionV1({view:waiting,running:0,concurrency:10,nowMs:0,megabytes:256}).admission).toMatchObject({admit:false,reason:"queue-order"});
 let now=0;const settle=createRemoteExecutionHeadroomSettlerV1(()=>now),next=(one:RemoteExecutionHostViewV1,ms:number)=>{now=ms;return report(one,ms,settle);};
 const raw=[[calm,0],[waiting,5000],[waiting,10000],[calm,15000],[calm,20000]] as const;
 expect(raw.map(([one,ms])=>report(one,ms).headroom)).toEqual([true,false,false,true,true]);
 const latched=[next(calm,0),next(waiting,5000),next(waiting,10000),next(waiting,15000),next(calm,20000),next(calm,25000)].map(row=>row.headroom);
 expect(latched).toEqual([true,true,true,true,true,true]);
 const long=[next(waiting,30000),next(waiting,35000),next(waiting,40000),next(waiting,45000),next(waiting,50000),next(waiting,55000),next(calm,60000),next(calm,65000)];
 expect(long.map(row=>row.headroom)).toEqual([true,true,true,true,false,false,false,true]);
 expect(long[4]!.worker.state).toBe("refusing");
 expect(long[4]!.worker.why?.code).toBe("no-headroom");
 expect(long[7]!.worker.state).toBe("idle");
});

test("a warm 16 GB mac counts its cache and purgeable pages as available, so the machine is not read as starved",()=>{
 const vmStat=`Mach Virtual Memory Statistics: (page size of 16384 bytes)\nPages free:                               30000.\nPages active:                            190000.\nPages inactive:                          260000.\nPages speculative:                        20000.\nPages purgeable:                          40000.\nFile-backed pages:                       250000.\nPages occupied by compressor:             60000.\nSwapins:                                      0.\nSwapouts:                                     0.\n`;
 const counters=parseDarwinCountersV1(vmStat,"total = 1024.00M  used = 300.00M  free = 724.00M  (encrypted)","1");
 const sample=reduceHostSampleV1({memory:BUILD_HOST_CAPACITY_POLICY_V1.memory,pressure:BUILD_HOST_CAPACITY_POLICY_V1.pressure},{platform:"darwin",cores:10,totalMegabytes:16384,atMs:0,load:1.2},counters);
 const freeOnly=Math.floor(30000*16384/1048576);
 expect(freeOnly).toBeLessThan(500);
 expect(sample.availableMegabytes).toBeGreaterThan(5000);
 expect(sample.pressure).toBe("normal");
 const row=report({host:sample,grants:[],waiters:[]} as never,0);
 expect(row.headroom).toBe(true);
 expect(row.freeMegabytes).toBeGreaterThan(256);
});
