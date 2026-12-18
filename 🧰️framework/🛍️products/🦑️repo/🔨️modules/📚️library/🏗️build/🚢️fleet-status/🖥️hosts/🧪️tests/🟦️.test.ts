import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {test} from "node:test";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {hostPowerEstimateV1,hostsReportV1,hostsRequestedV1,hostsTextLinesV1,hostsTextV1,hostThermalStateV1,validateHostRecordV1,validateHostsReportV1,type HostsFactsV1,type HostsReportV1} from "../🟦️.ts";
import {collectHostRecordV1,cpuBusyPercentV1,parseDarwinModelV1,parseIoregGpuV1,parseIoregTelemetryV1,parsePmsetThermalV1,parseTypeperfV1,raplWattsV1,type HostCpuTimesV1,type HostProbePortsV1,type HostProbeStateV1} from "../📟️probe/🟦️.ts";
import {collectHostsFactsV1,hostsArgumentsV1,runFleetHostsCliV1,type HostsReadersV1} from "../⌨️command/🟦️.ts";

const fixture=JSON.parse(readFileSync(new URL("./🧫️cases.json",import.meta.url),"utf8"));
const facts=fixture.report.facts as HostsFactsV1;

const subset=(expected:unknown,actual:unknown,path="$"):void=>{
 if(expected!==null&&typeof expected==="object"){
  assert.ok(actual!==null&&typeof actual==="object",path);
  if(Array.isArray(expected)){assert.equal((actual as unknown[]).length,expected.length,path);expected.forEach((value,at)=>subset(value,(actual as unknown[])[at],`${path}[${at}]`));}
  else for(const [key,value] of Object.entries(expected))subset(value,(actual as Record<string,unknown>)[key],`${path}.${key}`);
 }else assert.equal(actual,expected,path);
};

for(const row of fixture.power)test("power "+row.name,()=>assert.deepEqual(hostPowerEstimateV1(row.platform,row.chip,row.cpu,row.gpu),row.expected));
for(const row of fixture.thermal)test("thermal "+row.name,()=>assert.equal(hostThermalStateV1(row.celsius,row.limit),row.expected));
for(const row of fixture.parse)test("parse "+row.name,()=>{
 const parsers:Record<string,(text:string)=>unknown>={darwinModel:parseDarwinModelV1,pmsetThermal:parsePmsetThermalV1,ioregTelemetry:parseIoregTelemetryV1,ioregGpu:parseIoregGpuV1,typeperf:parseTypeperfV1};
 assert.deepEqual(parsers[row.kind]!(row.text),row.expected);
});
for(const row of fixture.counters)test("counters "+row.name,()=>assert.equal(row.kind==="busy"?cpuBusyPercentV1(row.previous,row.current):raplWattsV1(row.previous,row.current,row.range),row.expected));
for(const row of fixture.invalid)test("invalid record "+row.name,()=>{
 const record=JSON.parse(JSON.stringify(facts.records["g1-m01"]));let target=record;
 for(const key of row.path.slice(0,-1))target=target[key];
 if(row.delete===true)delete target[row.path.at(-1)];else target[row.path.at(-1)]=row.value;
 assert.notEqual(validateHostRecordV1(record).length,0);
});
test("valid records satisfy the closed schema",()=>{for(const record of Object.values(facts.records))if(record!==null)assert.deepEqual(validateHostRecordV1(record),[]);});

test("report: states, reasons, totals and golden document",()=>{
 const report=hostsReportV1(facts);
 subset(fixture.report.expected,report);
 assert.deepEqual(validateHostsReportV1(report),[]);
 assert.deepEqual(report,fixture.report.document);
});
test("report: an empty fleet has zero totals",()=>{
 const report=hostsReportV1({...facts,origins:[],records:{},mirrors:{},machines:{},workers:{},outletWatts:null});
 assert.equal(report.workers.length,0);assert.equal(report.totals.cores.total,0);assert.equal(report.totals.power.outletWatts,null);assert.deepEqual(validateHostsReportV1(report),[]);
});
test("report: origins are in natural order",()=>assert.deepEqual(hostsReportV1(facts).workers.map(row=>row.origin),["g1-m01","g1-m02","g1-m03","g1-m04","g1-m05","g1-m10","g1-server"]));

