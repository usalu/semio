import {mkdtempSync} from "node:fs";
import {tmpdir} from "node:os";
import {isAbsolute,join} from "node:path";
import {test,expect} from "bun:test";
import fixture from "./🔣️.json" with {type:"json"};
import {spawnSync} from "node:child_process";
import {withTypecheckCompilerCapacityV1,typecheckSelectionFilesV1,typecheckBookingV1} from "../🟦️.ts";
import {typecheckHeapMegabytesV1,typecheckHeapOptionsV1} from "../../🧠️heap/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1 as hostPolicy} from "../../../🌡️host-capacity/🎛️control/🟦️.ts";
import {emptyHostEstimateStoreV1,hostGateLineageV1,recordHostOutcomeV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🟦️.ts";
import {hostProfileV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪞️profile/🟦️.ts";
import {withHostCapacityV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {renderRepoErrorV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";
import fixtureSchema from "./🧬️schema.json" with {type:"json"};
import {writeFileSync} from "node:fs";
import policy from "../../🔣️.json" with {type:"json"};

test("compiler grant reaches only the child and is released on every outcome",async()=>{
 let releases=0;
 const preempt=new AbortController();
 const hold=async(options:any,body:any)=>{expect(isAbsolute(options.directory)).toBe(true);expect(options.request.minimumMegabytes).toBe(options.request.fixedMegabytes);try{return await body({environment:{SEMIO_HOST_CAPACITY_GRANT:fixture.grant},preempted:preempt.signal});}finally{releases++;}};
 const original={EXISTING:"yes",SEMIO_HOST_CAPACITY_DIRECTORY:mkdtempSync(join(tmpdir(),"typecheck-capacity-"))},stop=new AbortController();
 await withTypecheckCompilerCapacityV1(original,undefined,async(environment,signal)=>{expect(environment.SEMIO_HOST_CAPACITY_GRANT).toBe(fixture.grant);expect(signal.aborted).toBe(false);},hold);
 expect(original.EXISTING).toBe("yes");
 await expect(withTypecheckCompilerCapacityV1(original,undefined,async()=>{throw Error("child failed");},hold)).rejects.toThrow("child failed");
 await withTypecheckCompilerCapacityV1(original,stop.signal,async(_environment,signal)=>{stop.abort();expect(signal.aborted).toBe(true);},hold);
 await withTypecheckCompilerCapacityV1(original,undefined,async(_environment,signal)=>{preempt.abort();expect(signal.aborted).toBe(true);},hold);
 await expect(withTypecheckCompilerCapacityV1(original,stop.signal,async()=>{},hold)).rejects.toBeDefined();
 expect(releases).toBe(4);
});

test("caller cancellation while waiting for capacity prevents the compiler from starting",async()=>{
 const stop=new AbortController();
 let starts=0;
 const wait=async(options:any)=>{stop.abort(Error("stop during admission"));options.control.signal.throwIfAborted();throw Error("missing original cancellation");};
 await expect(withTypecheckCompilerCapacityV1({},stop.signal,async()=>{starts++;},wait)).rejects.toThrow("stop during admission");
 expect(starts).toBe(0);
});

const storeOf=(peaks:readonly number[],gate:"typecheck"="typecheck",now=1_000_000_000)=>peaks.reduce((store,peak,index)=>recordHostOutcomeV1(hostPolicy,store,hostGateLineageV1(gate),{operation:"exec",jobs:1,peakMegabytes:peak,defaultMegabytes:hostPolicy.gates[gate].megabytes,activeMilliseconds:30000,peakAtMilliseconds:20000,endedAtMs:now-index,keepPeak:true}),emptyHostEstimateStoreV1());
const directoryOf=(prefix:string)=>mkdtempSync(join(tmpdir(),prefix));

test("the fixture is of its schema and states the live rules",()=>{
 expect(validateJsonSchemaSubset(fixtureSchema,fixture,fixtureSchema)).toEqual([]);
 const {estimates,memory}=hostPolicy,{capacity,heap}=policy.compiler;
 expect(fixture.rules).toEqual({quantileBasisPoints:estimates.quantileBasisPoints,marginBasisPoints:estimates.marginBasisPoints,minimumSamples:estimates.minimumSamples,floorBasisPoints:memory.floorBasisPoints,floorMinimumMegabytes:memory.floorMinimumMegabytes,floorMaximumMegabytes:memory.floorMaximumMegabytes,budgetBasisPoints:memory.budgetBasisPoints,firstRunMegabytes:capacity.firstRunMegabytes,minimumMegabytes:capacity.minimumMegabytes,heapMaximumMegabytes:heap.maximumMegabytes,heapMinimumMegabytes:heap.minimumMegabytes,heapHostShare:heap.hostShare});
});

test("a type check books its measured peak, the declared default before it has one, and knows when a machine can never hold it",()=>{
 for(const row of fixture.booking){
  const booking=typecheckBookingV1({store:storeOf(row.peaks),lineage:hostGateLineageV1("typecheck"),totalMegabytes:row.totalMegabytes,nowMs:1_000_000_000});
  const booked:typeof row.expected&{name:string}={name:row.name,megabytes:booking.megabytes,source:booking.source,fits:booking.fits,heapMegabytes:Math.min(typecheckHeapMegabytesV1(policy,row.totalMegabytes),booking.megabytes)};
  expect(booked).toEqual({name:row.name,...row.expected});
 }
});

test("the compiler heap option never exceeds its ceiling",()=>{
 for(const row of fixture.heapOptions)expect(typecheckHeapOptionsV1(row.options,row.ceiling)).toBe(row.expected);
});

test("the Python oracle agrees with every booking and heap case",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.stdout+run.stderr).toContain('"failures": []');
 expect(run.status).toBe(0);
});

test("the grant asks the booked megabytes as its floor, small and large selections each from their own class, and the heap stays inside the grant",async()=>{
 const directory=directoryOf("typecheck-capacity-"),total=hostProfileV1({}).totalMegabytes,seen:{fixed:number;minimum:number;heap:string}[]=[];
 const hold=async(options:any,body:any)=>body({environment:{},preempted:undefined,reservedMegabytes:options.request.minimumMegabytes,inherited:false,bypassed:false,seen:seen.push({fixed:options.request.fixedMegabytes,minimum:options.request.minimumMegabytes,heap:""})});
 for(const count of [1,policy.compiler.small.maximumFiles,policy.compiler.small.maximumFiles+1,undefined])await withTypecheckCompilerCapacityV1({SEMIO_HOST_CAPACITY_DIRECTORY:directory},undefined,async environment=>{seen.at(-1)!.heap=environment.NODE_OPTIONS!;},hold,count);
 const expected=typecheckBookingV1({store:emptyHostEstimateStoreV1(),lineage:hostGateLineageV1("typecheck"),totalMegabytes:total,nowMs:Date.now()}).megabytes,heap=Math.min(typecheckHeapMegabytesV1(policy,total),expected);
 expect(seen).toEqual(Array.from({length:4},()=>({fixed:expected,minimum:expected,heap:`--max-old-space-size=${heap}`})));
});

test("the real gate of an idle machine grants a learned booking in full and passes a heap inside it",async()=>{
 const directory=directoryOf("typecheck-gate-"),total=hostProfileV1({}).totalMegabytes,cores=8;
 const host={version:1,atMs:Date.now(),platform:"linux",cores,totalMegabytes:total,availableMegabytes:total,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:0,openFilesMaximum:100000,attachedImages:0};
 let reserved=0,heap="";
 const hold:typeof withHostCapacityV1=(options,body)=>withHostCapacityV1({...options,sample:async()=>({host:{...host,atMs:Date.now()},swappedOutMegabytes:0}),observe:async()=>600} as never,handle=>{reserved=handle.reservedMegabytes;return body(handle);});
 await withTypecheckCompilerCapacityV1({SEMIO_HOST_CAPACITY_DIRECTORY:directory},undefined,async environment=>{heap=environment.NODE_OPTIONS!;},hold,1);
 const booked=typecheckBookingV1({store:emptyHostEstimateStoreV1(),lineage:hostGateLineageV1("typecheck"),totalMegabytes:total,nowMs:Date.now()}).megabytes;
 expect(reserved).toBe(booked);
 expect(heap).toBe(`--max-old-space-size=${Math.min(typecheckHeapMegabytesV1(policy,total),booked)}`);
},60000);

test("a grant smaller than the booking starts no compiler and says why in both languages, a nested grant is left to its owner",async()=>{
 const directory=directoryOf("typecheck-capacity-"),short=(inherited:boolean)=>async(_options:any,body:any)=>body({environment:{},preempted:undefined,reservedMegabytes:2048,inherited,bypassed:false});
 let starts=0;
 const refused=await withTypecheckCompilerCapacityV1({SEMIO_HOST_CAPACITY_DIRECTORY:directory},undefined,async()=>{starts++;},short(false) as never).then(()=>undefined,error=>error);
 expect(starts).toBe(0);
 for(const language of ["en","de"] as const)expect(renderRepoErrorV1(refused,language)).toContain("2048");
 await withTypecheckCompilerCapacityV1({SEMIO_HOST_CAPACITY_DIRECTORY:directory},undefined,async environment=>{starts++;expect(environment.NODE_OPTIONS).toBe("--max-old-space-size=2048");},short(true) as never);
 expect(starts).toBe(1);
});

test("the selected files of a configuration are counted from its own files list, never guessed",()=>{
 const directory=mkdtempSync(join(tmpdir(),"typecheck-selection-"));
 const write=(name:string,text:string)=>{const path=join(directory,name);writeFileSync(path,text);return path;};
 expect(typecheckSelectionFilesV1(write("a.json",JSON.stringify({files:["a","b","c"],include:[]})))).toBe(3);
 expect(typecheckSelectionFilesV1(write("b.json",JSON.stringify({include:["x/**/*"]})))).toBeUndefined();
 expect(typecheckSelectionFilesV1(write("c.json","not json"))).toBeUndefined();
 expect(typecheckSelectionFilesV1(join(directory,"absent.json"))).toBeUndefined();
});
