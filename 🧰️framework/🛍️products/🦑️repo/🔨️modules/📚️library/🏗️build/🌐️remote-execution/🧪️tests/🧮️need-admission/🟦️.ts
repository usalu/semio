import {expect,test} from "bun:test";
import {decideRemoteExecutionNeedV1,planRemoteExecutionYieldV1,remoteExecutionNeedGateOfV1,remoteExecutionNeedInputV1,remoteExecutionNeedMegabytesV1,remoteExecutionNeedMomentaryV1,remoteExecutionNeedRefusalV1,remoteExecutionNeedReportV1,remoteExecutionNeedTextV1,REMOTE_EXECUTION_NEED_POLICY_V1 as R,type RemoteExecutionNeedClassV1,type RemoteExecutionNeedInputV1,type RemoteExecutionNeedReasonV1} from "../../🌡️load/🧮️need/🟦️.ts";
import {placementHasHeadroomV1,placementNeedWhyV1,placementSlotsV1,RemoteExecutionLoadTableV1,type PlacementWorkerV1,type RemoteExecutionLoadEntryV1} from "../../🗓️scheduler/⚖️placement/🟦️.ts";
import {RefusalCooldownsV1,type RefusalCooldownPolicyV1} from "../../🗓️scheduler/🧊️cooldown/🟦️.ts";
import {checkoutTestPlatformV1} from "../../🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts";
import {readRemoteExecutionPolicyV1,remoteExecutionPeakMegabytesV1} from "../../🟦️.ts";
import fixture from "./🔣️.json";

type Row=Readonly<{name:string;class:RemoteExecutionNeedClassV1;need?:number;declared?:number;state:{total:number;available:number;ungrown?:number;pressure:"normal"|"warn"|"critical";swapOut?:number|null;warden:{level:"calm"|"guard"|"danger";trigger:string|null;guardMegabytes:number}|null;background?:readonly {kind:string;megabytes:number}[]};expected:{verdict:"admit"|"yield"|"refuse";reason?:RemoteExecutionNeedReasonV1;facts:{need:number;room:number;usable:number;paused:number}}}>;
const TYPECHECK=R.classes.typecheck.megabytes;
const floorOf=(total:number)=>Math.min(total,Math.max(1536,Math.min(4096,Math.floor(total*fixture.floorBasisPoints/10000))));
const inputOf=(row:Row):RemoteExecutionNeedInputV1=>({klass:row.class,need:row.need??remoteExecutionNeedMegabytesV1(row.class,row.declared),floorMegabytes:floorOf(row.state.total),host:{totalMegabytes:row.state.total,availableMegabytes:row.state.available,pressure:row.state.pressure,swapOutMegabytesPerSecond:row.state.swapOut??null},ungrownMegabytes:row.state.ungrown??0,warden:row.state.warden,background:row.state.background??[]});

test("the rules of the fixture are the rules of the schema",()=>{expect(fixture.rules).toEqual(JSON.parse(JSON.stringify(R)));});

test("every worker state and action class decides as the independent Python oracle does",()=>{
 const rows=fixture.cases as unknown as readonly Row[];
 expect(rows.length).toBeGreaterThanOrEqual(86);
 for(const row of rows){
  const got=decideRemoteExecutionNeedV1(inputOf(row));
  expect({name:row.name,verdict:got.verdict,reason:got.verdict==="refuse"?got.reason:undefined,need:got.facts.need,room:got.facts.room,usable:got.facts.usable,paused:got.facts.paused}).toEqual({name:row.name,verdict:row.expected.verdict,reason:row.expected.reason,need:row.expected.facts.need,room:row.expected.facts.room,usable:row.expected.facts.usable,paused:row.expected.facts.paused});
 }
 const verdicts=new Set((fixture.cases as unknown as readonly Row[]).map(row=>row.expected.verdict+":"+(row.expected.reason??"")));
 for(const wanted of ["admit:","yield:","refuse:memory","refuse:pressure-warn","refuse:pressure-critical","refuse:swap-activity","refuse:warden"])expect(verdicts.has(wanted)).toBe(true);
});

