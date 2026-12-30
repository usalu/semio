import {expect,test} from "bun:test";
import {hostFloorMegabytesV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../🌡️host-capacity/🎛️control/🟦️.ts";
import {buildRemoteExecutionLoadReportV1,type RemoteExecutionHostViewV1,type RemoteExecutionWorkerStateV1} from "../../🌡️load/🟦️.ts";

const NOW=Date.now(),FLOOR=hostFloorMegabytesV1(BUILD_HOST_CAPACITY_POLICY_V1,{totalMegabytes:16384}),identity={key:"macos-arm64-none",os:"macos",arch:"arm64",toolchain:null,target:null};
const host=(available:number,load:number|null=null)=>({version:1,atMs:NOW,platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:available,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load,openFiles:1000,openFilesMaximum:200000,attachedImages:null});
const grant=(megabytes:number)=>({id:"grant",operation:"build",jobs:1,cpu:0,reservedMegabytes:megabytes,admittedAtMs:NOW-3_600_000,observedMegabytes:megabytes,pid:1,bootAtMs:0});
const local=(megabytes:number)=>({request:{id:"local",operation:"test",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:NOW-1000,pid:1});
const worker=(state:RemoteExecutionWorkerStateV1["state"],running:number=0):RemoteExecutionWorkerStateV1=>({state,concurrency:4,running,sandbox:"isolated-root",confinement:"none",network:"unenforced"});
const report=(view:unknown,state:RemoteExecutionWorkerStateV1)=>buildRemoteExecutionLoadReportV1({origin:"g1-m03",identity,view:view as RemoteExecutionHostViewV1,worker:state,counters:{unit:{localHit:0,remoteHit:0,miss:0,stored:0},offload:{out:0,refused:0,fellBack:0}},nowMs:NOW});

test("The refusing flag is read from a fresh admission at every report: a worker that still says refusing on a host with room is idle or busy again, a refusal for another cause is kept",()=>{
 const calm={host:host(9000),grants:[],waiters:[]};
 expect(report(calm,worker("refusing")).worker).toMatchObject({state:"idle"});
 expect(report(calm,worker("refusing",2)).worker).toMatchObject({state:"busy"});
 expect(report(calm,worker("refusing")).worker.why).toBeUndefined();
 const disk={...worker("refusing"),why:{code:"disk-full" as const,en:"disk",de:"Platte"}};
 expect(report(calm,disk).worker).toMatchObject({state:"refusing",why:{code:"disk-full"}});
});

test("A refusal for memory says what a lent unit may take, the unit, and where the available memory went: the floor and what the machine keeps for itself, in English and German",()=>{
 const row=report({host:host(FLOOR+152),grants:[],waiters:[]},worker("idle"));
 expect(row.headroom).toBe(false);
 expect(row.worker.state).toBe("refusing");
 expect(row.worker.why?.en).toBe(`152 MB are free for lent work, the unit needs 256 MB: of ${FLOOR+152} MB available the machine keeps the floor of ${FLOOR} MB and 0 MB for its running work, its light lane and its memory pressure`);
 expect(row.worker.why?.de).toBe(`152 MB sind für geliehene Arbeit frei, die Einheit braucht 256 MB: von ${FLOOR+152} verfügbaren MB behält die Maschine die Untergrenze von ${FLOOR} MB und 0 MB für ihre laufende Arbeit, ihre leichte Spur und ihren Speicherdruck`);
 const reserved=report({host:host(FLOOR+2724),grants:[{...grant(3000),admittedAtMs:NOW-1000,observedMegabytes:300,retainReservation:true}],waiters:[]},worker("idle"));
 expect(reserved.worker.why?.en,"a reservation that is not held yet is named, not hidden behind the floor").toBe(`24 MB are free for lent work, the unit needs 256 MB: of ${FLOOR+2724} MB available the machine keeps the floor of ${FLOOR} MB and 2700 MB for its running work, its light lane and its memory pressure`);
});

test("A lent unit that fits now is refused only for the local request it would delay, and the status names that request and its megabytes; a local request that cannot fit even drained does not block",()=>{
 const grants=[grant(6000)],blocking={host:host(5000),grants,waiters:[local(8800)]},hopeless={host:host(5000),grants,waiters:[local(20000)]};
 const row=report(blocking,worker("idle"));
 expect(row.headroom).toBe(false);
 expect(row.worker.why?.en).toBe("1 local request(s) wait; the first, test, needs 8800 MB (memory) and a lent unit of 256 MB would delay it");
 expect(row.worker.why?.de).toContain("8800 MB");
 expect(report(hopeless,worker("idle")).headroom,"a 20000 MB request never fits a 16 GB host").toBe(true);
 expect(report({...blocking,waiters:[local(7000)]},worker("idle")).headroom,"7000 MB leaves room for the 256 MB unit").toBe(true);
});
