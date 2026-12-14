/** 🪜️ Contract (incident 2026-12-09, a 3 hour Sourcing dev build tree within its grant was terminated before a 4.6 GB `bun-eval` slice worker without a grant): at danger the ladder and the memory safety law both terminate in tiers (no grant, above the grant by the largest overage, within the grant), a run is queued only while it holds no more than its admission, a last-resort stage below the tiny footprint is never a victim, and the memory safety law is the single authority over danger terminations (one victim, no generic danger cancel beside it).
 * @see ../🪓️memory-safety/🔣️.json
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {decideHostWardenV1,HOST_WARDEN_POLICY_V1,type HostWardenHostV1,type HostWardenSubjectV1} from "../../🟦️.ts";
import {applyHostMemorySafetyV1,decideHostMemorySafetyV1} from "../../🪓️memory-safety/🟦️.ts";
import {queuedRunV1} from "../../🌊️pressure/🟦️.ts";

const policy=HOST_WARDEN_POLICY_V1;
const host:HostWardenHostV1={totalMegabytes:16384,availableMegabytes:2429,swapUsedMegabytes:7000,swapOutMegabytesPerSecond:705,compressedMegabytes:3000,compressedOwnedMegabytes:9000,pressure:"critical",swapFreeMegabytes:500,swapVolumeFreeMegabytes:40000} as HostWardenHostV1;
const subject=(pid:number,kind:string,megabytes:number,elapsedSeconds:number,extra:Partial<HostWardenSubjectV1>={}):HostWardenSubjectV1=>({id:`p${pid}`,pid,kind,rank:50,elapsedSeconds,megabytes,suspended:false,suspendedSeconds:0,canSuspend:false,canCancel:true,...extra});
const incident=():HostWardenSubjectV1[]=>[subject(41477,"granted",2724,10800,{grantMegabytes:3627}),subject(84963,"bun-eval",4632,120,{admission:512,unadmitted:"refused"}),subject(68206,"stage",66,3000,{lastResort:true})];
const previous={level:"calm" as const,calmTicks:0};

test("a run that holds more than its admission and no grant is running unadmitted, never queued",()=>{
 expect(queuedRunV1(subject(1,"bun-eval",400,10,{admission:512}))).toBe(true);
 expect(queuedRunV1(subject(1,"bun-eval",4632,10,{admission:512,unadmitted:"refused"}))).toBe(false);
 expect(queuedRunV1(subject(1,"bun-eval",4632,10,{admission:512}))).toBe(true);
 expect(queuedRunV1(subject(1,"bun-eval",4632,10,{admission:512,grantMegabytes:5000}))).toBe(false);
});

test("the ladder at danger ends the 4.6 GB run without a grant and nothing else: not the granted tree within its grant, not the 66 MB stage",()=>{
 const cancels=decideHostWardenV1(policy,{...host,availableMegabytes:300,pressure:"normal"} as HostWardenHostV1,incident(),previous).actions.filter(action=>action.action==="cancel").map(action=>action.id);
 expect(cancels).toEqual(["p84963"]);
});

test("the memory safety law ends the 4.6 GB run alone and leaves no generic danger cancel beside it, then spares the granted tree once the first end counts as freed",()=>{
 const subjects=incident(),generic={level:"danger" as const,hold:true,trigger:"swap-ceiling" as const,actions:[{action:"cancel" as const,id:"p68206",reason:"danger" as const},{action:"cancel" as const,id:"p41477",reason:"danger" as const}]} as never;
 const first=decideHostMemorySafetyV1(policy,host,subjects,{swapSustained:true});
 expect(first.terminate.map(victim=>victim.id)).toEqual(["p84963"]);
 expect(applyHostMemorySafetyV1(generic,first,subjects).decision.actions).toEqual([{action:"cancel",id:"p84963",reason:"danger"}]);
 const next=decideHostMemorySafetyV1(policy,host,subjects,{swapSustained:true,pending:new Map([["p84963",4632]])});
 expect(next.terminate).toEqual([]);
 expect(applyHostMemorySafetyV1(generic,next,subjects).decision.actions).toEqual([]);
});

test("within their grants the subject that alone covers the deficit with the least sunk work goes first, else the largest",()=>{
 const covering=[subject(1,"granted",2000,100,{grantMegabytes:3500}),subject(2,"granted",3600,90000,{grantMegabytes:3700}),subject(3,"granted",3500,500,{grantMegabytes:3700})],partial=[subject(1,"granted",1200,100,{grantMegabytes:3500}),subject(2,"granted",1500,90000,{grantMegabytes:3700}),subject(3,"granted",900,500,{grantMegabytes:3700})];
 expect(decideHostMemorySafetyV1(policy,host,covering,{swapSustained:true}).terminate.map(victim=>victim.id)).toEqual(["p3"]);
 expect(decideHostMemorySafetyV1(policy,host,partial,{swapSustained:true}).terminate.map(victim=>victim.id)).toEqual(["p2"]);
});