test("today's rows: a calm 16 GB worker takes a test file and a typecheck when the room allows, a warden hold for a hard trigger refuses, a compressed-memory danger passes a small file only",()=>{
 const host=(available:number,pressure:"normal"|"warn"|"critical"="normal",swap:number|null=0)=>({totalMegabytes:16384,availableMegabytes:available,pressure,swapOutMegabytesPerSecond:swap});
 const ask=(klass:RemoteExecutionNeedClassV1,available:number,warden:RemoteExecutionNeedInputV1["warden"],pressure:"normal"|"warn"|"critical"="normal")=>decideRemoteExecutionNeedV1({klass,need:remoteExecutionNeedMegabytesV1(klass),floorMegabytes:2048,host:host(available,pressure),warden,background:[]});
 expect(ask("test-file",5533,{level:"calm",trigger:null,guardMegabytes:1638}).verdict).toBe("admit");
 expect(ask("typecheck",2048+TYPECHECK-1,{level:"calm",trigger:null,guardMegabytes:1638})).toMatchObject({verdict:"refuse",reason:"memory"});
 expect(ask("typecheck",2048+TYPECHECK,{level:"calm",trigger:null,guardMegabytes:1638}).verdict).toBe("admit");
 expect(ask("test-file",4578,{level:"danger",trigger:"swap-free",guardMegabytes:1638}).verdict).toBe("admit");
 expect(ask("typecheck",2048+TYPECHECK+500,{level:"danger",trigger:"swap-free",guardMegabytes:1638})).toMatchObject({verdict:"refuse",reason:"warden"});
 expect(ask("test-file",9000,{level:"danger",trigger:"available",guardMegabytes:1638})).toMatchObject({verdict:"refuse",reason:"warden"});
 expect(ask("test-file",3435,{level:"danger",trigger:"compressed",guardMegabytes:1638},"warn").verdict).toBe("refuse");
 expect(ask("test-file",5800,null,"warn").verdict).toBe("admit");
});

test("the platform declares the gate class, a momentary refusal is told apart, as the independent oracle says",()=>{
 for(const row of fixture.platforms)expect(remoteExecutionNeedGateOfV1(row.platform)).toBe((row.class??undefined) as RemoteExecutionNeedClassV1|undefined);
 for(const row of fixture.momentary)expect({reason:row.reason,momentary:remoteExecutionNeedMomentaryV1(row.reason)}).toEqual(row);
});

test("the report of a machine and the input of the decision: stale warden state is none, background work is read per kind, the ungrown part is charged once",()=>{
 const base={withheld:[],floorMegabytes:2048,host:{availableMegabytes:3400,swapOutMegabytesPerSecond:0},nowMs:1_000_000,staleMilliseconds:30000};
 const state={atMs:990_000,level:"guard" as const,trigger:"swap-free",guardMegabytes:1638,subjects:{byKind:{"slice-worker":{megabytes:3912},stage:{megabytes:3452},browser:{megabytes:900}}}};
 const machine={totalMegabytes:16384,pressure:"normal" as const};
 const fresh=remoteExecutionNeedReportV1({...base,warden:state});
 expect(fresh.warden).toEqual({level:"guard",trigger:"swap-free",guardMegabytes:1638});
 expect(fresh.background.map(row=>row.kind).sort()).toEqual(["browser","slice-worker","stage"]);
 const yielded=decideRemoteExecutionNeedV1(remoteExecutionNeedInputV1("test-file",fresh,machine));
 expect(yielded.verdict).toBe("yield");
 expect(yielded.facts.pause.map(row=>row.kind)).toEqual(["slice-worker"]);
 const old=remoteExecutionNeedReportV1({...base,warden:{...state,atMs:900_000}});
 expect(old.warden).toBeNull();
 expect(old.background).toEqual([]);
 expect(decideRemoteExecutionNeedV1(remoteExecutionNeedInputV1("test-file",old,machine))).toMatchObject({verdict:"refuse",reason:"memory"});
 const open={...base,host:{availableMegabytes:4400,swapOutMegabytesPerSecond:0},warden:null};
 expect(decideRemoteExecutionNeedV1(remoteExecutionNeedInputV1("test-file",remoteExecutionNeedReportV1(open),machine)).verdict).toBe("admit");
 expect(decideRemoteExecutionNeedV1(remoteExecutionNeedInputV1("test-file",remoteExecutionNeedReportV1(open),machine,2048))).toMatchObject({verdict:"refuse",reason:"memory"});
});

test("the yield plan pauses the largest allowed background work first, counts half of it and plans nothing it cannot cover",()=>{
 const rows=[{kind:"browser",megabytes:9000},{kind:"stage",megabytes:3000},{kind:"slice-worker",megabytes:3500},{kind:"pool-child",megabytes:400}];
 expect(planRemoteExecutionYieldV1(rows,1000).map(row=>row.kind)).toEqual(["slice-worker"]);
 expect(planRemoteExecutionYieldV1(rows,2500).map(row=>row.kind)).toEqual(["slice-worker","stage"]);
 expect(planRemoteExecutionYieldV1(rows,9000)).toEqual([]);
 expect(planRemoteExecutionYieldV1([],1)).toEqual([]);
});

