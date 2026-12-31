import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {decideRemoteExecutionNeedV1,remoteExecutionNeedInputV1,remoteExecutionNeedTextV1,remoteExecutionNeedWithheldTextV1,type RemoteExecutionNeedReportV1,type RemoteExecutionNeedWithheldV1} from "../../🌡️load/🧮️need/🟦️.ts";
import {requireRemoteExecutionShapeV1} from "../../🟦️.ts";
import {placementFreeInMillisecondsV1,placementHasHeadroomV1,placementNeedVerdictV1,placementNeedWhyV1,RemoteExecutionLoadTableV1,type PlacementWorkerV1,type RemoteExecutionLoadEntryV1} from "../../🗓️scheduler/⚖️placement/🟦️.ts";
import fixture from "./🔣️.json";

const oracle=()=>{
 const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"..","..","🌡️load","🧮️need","🧬️schema","🔣️.json"),join(import.meta.dir,"..","..","..","🏃️execution","🧬️schema","🌐️remote-execution.json"),join(import.meta.dir,"..","..","🌡️load","🧮️need","🧬️schema","🏷️withheld","🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout) as {accepted:boolean[];decisions:{reason:string;en?:string;de?:string}[];why:{en:string;de:string}[];shortage:{soonest:number|null;headroom:boolean}[]};
};
const report=(available:number,ledger:number,withheld:readonly RemoteExecutionNeedWithheldV1[]):RemoteExecutionNeedReportV1=>({admits:withheld.length===0,availableMegabytes:available,floorMegabytes:fixture.floorMegabytes,swapOutMegabytesPerSecond:0,warden:null,background:[],ledger:{roomMegabytes:ledger,limit:"memory"},...withheld.length===0?{}:{withheld}});
const entryOf=(need:ReturnType<typeof report>|object):RemoteExecutionLoadEntryV1=>({report:{version:1,origin:"m03",platform:{key:"k",os:"macos",arch:"arm64",toolchain:"t",target:"x"},capacity:{cores:8,memoryMegabytes:16384},running:0,queued:0,pressure:"normal",freeMegabytes:0,load:1,headroom:false,need,wallMs:0,worker:{state:"idle",concurrency:2,running:0,sandbox:"darwin-sandbox",confinement:"full",network:"denied"},counters:{}} as never,receivedAtMs:0,offloadedIn:0,offloadedOut:0,refused:0});
const WORKER:PlacementWorkerV1={id:"w",name:"n",origin:"m03",properties:[],concurrency:2,running:1,waiting:true,draining:false,refusedUntilMs:0};

test("the report schema accepts a report with the causes and one without them",()=>{
 const want=oracle().accepted;
 fixture.accepted.forEach((row,index)=>{
  const sent={...fixture.report,need:{...fixture.report.need,...row.withheld===null?{}:{withheld:row.withheld}}},check=()=>requireRemoteExecutionShapeV1("LoadReport",sent,"Closed load report required");
  if(row.expected)expect(check).not.toThrow();else expect(check).toThrow();
  expect(want[index]).toBe(row.expected);
 });
});

test("a ledger room of 0 refuses the smallest need, and the ledger sentence names what it subtracts",()=>{
 const want=oracle().decisions;
 fixture.decisions.forEach((row,index)=>{
  const verdict=decideRemoteExecutionNeedV1(remoteExecutionNeedInputV1("test-file",report(row.available,row.ledger,[]),{totalMegabytes:16384,pressure:"normal"},row.ungrown,row.need));
  const reason=verdict.verdict==="refuse"?verdict.reason:verdict.verdict;
  expect({name:row.name,reason}).toEqual({name:row.name,reason:row.expected as never});
  expect(want[index]!.reason).toBe(row.expected);
  if(reason!=="ledger")return;
  for(const language of ["en","de"] as const)expect(remoteExecutionNeedTextV1(language,"test-file",verdict)).toBe(want[index]![language]!);
 });
});

test("a machine that takes no gate action says why, in English and German",()=>{
 const want=oracle().why;
 fixture.why.forEach((row,index)=>{
  for(const language of ["en","de"] as const)expect(remoteExecutionNeedWithheldTextV1(language,(row.withheld??undefined) as never,row.refused??undefined)).toBe(row.expected[language]);
  expect(want[index]).toEqual(row.expected);
 });
 const table=new RemoteExecutionLoadTableV1(60_000,()=>0),fresh=entryOf(report(9000,4096,[])).report;
 table.accept(fresh);table.refuseGate("m03","swap-activity");
 expect(placementNeedWhyV1(WORKER,table.get("m03"),"test-file")).toBe("refused a gate action a moment ago: swap-activity / hat gerade eine Gate-Arbeit abgelehnt: swap-activity");
 table.accept(fresh);
 expect(table.get("m03")!.gateRefused).toBeUndefined();
 expect(placementHasHeadroomV1(WORKER,table.get("m03"),0,0,"test-file")).toBe(true);
});

test("the placement refuses a machine without ledger room for the reason ledger, although its report admits and its memory is free, for every class and for the smallest declared need",()=>{
 const entry=entryOf(report(14000,0,[]));expect(entry.report.need?.admits).toBe(true);
 for(const klass of ["test-file","typecheck","cargo"] as const)for(const declared of [undefined,1,512]){
  const verdict=placementNeedVerdictV1(WORKER,entry,klass,declared);
  expect({klass,declared,verdict:verdict?.verdict,reason:verdict?.verdict==="refuse"?verdict.reason:undefined}).toEqual({klass,declared,verdict:"refuse",reason:"ledger"});
  expect(placementHasHeadroomV1(WORKER,entry,0,declared??0,klass)).toBe(false);
 }
 expect(placementNeedVerdictV1(WORKER,entryOf(report(14000,8192,[])),"test-file",512)?.verdict).toBe("admit");
});

test("placement and shortage count stand as they did while the ledger room was part of admits",()=>{
 const want=oracle().shortage,{need,run,cases}=fixture.shortage;
 cases.forEach((row,index)=>{
  const entry=entryOf(report(row.available,row.ledger,row.withheld as never)),table={get:()=>entry};
  const got={soonest:placementFreeInMillisecondsV1({id:"o",platform:[],tried:new Set<string>(),requester:undefined,peakMegabytes:need,needClass:"test-file"},[WORKER],table,0,()=>[run])??null,headroom:placementHasHeadroomV1(WORKER,entry,0,need,"test-file")};
  expect({name:row.name,...got}).toEqual({name:row.name,soonest:row.soonest,headroom:row.headroom});
  expect(want[index]).toEqual(got);
 });
});
