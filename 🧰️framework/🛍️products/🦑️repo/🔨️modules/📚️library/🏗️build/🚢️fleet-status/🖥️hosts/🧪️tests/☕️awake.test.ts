import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {test} from "node:test";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import type {AwakeRecordV1} from "../../../🌐️remote-execution/🛰️sidecar/☕️awake/🟦️.ts";
import {hostsFindingLinesV1,hostsReportV1,hostsTextLinesV1,validateHostsReportV1,type HostRecordV1} from "../🟦️.ts";
import {runFleetHostsCliV1} from "../⌨️command/🟦️.ts";

type CaseV1={name:string;hosts:Record<string,number>;awakes:Record<string,Pick<AwakeRecordV1,"atMs"|"state"|"screenLocked">|null>;expected:unknown[];lines:{en:string[];de:string[]}};
const load=(name:string)=>JSON.parse(readFileSync(new URL(name,import.meta.url),"utf8")),fixture=load("./🧫️awake.json") as {atMs:number;cases:CaseV1[]},host=load("./🧫️cases.json").report.facts.records["g1-m01"] as HostRecordV1;

for(const row of fixture.cases){
 const records=Object.fromEntries(Object.entries(row.hosts).map(([origin,age])=>[origin,{...host,origin,atMs:fixture.atMs-age*1000}]));
 const awakes=Object.fromEntries(Object.entries(row.awakes).map(([origin,told])=>[origin,told===null?null:{version:1 as const,origin,sinceMs:0,service:50,holder:60,lacking:[],starts:1,...told}]));
 test("awake: "+row.name,()=>{
  const report=hostsReportV1({atMs:fixture.atMs,origins:Object.keys(row.hosts),records,mirrors:{},machines:{},workers:{},outletWatts:null,sources:[],awakes});
  assert.deepEqual(report.findings??[],row.expected);assert.deepEqual(validateHostsReportV1(report),[]);
  for(const language of ["en","de"] as const){
   assert.deepEqual(hostsFindingLinesV1(language,report),row.lines[language]);
   assert.ok(hostsTextLinesV1(language,report)[1+row.lines[language].length]!.includes(language==="en"?"AWAKE":"WACH"));
  }
 });
 test("awake: the command reads the published records: "+row.name,async()=>{
  const out:string[]=[],files:Record<string,unknown>={"host.json":records,"awake.json":awakes};
  assert.equal(await runFleetHostsCliV1("/w",["status","--section=hosts","--json","--language=en"],{},line=>out.push(line),{now:()=>fixture.atMs,readers:{store:async()=>"/store",scheduler:async()=>undefined,list:async path=>path.endsWith("origins")?Object.keys(row.hosts):[],read:async path=>{const [origin,name]=path.split(/[\\/]/u).slice(-2),value=(files[name!] as Record<string,unknown>|undefined)?.[origin!];return value===undefined||value===null?undefined:JSON.stringify(value);}}}),0);
  assert.deepEqual(JSON.parse(out[0]!).findings??[],row.expected);
 });
}

test("awake: the cases hold for the independent Python oracle",()=>{
 const run=spawnSync(requireTestToolV1("python"),[fileURLToPath(new URL("./☕️awake.py",import.meta.url))],{encoding:"utf8"});
 assert.equal(run.status,0,run.stderr);
});