test("a refusal says its numbers in English and German and maps to a reason of the protocol",()=>{
 const verdict=decideRemoteExecutionNeedV1({klass:"typecheck",need:3600,floorMegabytes:2048,host:{totalMegabytes:16384,availableMegabytes:4204,pressure:"normal",swapOutMegabytesPerSecond:0},warden:{level:"guard",trigger:"compressed",guardMegabytes:1638},background:[]});
 expect(verdict).toMatchObject({verdict:"refuse",reason:"memory"});
 const en=remoteExecutionNeedTextV1("en","typecheck",verdict),de=remoteExecutionNeedTextV1("de","typecheck",verdict);
 for(const text of [en,de])for(const number of ["3600","2156","2048","4204"])expect(text).toContain(number);
 expect(en).not.toBe(de);
 expect(en).not.toContain("{");
 expect(de).not.toContain("{");
 expect(remoteExecutionNeedRefusalV1("warden")).toBe("pressure-warn");
 expect(remoteExecutionNeedRefusalV1("memory")).toBe("memory");
 for(const language of ["en","de"] as const)for(const reason of ["memory","pressure-warn","pressure-critical","swap-activity","warden"] as const)expect(remoteExecutionNeedTextV1(language,"typecheck",{verdict:"refuse",reason,facts:verdict.facts})).not.toContain("?");
});

test("the class table declares the measured peaks with their source",()=>{
 for(const [name,row] of Object.entries(R.classes)){expect(row.megabytes).toBeGreaterThan(0);expect(row.source.length).toBeGreaterThan(10);expect(name.length).toBeGreaterThan(0);}
 expect(R.classes.typecheck.megabytes).toBeGreaterThanOrEqual(R.classes.typecheck.measuredMegabytes);
 expect(remoteExecutionNeedMegabytesV1("test-file")).toBe(1536);
});

const WORKER:PlacementWorkerV1={id:"w",name:"n",origin:"m03",properties:[],concurrency:2,running:0,waiting:true,draining:false,refusedUntilMs:0};
const entry=(available:number,warden:RemoteExecutionNeedInputV1["warden"]=null,admits=true):RemoteExecutionLoadEntryV1=>({report:{version:1,origin:"m03",platform:{key:"k",os:"macos",arch:"arm64",toolchain:"t",target:"x"},capacity:{cores:8,memoryMegabytes:16384},running:0,queued:0,pressure:"normal",freeMegabytes:0,load:1,headroom:false,need:{admits,availableMegabytes:available,floorMegabytes:2048,swapOutMegabytesPerSecond:0,warden,background:[]},wallMs:0,worker:{state:"idle",concurrency:2,running:0,sandbox:"darwin-sandbox",confinement:"full",network:"denied"},counters:{}} as never,receivedAtMs:0,offloadedIn:0,offloadedOut:0,refused:0});

test("the placement judges a gate action with the decision of the worker, whatever the host capacity ledger reports",()=>{
 const calm={level:"calm" as const,trigger:null,guardMegabytes:1638};
 expect(placementHasHeadroomV1(WORKER,entry(5533,calm),0,0,"test-file")).toBe(true);
 expect(placementHasHeadroomV1(WORKER,entry(2048+TYPECHECK-1,calm),0,0,"typecheck")).toBe(false);
 expect(placementHasHeadroomV1(WORKER,entry(2048+TYPECHECK,calm),0,0,"typecheck")).toBe(true);
 expect(placementHasHeadroomV1(WORKER,entry(9000,{level:"danger",trigger:"available",guardMegabytes:1638}),0,0,"test-file")).toBe(false);
 expect(placementHasHeadroomV1(WORKER,entry(9000,calm,false),0,0,"test-file")).toBe(false);
 expect(placementHasHeadroomV1(WORKER,{...entry(9000,calm),report:{...entry(9000,calm).report,need:undefined}},0,0,"test-file")).toBe(false);
 expect(placementHasHeadroomV1({...WORKER,committedMegabytes:2304},entry(5533,calm),0,0,"test-file")).toBe(false);
 expect(placementHasHeadroomV1({...WORKER,draining:true},entry(9000,calm),0,0,"test-file")).toBe(false);
 expect(placementHasHeadroomV1(WORKER,entry(5533,calm),0,2048)).toBe(false);
 expect(placementSlotsV1(WORKER,entry(9000,calm),0,"test-file")).toBe(2);
 expect(placementSlotsV1({...WORKER,concurrency:8},entry(9000,calm),0,"test-file")).toBe(4);
 const lent=entry(9000,calm),booked={...lent,report:{...lent.report,need:{...lent.report.need!,learned:{"test-file":700},ledger:{roomMegabytes:1500,limit:"queue-order"}}}};
 expect(placementSlotsV1({...WORKER,concurrency:8},booked,0,"test-file"),"the ledger lends 1500 MB, the class measured 700 MB").toBe(2);
 expect(placementHasHeadroomV1(WORKER,booked,0,1500,"test-file")).toBe(true);
 expect(placementHasHeadroomV1(WORKER,booked,0,1501,"test-file")).toBe(false);
 const why=placementNeedWhyV1(WORKER,entry(4204,calm),"typecheck");
 for(const number of [String(TYPECHECK),"2156","2048"])expect(why).toContain(number);
 expect(why).toContain(" / ");
});