test("text: both languages print every worker, the totals and the legend",()=>{
 const report=hostsReportV1(facts);
 for(const language of ["en","de"] as const){
  const lines=hostsTextLinesV1(language,report);
  assert.equal(lines.length,2+report.workers.length+6);
  assert.match(lines[0]!,language==="en"?/^Fleet hosts at 01:13:20 UTC: 7 workers, 1 free, 3 busy, 1 stale, 1 offline, 1 without sample\.$/u:/^Flotten-Hosts um 01:13:20 UTC: 7 Worker, 1 frei, 3 ausgelastet, 1 veraltet, 1 offline, 1 ohne Messung\.$/u);
  assert.ok(lines.some(line=>line.startsWith("g1-m01")&&line.includes(language==="en"?"free":"frei")));
  assert.ok(lines.some(line=>line.startsWith("g1-m10*")&&line.includes(language==="en"?"re-full":"re-voll")));
  assert.ok(lines.some(line=>line.includes("15.0(m)")));assert.ok(lines.some(line=>line.includes("60.2(e)")));
 }
});
test("text: every key has both languages with the same placeholders",()=>{
 for(const [key,row] of Object.entries(schema.definitions.Messages.const)){
  const names=(text:string)=>[...text.matchAll(/\{([A-Za-z]+)\}/gu)].map(match=>match[1]).sort();
  assert.deepEqual(names(row.de),names(row.en),key);assert.notEqual(hostsTextV1("de",key,{}),"");
 }
});

const port=(row:any,step:any,state:{read:number}):HostProbePortsV1=>({
 platform:row.platform,origin:"g1-m07",worktree:"/w",now:()=>step.now??1797556400000,host:()=>row.host,wait:async()=>{},
 run:async(command,args)=>{const text=step.commands[command+" "+args.join(" ")];if(text===undefined)throw Error("no such command");return text;},
 read:path=>step.files[path]??null,list:path=>step.dirs[path]??[],
 times:():HostCpuTimesV1=>step.times[Math.min(state.read++,step.times.length-1)],
 load:()=>row.load,cores:()=>row.cores,disk:()=>row.disk,memory:async()=>row.memory,
});
for(const row of fixture.collect)test("collect "+row.name,async()=>{
 const state:HostProbeStateV1={cpu:null,rapl:null,atMs:null,swappedOutMegabytes:null};let record=await collectHostRecordV1(port(row,row.steps[0],{read:0}),state);
 for(const step of row.steps.slice(1))record=await collectHostRecordV1(port(row,step,{read:0}),state);
 assert.deepEqual(validateHostRecordV1(record),[]);subset(row.expected,record);
});

test("arguments: the hosts view takes --json, --origin, --state and the language only",()=>{
 assert.deepEqual(hostsArgumentsV1(["status","--section=hosts","--json","--origin=g1-m01","--language=de"]),{json:true,origin:"g1-m01"});
 assert.deepEqual(hostsArgumentsV1(["status","--section","hosts","--state=free","--detail"]),{json:false,state:"free"});
 for(const bad of [["status","--section=hosts","--json","--json"],["status","--section=hosts","--state=lazy"],["status","--section=hosts","--origin"],["status","--section=hosts","--wat"]])assert.throws(()=>hostsArgumentsV1(bad));
 assert.ok(hostsRequestedV1(["status","--section=hosts"]));assert.ok(hostsRequestedV1(["status","--json","--section","hosts"]));assert.ok(!hostsRequestedV1(["status","--section=fleet"]));assert.ok(!hostsRequestedV1(["hostname","--section=hosts"]));
});