test("a gate action refused for the momentary memory state starts no cool-down and takes the machine out of the gate placement until its next report",()=>{
 const now=0,cooldowns=new RefusalCooldownsV1({baseSeconds:2,maximumSeconds:20,factor:2,replicaWaitSeconds:8,revalidateSeconds:1,kindMaximumSeconds:60,scopes:readRemoteExecutionPolicyV1().server.refusalScopes as RefusalCooldownPolicyV1["scopes"]},()=>now);
 expect(cooldowns.refuse("w","memory",0,true)).toBeUndefined();
 expect(cooldowns.blocking("w",0)).toEqual([]);
 expect(cooldowns.refuse("w","memory",0)).toMatchObject({cause:"memory",streak:1});
 const table=new RemoteExecutionLoadTableV1(60_000,()=>0);
 table.accept(entry(6000).report);
 expect(placementHasHeadroomV1(WORKER,table.get("m03"),0,0,"test-file")).toBe(true);
 table.refuseGate("m03","memory");
 expect(placementHasHeadroomV1(WORKER,table.get("m03"),0,0,"test-file")).toBe(false);
 table.accept(entry(6000).report);
 expect(placementHasHeadroomV1(WORKER,table.get("m03"),0,0,"test-file")).toBe(true);
});

test("the checkout test platform declares the gate class and its megabytes; a requester that declares none is no gate",()=>{
 const host=[{name:"OSFamily",value:"macos"}];
 for(const [klass,megabytes] of [["typecheck",TYPECHECK],["test-file",1536]] as const){
  const rows=checkoutTestPlatformV1(host,"g1-server","g1-m06",klass);
  expect(remoteExecutionNeedGateOfV1(rows)).toBe(klass);
  expect(remoteExecutionPeakMegabytesV1(rows)).toBe(megabytes);
 }
 const none=checkoutTestPlatformV1(host,"g1-server","g1-m06");
 expect(remoteExecutionNeedGateOfV1(none)).toBeUndefined();
});

test("a test file declares its own need: the decision, the placement and the platform use it, a class value only stands for a file nobody measured",()=>{
 const calm={level:"calm" as const,trigger:null,guardMegabytes:1638};
 expect(remoteExecutionNeedMegabytesV1("test-file",900)).toBe(900);
 expect(remoteExecutionNeedMegabytesV1("test-file",undefined)).toBe(1536);
 expect(remoteExecutionNeedMegabytesV1("test-file",511)).toBe(1536);
 expect(remoteExecutionNeedMegabytesV1("test-file",R.declared.maximumMegabytes+1)).toBe(1536);
 expect(remoteExecutionNeedMegabytesV1("test-file",1400.5)).toBe(1536);
 expect(placementHasHeadroomV1(WORKER,entry(3500,calm),0,0,"test-file"),"the class need does not fit 1452 MB of room").toBe(false);
 expect(placementHasHeadroomV1(WORKER,entry(3500,calm),0,1400,"test-file"),"a 1400 MB file does").toBe(true);
 expect(placementHasHeadroomV1({...WORKER,committedMegabytes:420},entry(3900,calm),0,1400,"test-file")).toBe(true);
 expect(placementHasHeadroomV1({...WORKER,committedMegabytes:460},entry(3900,calm),0,1400,"test-file")).toBe(false);
 expect(placementSlotsV1({...WORKER,concurrency:8},entry(9000,calm),1400,"test-file")).toBe(4);
 expect(placementSlotsV1({...WORKER,concurrency:8},entry(9000,calm),0,"test-file")).toBe(4);
 expect(placementNeedWhyV1(WORKER,entry(3500,calm),"test-file",2300)).toContain("2300");
 const host=[{name:"OSFamily",value:"macos"}];
 const rows=checkoutTestPlatformV1(host,"g1-server",undefined,"test-file",1400);
 expect(remoteExecutionNeedGateOfV1(rows)).toBe("test-file");
 expect(remoteExecutionPeakMegabytesV1(rows)).toBe(1400);
 expect(remoteExecutionPeakMegabytesV1(checkoutTestPlatformV1(host,"g1-server",undefined,"test-file"))).toBe(1536);
 expect(remoteExecutionPeakMegabytesV1(checkoutTestPlatformV1(host,"g1-server",undefined,"test-file",100))).toBe(1536);
});