const readers=(files:Readonly<Record<string,string>>,scheduler:HostsReadersV1["scheduler"]):HostsReadersV1=>({
 store:async()=>"/store",read:async path=>files[path],
 list:async path=>[...new Set(Object.keys(files).filter(name=>name.startsWith(path+"/")).map(name=>name.slice(path.length+1).split("/")[0]!))].sort(),scheduler,
});
const stored=():Record<string,string>=>{
 const files:Record<string,string>={};
 for(const [origin,record] of Object.entries(facts.records))if(record!==null)files[`/store/v1/origins/${origin}/host.json`]=JSON.stringify(record);
 files["/store/v1/origins/g1-m05/memory.json"]=JSON.stringify({version:1,absent:true,atMs:1});
 files["/store/v1/origins/g1-m10/memory.json"]=JSON.stringify({version:1,atMs:facts.mirrors["g1-m10"]!.atMs,host:{totalMegabytes:16384,availableMegabytes:6000,swapUsedMegabytes:10,pressure:"normal"}});
 files["/store/v1/origins/g1-m03/host.json"]="{broken";
 files["/store/v1/fleet/power/g1-server.json"]=JSON.stringify({observer:"g1-server",at:facts.atMs-1000,outlets:{a:{watts:60.25,at:facts.atMs-2000},b:{watts:40.25,at:facts.atMs-3000},c:{watts:500,at:facts.atMs-900000},d:{error:"unavailable-or-uncertain",at:facts.atMs}}});
 return files;
};
const scheduler:HostsReadersV1["scheduler"]=async()=>({machines:facts.machines as never,workers:facts.workers});
test("command: facts of the store and the scheduler give the golden report; a broken record counts as no sample",async()=>{
 const collected=await collectHostsFactsV1(readers(stored(),scheduler),facts.atMs);
 assert.equal(collected.outletWatts,100.5);assert.equal(collected.records["g1-m03"],null);assert.equal(collected.mirrors["g1-m05"],null);
 const report=hostsReportV1(collected);assert.equal(report.workers.find(row=>row.origin==="g1-m03")!.state,"unknown");assert.equal(report.workers.find(row=>row.origin==="g1-m10")!.state,"busy");
});
test("command: --json prints the validated report, --state and --origin filter, a scheduler outage is a source fault",async()=>{
 const lines:string[]=[],write=(line:string)=>{lines.push(line);},refused:string[]=[],now=()=>facts.atMs,refuse=(text:string)=>{refused.push(text);};
 assert.equal(await runFleetHostsCliV1("/r",["status","--section=hosts","--json","--state=busy"],{},write,{readers:readers(stored(),scheduler),now,refuse}),0);
 const report=JSON.parse(lines.join("\n")) as HostsReportV1;assert.deepEqual(validateHostsReportV1(report),[]);assert.deepEqual(report.workers.map(row=>row.origin),["g1-m02","g1-m10","g1-server"]);
 lines.length=0;
 assert.equal(await runFleetHostsCliV1("/r",["status","--section=hosts","--origin=g1-m01","--language=de"],{},write,{readers:readers(stored(),async()=>{throw Error("scheduler down");}),now,refuse}),0);
 assert.ok(lines[0]!.startsWith("Flotten-Hosts"));assert.ok(lines.at(-1)!.includes("scheduler down"));assert.ok(lines.some(line=>line.startsWith("g1-m01")));assert.ok(!lines.some(line=>line.startsWith("g1-m02")));
 assert.equal(await runFleetHostsCliV1("/r",["status","--section=hosts","--origin=g1-m99"],{},write,{readers:readers(stored(),scheduler),now,refuse}),2);assert.match(refused.at(-1)!,/g1-m99[^]*g1-m99/u);
 assert.equal(await runFleetHostsCliV1("/r",["status","--section=hosts","--bogus"],{},write,{readers:readers(stored(),scheduler),now,refuse}),2);
 assert.equal(await runFleetHostsCliV1("/r",["status","--section=hosts"],{},write,{readers:{...readers(stored(),scheduler),store:async()=>undefined},now,refuse}),1);
});
